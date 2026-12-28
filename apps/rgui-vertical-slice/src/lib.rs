use rgui_component_counter_card::{
    display_list as counter_card_display_list, update, CounterCardEvent, CounterCardState,
};
use rgui_graphics_core::{DisplayList, RenderTarget};

pub mod artifacts;

pub const VIEWPORT: RenderTarget = RenderTarget::new(320, 200);

#[derive(Debug, Clone, Copy, Default)]
pub struct VerticalSlice {
    pub state: CounterCardState,
}

impl VerticalSlice {
    #[must_use]
    pub fn display_list(&self) -> DisplayList {
        counter_card_display_list(&self.state, VIEWPORT)
    }

    pub fn dispatch(&mut self, event: CounterCardEvent) {
        update(&mut self.state, event);
    }
}
