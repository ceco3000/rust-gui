use crate::{ErrorCategory, WindowError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LifecycleState {
    Starting,
    Running,
    CloseRequested,
    Stopping,
    Stopped,
    Failed,
}

impl LifecycleState {
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Stopped | Self::Failed)
    }
}

#[must_use]
pub const fn can_transition(from: LifecycleState, to: LifecycleState) -> bool {
    matches!(
        (from, to),
        (LifecycleState::Starting, LifecycleState::Running)
            | (LifecycleState::Starting, LifecycleState::CloseRequested)
            | (LifecycleState::Starting, LifecycleState::Failed)
            | (LifecycleState::Running, LifecycleState::CloseRequested)
            | (LifecycleState::Running, LifecycleState::Failed)
            | (LifecycleState::CloseRequested, LifecycleState::Stopping)
            | (LifecycleState::CloseRequested, LifecycleState::Failed)
            | (LifecycleState::Stopping, LifecycleState::Stopped)
            | (LifecycleState::Stopping, LifecycleState::Failed)
    )
}

pub fn transition(from: LifecycleState, to: LifecycleState) -> Result<LifecycleState, WindowError> {
    if can_transition(from, to) {
        Ok(to)
    } else {
        Err(WindowError::new(
            ErrorCategory::InvalidTransition,
            format!("cannot transition from {from:?} to {to:?}"),
        ))
    }
}
