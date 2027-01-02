use crate::{BackendKind, MetricSnapshot, ResourceHandle, WindowConfig, WindowError, WindowEvent};

pub trait WindowAdapter {
    fn session_id(&self) -> u64 {
        1
    }

    fn create_event_loop(&mut self) -> Result<(), WindowError>;

    fn create_window(
        &mut self,
        config: &WindowConfig,
        metrics: &MetricSnapshot,
    ) -> Result<(), WindowError>;

    fn create_surface(&mut self, metrics: &MetricSnapshot) -> Result<(), WindowError>;

    fn create_backend(&mut self, kind: BackendKind) -> Result<(), WindowError>;

    fn apply_metrics(&mut self, metrics: &MetricSnapshot) -> Result<(), WindowError>;

    fn drain_events(&mut self) -> Result<Vec<WindowEvent>, WindowError>;

    fn release(&mut self, handle: ResourceHandle) -> Result<(), WindowError>;
}
