use std::collections::{BTreeMap, BTreeSet};

use crate::{CleanupFailure, CleanupReport, ErrorCategory, WindowError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ResourceKind {
    EventLoop,
    Window,
    Surface,
    Backend,
}

impl ResourceKind {
    pub const ALL: [Self; 4] = [Self::EventLoop, Self::Window, Self::Surface, Self::Backend];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ResourceHandle {
    session_id: u64,
    kind: ResourceKind,
    generation: u64,
}

impl ResourceHandle {
    #[must_use]
    pub const fn new(session_id: u64, kind: ResourceKind, generation: u64) -> Self {
        Self {
            session_id,
            kind,
            generation,
        }
    }

    #[must_use]
    pub const fn session_id(self) -> u64 {
        self.session_id
    }

    #[must_use]
    pub const fn kind(self) -> ResourceKind {
        self.kind
    }

    #[must_use]
    pub const fn generation(self) -> u64 {
        self.generation
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResourceCounts {
    pub created: usize,
    pub resolved: usize,
    pub active: usize,
    pub released: usize,
    pub duplicate_release_rejections: usize,
}

impl ResourceCounts {
    #[must_use]
    pub const fn is_conserved(self) -> bool {
        self.created == self.released && self.active == 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceLedgerSnapshot {
    pub session_id: u64,
    pub total: ResourceCounts,
    pub by_kind: BTreeMap<ResourceKind, ResourceCounts>,
    pub active: BTreeSet<ResourceHandle>,
    pub issued: BTreeSet<ResourceHandle>,
    pub release_order: Vec<ResourceHandle>,
}

impl ResourceLedgerSnapshot {
    #[must_use]
    pub fn counts_for(&self, kind: ResourceKind) -> ResourceCounts {
        self.by_kind.get(&kind).copied().unwrap_or_default()
    }
}

#[derive(Debug, Clone)]
pub struct ResourceLedger {
    session_id: u64,
    next_generation: BTreeMap<ResourceKind, u64>,
    counts: BTreeMap<ResourceKind, ResourceCounts>,
    issued: BTreeSet<ResourceHandle>,
    active: BTreeSet<ResourceHandle>,
    creation_order: Vec<ResourceHandle>,
    release_order: Vec<ResourceHandle>,
}

impl ResourceLedger {
    #[must_use]
    pub fn new(session_id: u64) -> Self {
        Self {
            session_id,
            next_generation: BTreeMap::new(),
            counts: BTreeMap::new(),
            issued: BTreeSet::new(),
            active: BTreeSet::new(),
            creation_order: Vec::new(),
            release_order: Vec::new(),
        }
    }

    #[must_use]
    pub const fn session_id(&self) -> u64 {
        self.session_id
    }

    pub fn allocate(&mut self, kind: ResourceKind) -> ResourceHandle {
        let generation = self
            .next_generation
            .entry(kind)
            .and_modify(|next| *next += 1)
            .or_insert(1);
        let handle = ResourceHandle::new(self.session_id, kind, *generation);
        self.counts.entry(kind).or_default().created += 1;
        self.counts.entry(kind).or_default().active += 1;
        self.issued.insert(handle);
        self.active.insert(handle);
        self.creation_order.push(handle);
        handle
    }

    pub fn register(&mut self, kind: ResourceKind) -> ResourceHandle {
        self.allocate(kind)
    }

    pub fn resolve(&mut self, handle: ResourceHandle) -> Result<ResourceHandle, WindowError> {
        if self.active.contains(&handle) {
            self.counts.entry(handle.kind()).or_default().resolved += 1;
            Ok(handle)
        } else if self.issued.contains(&handle) {
            Err(WindowError::resource_error(
                ErrorCategory::StaleResource,
                handle,
            ))
        } else {
            Err(WindowError::resource_error(
                ErrorCategory::UnknownResource,
                handle,
            ))
        }
    }

    pub fn is_active(&self, handle: ResourceHandle) -> bool {
        self.active.contains(&handle)
    }

    pub fn release(&mut self, handle: ResourceHandle) -> Result<(), WindowError> {
        if !self.active.contains(&handle) {
            if self.issued.contains(&handle) {
                self.increment_duplicate(handle.kind());
                return Err(WindowError::resource_error(
                    ErrorCategory::StaleResource,
                    handle,
                ));
            }
            return Err(WindowError::resource_error(
                ErrorCategory::UnknownResource,
                handle,
            ));
        }
        self.consume_active(handle);
        Ok(())
    }

    pub fn release_best_effort<F>(&mut self, mut release: F) -> CleanupReport
    where
        F: FnMut(ResourceHandle) -> Result<(), WindowError>,
    {
        let pending: Vec<_> = self
            .creation_order
            .iter()
            .copied()
            .filter(|handle| self.active.contains(handle))
            .collect();
        let mut released = Vec::with_capacity(pending.len());
        let mut failures = Vec::new();

        for handle in pending.into_iter().rev() {
            self.consume_active(handle);
            released.push(handle);
            if let Err(error) = release(handle) {
                failures.push(CleanupFailure { handle, error });
            }
        }

        CleanupReport {
            attempted: released.len(),
            released,
            failures,
            remaining_active: self.active.len(),
            duplicate_release_rejections: self.total_counts().duplicate_release_rejections,
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> ResourceLedgerSnapshot {
        ResourceLedgerSnapshot {
            session_id: self.session_id,
            total: self.total_counts(),
            by_kind: ResourceKind::ALL
                .into_iter()
                .map(|kind| (kind, self.counts.get(&kind).copied().unwrap_or_default()))
                .collect(),
            active: self.active.clone(),
            issued: self.issued.clone(),
            release_order: self.release_order.clone(),
        }
    }

    #[must_use]
    pub fn total_counts(&self) -> ResourceCounts {
        self.counts
            .values()
            .copied()
            .fold(ResourceCounts::default(), |mut total, counts| {
                total.created += counts.created;
                total.resolved += counts.resolved;
                total.active += counts.active;
                total.released += counts.released;
                total.duplicate_release_rejections += counts.duplicate_release_rejections;
                total
            })
    }

    fn consume_active(&mut self, handle: ResourceHandle) {
        self.active.remove(&handle);
        self.creation_order.retain(|pending| *pending != handle);
        let counts = self.counts.entry(handle.kind()).or_default();
        counts.active = counts.active.saturating_sub(1);
        counts.released += 1;
        self.release_order.push(handle);
    }

    fn increment_duplicate(&mut self, kind: ResourceKind) {
        self.counts
            .entry(kind)
            .or_default()
            .duplicate_release_rejections += 1;
    }
}
