use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct LogicalTime(u64);

impl LogicalTime {
    pub const ZERO: Self = Self(0);

    #[must_use]
    pub const fn from_millis(millis: u64) -> Self {
        Self(millis)
    }

    #[must_use]
    pub const fn as_millis(self) -> u64 {
        self.0
    }

    #[must_use]
    pub const fn checked_add_millis(self, millis: u64) -> Option<Self> {
        match self.0.checked_add(millis) {
            Some(millis) => Some(Self(millis)),
            None => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Invalidation(u8);

impl Invalidation {
    pub const EMPTY: Self = Self(0);
    pub const LAYOUT: Self = Self(1 << 0);
    pub const STYLE: Self = Self(1 << 1);
    pub const PAINT: Self = Self(1 << 2);
    pub const SEMANTICS: Self = Self(1 << 3);

    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimerId(u64);

impl TimerId {
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskId(u64);

impl TaskId {
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrameId(u64);

impl FrameId {
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameRequest {
    pub id: FrameId,
    pub requested_at: LogicalTime,
    pub invalidation: Invalidation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleSource {
    Timer(TimerId),
    Task(TaskId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledMessage<M> {
    pub source: ScheduleSource,
    pub due_at: LogicalTime,
    pub payload: M,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchedulerTick<M> {
    pub now: LogicalTime,
    pub messages: Vec<ScheduledMessage<M>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchedulerError {
    Disposed,
    TimeWentBackwards {
        current: LogicalTime,
        requested: LogicalTime,
    },
    TimeOverflow {
        now: LogicalTime,
        delay_millis: u64,
    },
    UnknownTask(TaskId),
}

type QueueKey = (LogicalTime, u64);

struct QueueItem<M> {
    source: ScheduleSource,
    payload: M,
}

enum TaskState {
    Active,
    Completed(QueueKey),
}

pub struct RuntimeScheduler<M> {
    now: LogicalTime,
    disposed: bool,
    next_timer_id: u64,
    next_task_id: u64,
    next_frame_id: u64,
    next_sequence: u64,
    queue: BTreeMap<QueueKey, QueueItem<M>>,
    timers: HashMap<TimerId, QueueKey>,
    tasks: HashMap<TaskId, TaskState>,
    pending_frame: Option<FrameRequest>,
}

impl<M> Default for RuntimeScheduler<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> RuntimeScheduler<M> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            now: LogicalTime::ZERO,
            disposed: false,
            next_timer_id: 1,
            next_task_id: 1,
            next_frame_id: 1,
            next_sequence: 0,
            queue: BTreeMap::new(),
            timers: HashMap::new(),
            tasks: HashMap::new(),
            pending_frame: None,
        }
    }

    #[must_use]
    pub fn now(&self) -> LogicalTime {
        self.now
    }

    #[must_use]
    pub fn is_disposed(&self) -> bool {
        self.disposed
    }

    #[must_use]
    pub fn pending_timer_count(&self) -> usize {
        self.timers.len()
    }

    #[must_use]
    pub fn pending_task_count(&self) -> usize {
        self.tasks.len()
    }

    #[must_use]
    pub fn has_pending_frame(&self) -> bool {
        self.pending_frame.is_some()
    }

    pub fn schedule_timer(
        &mut self,
        delay_millis: u64,
        payload: M,
    ) -> Result<TimerId, SchedulerError> {
        if self.disposed {
            return Err(SchedulerError::Disposed);
        }
        let Some(due_at) = self.now.checked_add_millis(delay_millis) else {
            return Err(SchedulerError::TimeOverflow {
                now: self.now,
                delay_millis,
            });
        };
        let timer = TimerId(self.next_timer_id);
        let sequence = self.next_sequence;
        let key = (due_at, sequence);
        self.next_timer_id += 1;
        self.next_sequence += 1;
        self.timers.insert(timer, key);
        self.queue.insert(
            key,
            QueueItem {
                source: ScheduleSource::Timer(timer),
                payload,
            },
        );
        Ok(timer)
    }

    pub fn cancel_timer(&mut self, timer: TimerId) -> bool {
        if self.disposed {
            return false;
        }
        let Some(key) = self.timers.remove(&timer) else {
            return false;
        };
        self.queue.remove(&key);
        true
    }

    pub fn create_task(&mut self) -> Result<TaskId, SchedulerError> {
        if self.disposed {
            return Err(SchedulerError::Disposed);
        }
        let task = TaskId(self.next_task_id);
        self.next_task_id += 1;
        self.tasks.insert(task, TaskState::Active);
        Ok(task)
    }

    pub fn complete_task(&mut self, task: TaskId, payload: M) -> Result<(), SchedulerError> {
        if self.disposed {
            return Err(SchedulerError::Disposed);
        }
        if !matches!(self.tasks.get(&task), Some(TaskState::Active)) {
            return Err(SchedulerError::UnknownTask(task));
        }
        let sequence = self.next_sequence;
        let key = (self.now, sequence);
        self.next_sequence += 1;
        self.queue.insert(
            key,
            QueueItem {
                source: ScheduleSource::Task(task),
                payload,
            },
        );
        self.tasks.insert(task, TaskState::Completed(key));
        Ok(())
    }

    pub fn cancel_task(&mut self, task: TaskId) -> bool {
        if self.disposed {
            return false;
        }
        let Some(state) = self.tasks.remove(&task) else {
            return false;
        };
        if let TaskState::Completed(key) = state {
            self.queue.remove(&key);
        }
        true
    }

    pub fn advance_to(&mut self, target: LogicalTime) -> Result<SchedulerTick<M>, SchedulerError> {
        if self.disposed {
            return Err(SchedulerError::Disposed);
        }
        if target < self.now {
            return Err(SchedulerError::TimeWentBackwards {
                current: self.now,
                requested: target,
            });
        }
        let mut messages = Vec::new();
        while let Some((&key, _)) = self.queue.first_key_value() {
            if key.0 > target {
                break;
            }
            let Some((_, item)) = self.queue.pop_first() else {
                break;
            };
            match item.source {
                ScheduleSource::Timer(timer) => {
                    self.timers.remove(&timer);
                }
                ScheduleSource::Task(task) => {
                    self.tasks.remove(&task);
                }
            }
            messages.push(ScheduledMessage {
                source: item.source,
                due_at: key.0,
                payload: item.payload,
            });
        }
        self.now = target;
        Ok(SchedulerTick {
            now: target,
            messages,
        })
    }

    pub fn tick(&mut self) -> Result<SchedulerTick<M>, SchedulerError> {
        let now = self.now;
        self.advance_to(now)
    }

    pub fn invalidate(
        &mut self,
        invalidation: Invalidation,
    ) -> Result<Option<FrameRequest>, SchedulerError> {
        if self.disposed {
            return Err(SchedulerError::Disposed);
        }
        if invalidation.is_empty() {
            return Ok(None);
        }
        let frame = match self.pending_frame {
            Some(current) => FrameRequest {
                invalidation: current.invalidation.union(invalidation),
                ..current
            },
            None => FrameRequest {
                id: FrameId(self.next_frame_id),
                requested_at: self.now,
                invalidation,
            },
        };
        if self.pending_frame.is_none() {
            self.next_frame_id += 1;
        }
        self.pending_frame = Some(frame);
        Ok(Some(frame))
    }

    pub fn take_frame(&mut self) -> Option<FrameRequest> {
        if self.disposed {
            return None;
        }
        self.pending_frame.take()
    }

    pub fn dispose(&mut self) {
        self.disposed = true;
        self.queue.clear();
        self.timers.clear();
        self.tasks.clear();
        self.pending_frame = None;
    }
}
