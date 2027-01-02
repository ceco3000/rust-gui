//! Platform-neutral single-window lifecycle contracts for RGUI.

mod adapter;
mod backend;
mod error;
mod event;
mod lifecycle;
mod metrics;
mod resource;
mod scripted;
mod session;

pub use adapter::WindowAdapter;
pub use backend::{BackendKind, WindowConfig};
pub use error::{CleanupFailure, CleanupReport, ErrorCategory, WindowError};
pub use event::WindowEvent;
pub use lifecycle::{can_transition, transition, LifecycleState};
pub use metrics::{LogicalSize, MetricSnapshot, PhysicalSize};
pub use resource::{
    ResourceCounts, ResourceHandle, ResourceKind, ResourceLedger, ResourceLedgerSnapshot,
};
pub use scripted::{ScriptedAdapter, ScriptedCall, ScriptedScript};
pub use session::WindowSession;
