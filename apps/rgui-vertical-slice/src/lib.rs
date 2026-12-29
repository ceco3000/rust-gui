use rgui_component_counter_card::{
    display_list as counter_card_display_list, styles as counter_card_styles, update,
    view as counter_card_view, CounterCardEvent, CounterCardState,
};
use rgui_graphics_core::{DisplayList, RenderTarget};
use rgui_lang::{LayoutNodeId, LayoutTree};
use rgui_runtime::{InputEvent, InteractionRuntime};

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

pub struct VerticalSliceSession {
    state: CounterCardState,
    runtime: InteractionRuntime<CounterCardEvent>,
}

impl Default for VerticalSliceSession {
    fn default() -> Self {
        Self::new()
    }
}

impl VerticalSliceSession {
    #[must_use]
    pub fn new() -> Self {
        let state = CounterCardState::default();
        let runtime =
            InteractionRuntime::new(counter_card_view(&state), &counter_card_styles(), VIEWPORT);
        Self { state, runtime }
    }

    #[must_use]
    pub fn state(&self) -> CounterCardState {
        self.state
    }

    #[must_use]
    pub fn display_list(&self) -> DisplayList {
        counter_card_display_list(&self.state, VIEWPORT)
    }

    #[must_use]
    pub fn layout(&self) -> &LayoutTree {
        self.runtime.layout()
    }

    #[must_use]
    pub fn focused_node(&self) -> Option<LayoutNodeId> {
        self.runtime.focused_node()
    }

    pub fn handle_input(&mut self, event: InputEvent) -> Vec<CounterCardEvent> {
        let messages = self.runtime.dispatch(event);
        let mut changed = false;
        for message in &messages {
            let before = self.state;
            update(&mut self.state, *message);
            changed |= self.state != before;
        }
        if changed {
            let view = counter_card_view(&self.state);
            let styles = counter_card_styles();
            self.runtime.sync(view, &styles, VIEWPORT);
        }
        messages
    }
}
