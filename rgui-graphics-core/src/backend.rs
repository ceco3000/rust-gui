use crate::{DisplayList, Frame, RenderError};

pub trait RenderBackend {
    fn backend_name(&self) -> &'static str;
    fn render(&mut self, display_list: &DisplayList) -> Result<Frame, RenderError>;
}
