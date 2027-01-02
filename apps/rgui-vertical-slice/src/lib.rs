use rgui_component_counter_card::{
    display_list as counter_card_display_list, styles as counter_card_styles, update,
    view as counter_card_view, CounterCardEvent, CounterCardState,
};
use rgui_graphics_core::{DisplayList, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNodeId, LayoutTree, ViewNode};
use rgui_runtime::{
    FrameRequest, InputEvent, InteractionRuntime, Invalidation, LogicalTime, RuntimeScheduler,
    SchedulerError, SchedulerTick, TaskId, TimerId,
};

pub mod artifacts;
pub mod window_smoke;

pub const VIEWPORT: RenderTarget = RenderTarget::new(320, 200);

#[must_use]
pub fn sticky_positioning_layout(target: RenderTarget) -> LayoutTree {
    let styles = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .sticky_top_left { position: sticky; left: 12px; top: 16px; width: 60px; height: 60px; flex-shrink: 0; background-color: #ff0000; }
        .bounded_parent { width: 150px; height: 110px; flex-direction: column; align-items: flex-start; overflow: hidden; flex-shrink: 0; background-color: #003366; }
        .spacer { width: 10px; height: 40px; flex-shrink: 0; }
        .sticky_bounded { position: sticky; left: 40px; top: 10px; width: 80px; height: 80px; overflow: hidden; align-items: flex-start; flex-shrink: 0; background-color: #0000ff; }
        .clipped_child { width: 120px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
        .z_positive { position: sticky; z-index: 1; left: 220px; top: 80px; width: 80px; height: 80px; flex-shrink: 0; background-color: #ff00ff; }
        .z_negative { position: sticky; z-index: -1; left: 240px; top: 100px; width: 80px; height: 80px; flex-shrink: 0; background-color: #ffff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="sticky_top_left" class="sticky_top_left" />
            <Row id="bounded_parent" class="bounded_parent">
                <Panel id="spacer" class="spacer" />
                <Row id="sticky_bounded" class="sticky_bounded">
                    <Panel id="clipped_child" class="clipped_child" />
                </Row>
            </Row>
            <Panel id="z_positive" class="z_positive" />
            <Panel id="z_negative" class="z_negative" />
        </Row>
    };
    compute_layout(&view_node, &styles, target)
}

#[must_use]
pub fn sticky_positioning_display_list(target: RenderTarget) -> DisplayList {
    sticky_positioning_layout(target).display_list()
}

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
    scheduler: RuntimeScheduler<CounterCardEvent>,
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
        Self {
            state,
            runtime,
            scheduler: RuntimeScheduler::new(),
        }
    }

    fn sync_after_state_change(&mut self) {
        let view = counter_card_view(&self.state);
        let styles = counter_card_styles();
        self.runtime.sync(view, &styles, VIEWPORT);
        if !self.scheduler.is_disposed() {
            let _ = self
                .scheduler
                .invalidate(Invalidation::LAYOUT.union(Invalidation::PAINT));
        }
    }

    fn apply_tick(
        &mut self,
        tick: SchedulerTick<CounterCardEvent>,
    ) -> SchedulerTick<CounterCardEvent> {
        let mut changed = false;
        for message in &tick.messages {
            let before = self.state;
            update(&mut self.state, message.payload);
            changed |= self.state != before;
        }
        if changed {
            self.sync_after_state_change();
        }
        tick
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
            self.sync_after_state_change();
        }
        messages
    }

    pub fn schedule_timer(
        &mut self,
        delay_millis: u64,
        payload: CounterCardEvent,
    ) -> Result<TimerId, SchedulerError> {
        self.scheduler.schedule_timer(delay_millis, payload)
    }

    pub fn cancel_timer(&mut self, timer: TimerId) -> bool {
        self.scheduler.cancel_timer(timer)
    }

    pub fn create_task(&mut self) -> Result<TaskId, SchedulerError> {
        self.scheduler.create_task()
    }

    pub fn complete_task(
        &mut self,
        task: TaskId,
        payload: CounterCardEvent,
    ) -> Result<(), SchedulerError> {
        self.scheduler.complete_task(task, payload)
    }

    pub fn cancel_task(&mut self, task: TaskId) -> bool {
        self.scheduler.cancel_task(task)
    }

    pub fn advance_to(
        &mut self,
        target: LogicalTime,
    ) -> Result<SchedulerTick<CounterCardEvent>, SchedulerError> {
        let tick = self.scheduler.advance_to(target)?;
        Ok(self.apply_tick(tick))
    }

    pub fn tick(&mut self) -> Result<SchedulerTick<CounterCardEvent>, SchedulerError> {
        let tick = self.scheduler.tick()?;
        Ok(self.apply_tick(tick))
    }

    #[must_use]
    pub fn take_frame(&mut self) -> Option<FrameRequest> {
        self.scheduler.take_frame()
    }

    pub fn dispose_scheduler(&mut self) {
        self.scheduler.dispose();
    }

    #[must_use]
    pub fn scheduler_now(&self) -> LogicalTime {
        self.scheduler.now()
    }

    #[must_use]
    pub fn has_pending_frame(&self) -> bool {
        self.scheduler.has_pending_frame()
    }
}
