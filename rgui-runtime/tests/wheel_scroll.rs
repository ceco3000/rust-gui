mod support;

use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{style, view, LayoutNodeId, LayoutTree, ScrollOffset, StyleSheet, ViewNode};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{invalid_points, press, release, tab, wheel, TestEvent};

fn scroll_styles() -> StyleSheet {
    style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; }
        .scroll { width: 60px; height: 40px; overflow: scroll; }
        .tall { width: 40px; height: 100px; flex-shrink: 0; }
        .wide { width: 80px; height: 100px; flex-shrink: 0; }
        .medium { width: 70px; height: 70px; flex-shrink: 0; }
        .short { width: 40px; height: 10px; flex-shrink: 0; }
        .button { width: 30px; height: 20px; flex-shrink: 0; }
        .hidden { width: 30px; height: 30px; overflow: hidden; }
    " }
}

fn scroll_view() -> ViewNode<TestEvent> {
    view! {
        <Row class="root">
            <Column id="scroll" class="scroll"><Panel id="tall" class="tall" /></Column>
            <Column class="hidden"><Panel class="button" /></Column>
        </Row>
    }
}

fn path_for(layout: &LayoutTree, id: &str) -> Vec<usize> {
    layout
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
        .source_path
        .clone()
}

fn id_for(layout: &LayoutTree, id: &str) -> LayoutNodeId {
    layout
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
        .id
}

#[test]
fn wheel_scrolls_nearest_container_and_clamps_within_range() {
    let sheet = scroll_styles();
    let mut runtime =
        InteractionRuntime::<TestEvent>::new(scroll_view(), &sheet, RenderTarget::new(120, 100));
    let path = path_for(runtime.layout(), "scroll");

    assert!(runtime.dispatch(wheel(10.0, 10.0, 0.0, 15.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&path),
        Some(ScrollOffset { x: 0.0, y: 15.0 })
    );
    assert!(runtime.dispatch(wheel(10.0, 10.0, 0.0, 500.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&path),
        Some(ScrollOffset { x: 0.0, y: 60.0 })
    );
    assert!(runtime.dispatch(wheel(10.0, 10.0, 0.0, -999.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&path),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );
}

#[test]
fn wheel_hits_container_itself_and_descendants() {
    let sheet = scroll_styles();
    let mut runtime =
        InteractionRuntime::<TestEvent>::new(scroll_view(), &sheet, RenderTarget::new(120, 100));
    let path = path_for(runtime.layout(), "scroll");

    assert!(runtime.dispatch(wheel(55.0, 10.0, 0.0, 20.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&path),
        Some(ScrollOffset { x: 0.0, y: 20.0 })
    );
    assert!(runtime.dispatch(wheel(10.0, 10.0, 0.0, 10.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&path),
        Some(ScrollOffset { x: 0.0, y: 30.0 })
    );
}

#[test]
fn wheel_accumulates_each_axis_independently_with_normalization_and_clamping() {
    let sheet = scroll_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(
        two_scroll_view("wide", "scroll"),
        &sheet,
        RenderTarget::new(120, 100),
    );
    let path = path_for(runtime.layout(), "first");

    assert!(runtime.dispatch(wheel(10.0, 10.0, 12.5, 7.5)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&path),
        Some(ScrollOffset { x: 12.5, y: 7.5 })
    );
    assert!(runtime.dispatch(wheel(10.0, 10.0, 91.5, -3.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&path),
        Some(ScrollOffset { x: 20.0, y: 4.5 })
    );
    assert!(runtime
        .dispatch(wheel(10.0, 10.0, f32::MAX, f32::MAX))
        .is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&path),
        Some(ScrollOffset { x: 20.0, y: 60.0 })
    );
    assert!(runtime
        .dispatch(wheel(10.0, 10.0, f32::MIN, f32::MIN))
        .is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&path),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );
}

#[test]
fn wheel_finite_component_matrix_only_updates_for_all_finite_inputs() {
    let values = [1.0_f32, f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
    for px in values {
        for py in values {
            for dx in values {
                for dy in values {
                    let sheet = scroll_styles();
                    let mut runtime = InteractionRuntime::<TestEvent>::new(
                        two_scroll_view("wide", "scroll"),
                        &sheet,
                        RenderTarget::new(120, 100),
                    );
                    let path = path_for(runtime.layout(), "first");
                    let before = runtime.layout().clone();
                    let all_finite = [px, py, dx, dy].into_iter().all(f32::is_finite);

                    assert!(runtime.dispatch(wheel(px, py, dx, dy)).is_empty());
                    if all_finite {
                        assert_eq!(
                            runtime.layout().applied_scroll_offset(&path),
                            Some(ScrollOffset { x: 1.0, y: 1.0 })
                        );
                    } else {
                        assert_eq!(runtime.layout(), &before);
                    }
                }
            }
        }
    }
}

#[test]
fn fixed_subtree_scrolls_its_own_container_but_not_the_outer_container() {
    let sheet = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: column; }
        .tall { width: 40px; height: 100px; flex-shrink: 0; }
        .outer { width: 100px; height: 80px; overflow: scroll; flex-direction: column; }
        .fixed_box { position: fixed; left: 0px; top: 0px; width: 100px; height: 80px; flex-direction: column; }
        .inner { width: 60px; height: 40px; overflow: scroll; flex-direction: column; }
        .fixed_plain { width: 60px; height: 10px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<TestEvent> = ViewNode::new(rgui_lang::Tag::Column)
        .class_str("root")
        .extend_child(
            ViewNode::new(rgui_lang::Tag::Column)
                .id("outer")
                .class_str("outer")
                .extend_child(
                    ViewNode::new(rgui_lang::Tag::Panel)
                        .id("outer_tall")
                        .class_str("tall"),
                )
                .extend_child(
                    ViewNode::new(rgui_lang::Tag::Column)
                        .id("fixed_box")
                        .class_str("fixed_box")
                        .extend_child(
                            ViewNode::new(rgui_lang::Tag::Column)
                                .id("inner")
                                .class_str("inner")
                                .extend_child(
                                    ViewNode::new(rgui_lang::Tag::Panel)
                                        .id("inner_tall")
                                        .class_str("tall"),
                                ),
                        )
                        .extend_child(
                            ViewNode::new(rgui_lang::Tag::Panel)
                                .id("fixed_plain")
                                .class_str("fixed_plain"),
                        ),
                ),
        );
    let mut runtime =
        InteractionRuntime::<TestEvent>::new(view_node, &sheet, RenderTarget::new(120, 100));
    let outer = path_for(runtime.layout(), "outer");
    let inner = path_for(runtime.layout(), "inner");

    assert!(runtime.dispatch(wheel(10.0, 10.0, 0.0, 15.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner),
        Some(ScrollOffset { x: 0.0, y: 15.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer),
        Some(ScrollOffset::default())
    );

    assert!(runtime.dispatch(wheel(80.0, 72.0, 0.0, 15.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer),
        Some(ScrollOffset::default())
    );
}

#[test]
fn fixed_subtree_inner_scroll_and_outer_scroll_do_not_cross_boundaries() {
    let sheet = style! { "
        .root { width: 160px; height: 100px; align-items: flex-start; flex-direction: column; }
        .outer { width: 120px; height: 80px; overflow: scroll; flex-direction: column; align-items: flex-start; flex-shrink: 0; }
        .outer_tall { width: 100px; height: 160px; flex-shrink: 0; }
        .fixed_box { position: fixed; left: 20px; top: 10px; width: 80px; height: 60px; flex-direction: column; align-items: flex-start; }
        .inner { width: 60px; height: 30px; overflow: scroll; flex-direction: column; align-items: flex-start; }
        .inner_tall { width: 60px; height: 90px; flex-shrink: 0; }
        .fixed_plain { width: 60px; height: 10px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<TestEvent> = ViewNode::new(rgui_lang::Tag::Column)
        .class_str("root")
        .extend_child(
            ViewNode::new(rgui_lang::Tag::Column)
                .id("outer")
                .class_str("outer")
                .extend_child(
                    ViewNode::new(rgui_lang::Tag::Panel)
                        .id("outer_tall")
                        .class_str("outer_tall"),
                )
                .extend_child(
                    ViewNode::new(rgui_lang::Tag::Column)
                        .id("fixed_box")
                        .class_str("fixed_box")
                        .extend_child(
                            ViewNode::new(rgui_lang::Tag::Column)
                                .id("inner")
                                .class_str("inner")
                                .extend_child(
                                    ViewNode::new(rgui_lang::Tag::Panel)
                                        .id("inner_tall")
                                        .class_str("inner_tall"),
                                ),
                        )
                        .extend_child(
                            ViewNode::new(rgui_lang::Tag::Panel)
                                .id("fixed_plain")
                                .class_str("fixed_plain"),
                        ),
                ),
        );
    let mut runtime =
        InteractionRuntime::<TestEvent>::new(view_node, &sheet, RenderTarget::new(160, 100));
    let outer = path_for(runtime.layout(), "outer");
    let inner = path_for(runtime.layout(), "inner");

    assert!(runtime.dispatch(wheel(25.0, 42.0, 0.0, 15.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer),
        Some(ScrollOffset::default())
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner),
        Some(ScrollOffset::default())
    );

    assert!(runtime.dispatch(wheel(25.0, 15.0, 0.0, 15.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner),
        Some(ScrollOffset { x: 0.0, y: 15.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer),
        Some(ScrollOffset::default())
    );

    assert!(runtime.dispatch(wheel(115.0, 5.0, 0.0, 15.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer),
        Some(ScrollOffset { x: 0.0, y: 15.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner),
        Some(ScrollOffset { x: 0.0, y: 15.0 })
    );

    assert!(runtime.dispatch(wheel(25.0, 15.0, 0.0, 10.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner),
        Some(ScrollOffset { x: 0.0, y: 25.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer),
        Some(ScrollOffset { x: 0.0, y: 15.0 })
    );
}

#[test]
fn nonfinite_wheel_and_non_scroll_targets_leave_state_unchanged() {
    let sheet = scroll_styles();
    let mut runtime =
        InteractionRuntime::<TestEvent>::new(scroll_view(), &sheet, RenderTarget::new(120, 100));
    let before = runtime.layout().clone();

    for position in invalid_points() {
        assert!(runtime
            .dispatch(InputEvent::Wheel {
                position,
                delta: Point::new(0.0, 10.0),
            })
            .is_empty());
    }
    for delta in invalid_points() {
        assert!(runtime
            .dispatch(InputEvent::Wheel {
                position: Point::new(10.0, 10.0),
                delta,
            })
            .is_empty());
    }
    assert!(runtime.dispatch(wheel(70.0, 10.0, 0.0, 10.0)).is_empty());
    assert!(runtime.dispatch(wheel(500.0, 500.0, 0.0, 10.0)).is_empty());
    assert_eq!(runtime.layout(), &before);
}

#[test]
fn wheel_preserves_pressed_and_focus_without_emitting_clicks() {
    let sheet = scroll_styles();
    let view_node: ViewNode<TestEvent> = view! {
        <Row class="root">
            <Column id="scroll" class="scroll"><Panel id="tall" class="tall" /></Column>
            <Button id="action" class="button" label="Action" on-click={TestEvent::ButtonA} />
        </Row>
    };
    let mut runtime =
        InteractionRuntime::<TestEvent>::new(view_node, &sheet, RenderTarget::new(120, 100));
    let scroll_path = path_for(runtime.layout(), "scroll");

    assert!(runtime.dispatch(tab(false)).is_empty());
    let focused = runtime.focused_node().unwrap();
    assert_eq!(focused, id_for(runtime.layout(), "action"));

    assert!(runtime.dispatch(press(70.0, 10.0)).is_empty());
    assert!(runtime.dispatch(wheel(10.0, 10.0, 0.0, 15.0)).is_empty());
    assert_eq!(runtime.focused_node(), Some(focused));
    assert_eq!(
        runtime.layout().applied_scroll_offset(&scroll_path),
        Some(ScrollOffset { x: 0.0, y: 15.0 })
    );
    assert_eq!(
        runtime.dispatch(release(70.0, 10.0)),
        vec![TestEvent::ButtonA]
    );
}

#[test]
fn no_target_or_scroll_ancestor_preserves_layout_focus_offset_and_press() {
    let sheet = scroll_styles();
    let view_node: ViewNode<TestEvent> = view! {
        <Row class="root">
            <Column id="scroll" class="scroll"><Panel id="tall" class="tall" /></Column>
            <Button id="action" class="button" label="Action" on-click={TestEvent::ButtonA} />
        </Row>
    };
    let mut runtime =
        InteractionRuntime::<TestEvent>::new(view_node, &sheet, RenderTarget::new(120, 100));
    let scroll_path = path_for(runtime.layout(), "scroll");

    assert!(runtime.dispatch(tab(false)).is_empty());
    let focused = runtime.focused_node().unwrap();
    assert!(runtime.dispatch(press(70.0, 10.0)).is_empty());
    assert!(runtime.dispatch(wheel(10.0, 10.0, 0.0, 15.0)).is_empty());
    let offset = runtime.layout().applied_scroll_offset(&scroll_path);
    let before = runtime.layout().clone();

    for event in [
        wheel(500.0, 500.0, 0.0, 10.0),
        wheel(70.0, 10.0, 0.0, 10.0),
        wheel(10.0, 10.0, f32::NAN, 10.0),
        wheel(10.0, 10.0, 0.0, f32::INFINITY),
    ] {
        assert!(runtime.dispatch(event).is_empty());
        assert_eq!(runtime.layout(), &before);
        assert_eq!(runtime.layout().applied_scroll_offset(&scroll_path), offset);
        assert_eq!(runtime.focused_node(), Some(focused));
    }

    assert_eq!(
        runtime.dispatch(release(70.0, 10.0)),
        vec![TestEvent::ButtonA]
    );
}

fn two_scroll_view(first_content: &str, second_class: &str) -> ViewNode<TestEvent> {
    let first = ViewNode::new(rgui_lang::Tag::Column)
        .id("first")
        .class_str("scroll")
        .extend_child(
            ViewNode::new(rgui_lang::Tag::Panel)
                .id("first_content")
                .class_str(first_content),
        );
    let second = ViewNode::new(rgui_lang::Tag::Column)
        .id("second")
        .class_str(second_class)
        .extend_child(
            ViewNode::new(rgui_lang::Tag::Panel)
                .id("second_content")
                .class_str("wide"),
        );
    ViewNode::new(rgui_lang::Tag::Row)
        .class_str("root")
        .extend_child(first)
        .extend_child(second)
}

fn first_only_view() -> ViewNode<TestEvent> {
    ViewNode::new(rgui_lang::Tag::Row)
        .class_str("root")
        .extend_child(
            ViewNode::new(rgui_lang::Tag::Column)
                .id("first")
                .class_str("scroll")
                .extend_child(
                    ViewNode::new(rgui_lang::Tag::Panel)
                        .id("first_content")
                        .class_str("wide"),
                ),
        )
}

#[test]
fn sync_preserves_reclamps_and_clears_scroll_paths() {
    let sheet = scroll_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(
        two_scroll_view("wide", "scroll"),
        &sheet,
        RenderTarget::new(120, 100),
    );
    let first = path_for(runtime.layout(), "first");
    let second = path_for(runtime.layout(), "second");

    assert!(runtime.dispatch(wheel(10.0, 10.0, 10.0, 20.0)).is_empty());
    assert!(runtime.dispatch(wheel(70.0, 10.0, 5.0, 25.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&first),
        Some(ScrollOffset { x: 10.0, y: 20.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&second),
        Some(ScrollOffset { x: 5.0, y: 25.0 })
    );

    runtime.sync(
        two_scroll_view("short", "hidden"),
        &sheet,
        RenderTarget::new(120, 100),
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&first),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );
    assert_eq!(runtime.layout().applied_scroll_offset(&second), None);

    runtime.sync(
        two_scroll_view("wide", "scroll"),
        &sheet,
        RenderTarget::new(120, 100),
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&first),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&second),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );

    assert!(runtime.dispatch(wheel(10.0, 10.0, 10.0, 20.0)).is_empty());
    assert!(runtime.dispatch(wheel(70.0, 10.0, 5.0, 25.0)).is_empty());
    runtime.sync(first_only_view(), &sheet, RenderTarget::new(120, 100));
    assert_eq!(
        runtime.layout().applied_scroll_offset(&first),
        Some(ScrollOffset { x: 10.0, y: 20.0 })
    );
    runtime.sync(
        two_scroll_view("wide", "scroll"),
        &sheet,
        RenderTarget::new(120, 100),
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&first),
        Some(ScrollOffset { x: 10.0, y: 20.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&second),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );
}

#[test]
fn sync_reclamps_retained_offset_to_new_nonzero_range() {
    let sheet = scroll_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(
        two_scroll_view("wide", "scroll"),
        &sheet,
        RenderTarget::new(120, 100),
    );
    let first = path_for(runtime.layout(), "first");
    let second = path_for(runtime.layout(), "second");

    assert!(runtime
        .dispatch(wheel(10.0, 10.0, f32::MAX, f32::MAX))
        .is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&first),
        Some(ScrollOffset { x: 20.0, y: 60.0 })
    );

    runtime.sync(
        two_scroll_view("medium", "scroll"),
        &sheet,
        RenderTarget::new(120, 100),
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&first),
        Some(ScrollOffset { x: 10.0, y: 30.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&second),
        Some(ScrollOffset::default())
    );
}

#[derive(Debug, Clone, PartialEq)]
struct Snapshot {
    messages: Vec<TestEvent>,
    focus: Option<LayoutNodeId>,
    layout: LayoutTree,
}

fn replay_script() -> Vec<Snapshot> {
    let sheet = scroll_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(
        two_scroll_view("wide", "scroll"),
        &sheet,
        RenderTarget::new(120, 100),
    );
    let mut history = Vec::new();
    {
        let mut step = |event: InputEvent| {
            let messages = runtime.dispatch(event);
            history.push(Snapshot {
                messages,
                focus: runtime.focused_node(),
                layout: runtime.layout().clone(),
            });
        };
        step(tab(false));
        step(press(10.0, 10.0));
        step(wheel(10.0, 10.0, 7.5, 15.0));
        step(wheel(70.0, 10.0, 0.0, 12.5));
        step(wheel(70.0, 10.0, 5.0, -2.5));
        step(wheel(10.0, 10.0, f32::MAX, f32::MAX));
        step(wheel(10.0, 10.0, f32::NAN, 5.0));
        step(wheel(10.0, 10.0, 0.0, f32::INFINITY));
        step(wheel(500.0, 500.0, 2.0, 2.0));
        step(release(10.0, 10.0));
    }
    runtime.sync(
        two_scroll_view("short", "hidden"),
        &sheet,
        RenderTarget::new(120, 100),
    );
    {
        let mut step = |event: InputEvent| {
            let messages = runtime.dispatch(event);
            history.push(Snapshot {
                messages,
                focus: runtime.focused_node(),
                layout: runtime.layout().clone(),
            });
        };
        step(wheel(70.0, 10.0, 0.0, 10.0));
        step(wheel(10.0, 10.0, -5.0, 999.0));
        step(release(10.0, 10.0));
    }
    history
}

#[test]
fn identical_wheel_scripts_on_independent_runtimes_are_deterministic() {
    assert_eq!(replay_script(), replay_script());
}
