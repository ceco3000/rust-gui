use rgui_lang::Length;
mod support;

use rgui_graphics_core::{DisplayList, Point, Rect, RenderTarget};
use rgui_lang::{
    EventBinding, LayoutNode, LayoutNodeId, LayoutTree, Overflow, ScrollOffset, Selector,
    SelectorPart, Style, StyleRule, StyleSheet, Tag, Transform, ViewNode, ZIndex,
};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{invalid_points, press, release, tab, wheel, TestEvent, VIEWPORT};

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn button(id: &str, class: &str, message: TestEvent) -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Button)
        .id(id)
        .class_str(class)
        .event(EventBinding {
            name: "click",
            message,
        })
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3,
        "rect x mismatch: actual={actual:?}, expected={expected:?}"
    );
    assert!(
        (actual.y - expected.y).abs() <= 1e-3,
        "rect y mismatch: actual={actual:?}, expected={expected:?}"
    );
    assert!(
        (actual.width - expected.width).abs() <= 1e-3,
        "rect width mismatch: actual={actual:?}, expected={expected:?}"
    );
    assert!(
        (actual.height - expected.height).abs() <= 1e-3,
        "rect height mismatch: actual={actual:?}, expected={expected:?}"
    );
}

fn assert_geometry_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for coordinate in [
            node.translate.x,
            node.translate.y,
            node.border_box.x,
            node.border_box.y,
            node.content_box.x,
            node.content_box.y,
            node.clip_rect.x,
            node.clip_rect.y,
        ] {
            assert!(coordinate.is_finite(), "non-finite coordinate in {node:?}");
        }
        for length in [
            node.border_box.width,
            node.border_box.height,
            node.content_box.width,
            node.content_box.height,
            node.clip_rect.width,
            node.clip_rect.height,
        ] {
            assert!(length.is_finite(), "non-finite extent in {node:?}");
            assert!(length >= 0.0, "negative extent in {node:?}");
        }
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
    }
}

fn visible_center(node: &LayoutNode) -> Point {
    let visible = node
        .border_box
        .intersection(node.clip_rect)
        .unwrap_or(node.border_box);
    Point::new(
        visible.x + visible.width * 0.5,
        visible.y + visible.height * 0.5,
    )
}

fn numeric_scene(x: f32, y: f32) -> (ViewNode<TestEvent>, StyleSheet) {
    let base = rgui_lang::style! { "
        .root { width: 160px; height: 100px; flex-direction: column; align-items: flex-start; }
        .stable { width: 44px; height: 20px; flex-shrink: 0; }
        .scroller { width: 50px; height: 30px; flex-shrink: 0; overflow: scroll; flex-direction: column; align-items: flex-start; }
        .spacer { width: 80px; height: 60px; flex-shrink: 0; }
        .target { width: 30px; height: 20px; flex-shrink: 0; }
    " };
    let translated = StyleSheet::new(vec![class_rule(
        "target",
        Style {
            transform: Some(Transform::Translate {
                x: Length::Px(x),
                y: Length::Px(y),
            }),
            ..Style::default()
        },
    )]);
    let view_node = ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(button("stable", "stable", TestEvent::Target))
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("scroller")
                .class_str("scroller")
                .extend_child(ViewNode::new(Tag::Panel).id("spacer").class_str("spacer")),
        )
        .extend_child(ViewNode::new(Tag::Panel).id("target").class_str("target"));
    (view_node, StyleSheet::merge([base, translated]))
}

#[test]
fn non_finite_and_extreme_translate_preserve_safe_state_and_repeatable_input() {
    let cases = [
        (f32::NAN, f32::INFINITY),
        (f32::NEG_INFINITY, -0.0),
        (-0.0, 0.0),
        (f32::MAX, -f32::MAX),
        (f32::MIN, f32::MAX / 2.0),
    ];
    for (x, y) in cases {
        let (view_node, sheet) = numeric_scene(x, y);
        let mut runtime =
            InteractionRuntime::<TestEvent>::new(view_node, &sheet, RenderTarget::new(160, 100));
        assert_geometry_safe(runtime.layout());
        for point in [
            Point::new(0.0, 0.0),
            Point::new(10.0, 10.0),
            Point::new(159.0, 99.0),
            Point::new(f32::MAX, f32::MAX),
            Point::new(f32::MIN, f32::MAX),
        ] {
            let _ = runtime.layout().hit_test(point);
        }
        for point in invalid_points() {
            assert_eq!(runtime.layout().hit_test(point), None);
        }

        let stable_id = node_by_id(runtime.layout(), "stable").id;
        let before = runtime.layout().clone();
        for point in invalid_points() {
            assert!(runtime
                .dispatch(InputEvent::PointerMove { position: point })
                .is_empty());
            assert!(runtime
                .dispatch(InputEvent::PointerPress { position: point })
                .is_empty());
            assert!(runtime
                .dispatch(InputEvent::PointerRelease { position: point })
                .is_empty());
            assert!(runtime
                .dispatch(InputEvent::Wheel {
                    position: point,
                    delta: Point::new(0.0, 10.0),
                })
                .is_empty());
            assert!(runtime
                .dispatch(InputEvent::Wheel {
                    position: Point::new(10.0, 25.0),
                    delta: point,
                })
                .is_empty());
        }
        assert_eq!(runtime.layout(), &before);
        assert_eq!(runtime.focused_node(), None);

        assert!(runtime.dispatch(press(10.0, 10.0)).is_empty());
        for point in invalid_points() {
            assert!(runtime
                .dispatch(InputEvent::PointerPress { position: point })
                .is_empty());
            assert!(runtime
                .dispatch(InputEvent::PointerRelease { position: point })
                .is_empty());
        }
        assert_eq!(
            runtime.dispatch(release(10.0, 10.0)),
            vec![TestEvent::Target, TestEvent::Root]
        );
        assert_eq!(runtime.focused_node(), Some(stable_id));
        for _ in 0..3 {
            assert!(runtime.dispatch(release(10.0, 10.0)).is_empty());
            assert!(runtime.dispatch(press(10.0, 10.0)).is_empty());
            assert_eq!(
                runtime.dispatch(release(10.0, 10.0)),
                vec![TestEvent::Target, TestEvent::Root]
            );
        }
    }
}

#[test]
fn translated_clipped_z_index_button_hits_final_geometry_and_bubbles() {
    let sheet = rgui_lang::style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .clip { width: 60px; height: 40px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; transform: translate(20px, 10px); }
        .button { width: 30px; height: 20px; flex-shrink: 0; z-index: 3; transform: translate(25px, 10px); background-color: #2563eb; }
    " };
    let view_node = ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("clip")
                .class_str("clip")
                .event(EventBinding {
                    name: "click",
                    message: TestEvent::Parent,
                })
                .extend_child(button("button", "button", TestEvent::Target)),
        );
    let mut runtime = InteractionRuntime::new(view_node, &sheet, VIEWPORT);
    let button_id = node_by_id(runtime.layout(), "button").id;
    let button_node = node_by_id(runtime.layout(), "button");
    let clip_node = node_by_id(runtime.layout(), "clip");
    assert_rect(clip_node.border_box, Rect::new(20.0, 10.0, 60.0, 40.0));
    assert_rect(button_node.border_box, Rect::new(45.0, 20.0, 30.0, 20.0));
    assert_eq!(button_node.z_index, ZIndex::Integer(3));
    assert_eq!(button_node.overflow_x, Overflow::Visible);
    assert_rect(button_node.clip_rect, clip_node.border_box);
    assert!(button_node.visible);
    let hit = visible_center(button_node);

    assert_ne!(
        runtime.layout().hit_test(Point::new(22.0, 15.0)),
        Some(button_id)
    );
    assert!(runtime.dispatch(press(22.0, 15.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(22.0, 15.0)),
        vec![TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), None);

    assert_eq!(runtime.layout().hit_test(hit), Some(button_id));
    assert!(runtime.dispatch(press(hit.x, hit.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(hit.x, hit.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(button_id));
}

fn replay_sheet() -> StyleSheet {
    rgui_lang::style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .clip { position: relative; width: 130px; height: 85px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; transform: translate(10px, 5px); }
        .mixed { width: 80px; height: 60px; flex-shrink: 0; overflow: scroll; flex-direction: column; align-items: flex-start; transform: translate(5px, 5px); }
        .content { width: 180px; height: 140px; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .spacer { width: 80px; height: 20px; flex-shrink: 0; }
        .scroll_button { width: 60px; height: 25px; flex-shrink: 0; z-index: 3; transform: translate(15px, 10px); }
        .fixed_box { position: fixed; left: 65px; top: 30px; width: 45px; height: 35px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; z-index: 4; transform: translate(-10px, -5px); }
        .fixed_button { width: 25px; height: 20px; flex-shrink: 0; z-index: 5; transform: translate(5px, 7px); }
        .top { position: absolute; left: 100px; top: 50px; width: 35px; height: 25px; z-index: 2; transform: translate(15px, 10px); }
    " }
}

fn replay_view(button_message: TestEvent) -> ViewNode<TestEvent> {
    let scroll_button = button("scroll_button", "scroll_button", button_message);
    let content = ViewNode::new(Tag::Column)
        .id("content")
        .class_str("content")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Container,
        })
        .extend_child(ViewNode::new(Tag::Panel).id("spacer").class_str("spacer"))
        .extend_child(scroll_button);
    let mixed = ViewNode::new(Tag::Column)
        .id("mixed")
        .class_str("mixed")
        .extend_child(content)
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("fixed_box")
                .class_str("fixed_box")
                .event(EventBinding {
                    name: "click",
                    message: TestEvent::OuterButton,
                })
                .extend_child(button("fixed_button", "fixed_button", TestEvent::ButtonA)),
        );
    let clip = ViewNode::new(Tag::Column)
        .id("clip")
        .class_str("clip")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Parent,
        })
        .extend_child(mixed);
    let top = ViewNode::new(Tag::Panel)
        .id("top")
        .class_str("top")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Other,
        });
    ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(clip)
        .extend_child(top)
}

#[derive(Debug, Clone, PartialEq)]
struct ReplaySnapshot {
    messages: Vec<TestEvent>,
    focus: Option<LayoutNodeId>,
    layout: LayoutTree,
    display_list: DisplayList,
    scroll_offsets: Vec<(Vec<usize>, rgui_lang::ScrollOffset)>,
    hit_tests: Vec<Option<LayoutNodeId>>,
}

fn replay_snapshot(
    messages: Vec<TestEvent>,
    runtime: &InteractionRuntime<TestEvent>,
) -> ReplaySnapshot {
    let layout = runtime.layout();
    let scroll_offsets = layout
        .nodes()
        .iter()
        .filter_map(|node| {
            layout
                .applied_scroll_offset(&node.source_path)
                .map(|offset| (node.source_path.clone(), offset))
        })
        .collect();
    let mut hit_points = vec![
        Point::new(0.0, 0.0),
        Point::new(20.0, 20.0),
        Point::new(60.0, 52.0),
        Point::new(132.0, 77.0),
        Point::new(147.0, 75.0),
        Point::new(159.0, 99.0),
    ];
    for id in ["scroll_button", "fixed_button", "top", "clip"] {
        hit_points.push(visible_center(node_by_id(layout, id)));
    }
    let hit_tests = hit_points
        .into_iter()
        .map(|point| layout.hit_test(point))
        .collect();
    ReplaySnapshot {
        messages,
        focus: runtime.focused_node(),
        layout: layout.clone(),
        display_list: layout.display_list(),
        scroll_offsets,
        hit_tests,
    }
}

fn push_replay_step(
    history: &mut Vec<ReplaySnapshot>,
    runtime: &mut InteractionRuntime<TestEvent>,
    event: InputEvent,
) {
    let messages = runtime.dispatch(event);
    history.push(replay_snapshot(messages, runtime));
}

fn replay_script() -> Vec<ReplaySnapshot> {
    let mut runtime = InteractionRuntime::new(
        replay_view(TestEvent::Target),
        &replay_sheet(),
        RenderTarget::new(200, 120),
    );
    let mut history = vec![replay_snapshot(Vec::new(), &runtime)];
    let top_id = node_by_id(runtime.layout(), "top").id;
    let fixed_button_id = node_by_id(runtime.layout(), "fixed_button").id;
    let scroll_button_id = node_by_id(runtime.layout(), "scroll_button").id;
    let fixed_box = node_by_id(runtime.layout(), "fixed_box");
    let fixed_button = node_by_id(runtime.layout(), "fixed_button");
    let top = node_by_id(runtime.layout(), "top");
    assert_rect(fixed_box.border_box, Rect::new(70.0, 35.0, 45.0, 35.0));
    assert_rect(fixed_box.clip_rect, Rect::new(15.0, 10.0, 80.0, 60.0));
    assert!(fixed_box.visible);
    assert_rect(top.border_box, Rect::new(115.0, 60.0, 35.0, 25.0));
    assert!(fixed_box.stacking_order < top.stacking_order);
    assert_rect(fixed_button.clip_rect, Rect::new(70.0, 35.0, 25.0, 35.0));
    assert!(fixed_button.visible);

    for point in invalid_points() {
        push_replay_step(
            &mut history,
            &mut runtime,
            InputEvent::PointerPress { position: point },
        );
        push_replay_step(
            &mut history,
            &mut runtime,
            InputEvent::PointerRelease { position: point },
        );
        push_replay_step(
            &mut history,
            &mut runtime,
            InputEvent::Wheel {
                position: point,
                delta: Point::new(0.0, 10.0),
            },
        );
    }

    let initial_scroll_button = visible_center(node_by_id(runtime.layout(), "scroll_button"));
    assert_eq!(
        runtime.layout().hit_test(initial_scroll_button),
        Some(scroll_button_id)
    );
    push_replay_step(
        &mut history,
        &mut runtime,
        press(initial_scroll_button.x, initial_scroll_button.y),
    );
    push_replay_step(
        &mut history,
        &mut runtime,
        release(initial_scroll_button.x, initial_scroll_button.y),
    );
    assert_eq!(
        history.last().unwrap().messages,
        vec![
            TestEvent::Target,
            TestEvent::Container,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );

    push_replay_step(
        &mut history,
        &mut runtime,
        wheel(initial_scroll_button.x, initial_scroll_button.y, 20.0, 15.0),
    );
    let mixed_path = node_by_id(runtime.layout(), "mixed").source_path.clone();
    assert_eq!(
        runtime.layout().applied_scroll_offset(&mixed_path),
        Some(rgui_lang::ScrollOffset { x: 20.0, y: 15.0 })
    );

    let fixed_center = visible_center(node_by_id(runtime.layout(), "fixed_button"));
    assert_eq!(
        runtime.layout().hit_test(fixed_center),
        Some(fixed_button_id)
    );
    let before_fixed_wheel = runtime.layout().clone();
    push_replay_step(
        &mut history,
        &mut runtime,
        wheel(fixed_center.x, fixed_center.y, 5.0, 5.0),
    );
    assert_ne!(runtime.layout(), &before_fixed_wheel);
    assert_eq!(
        runtime.layout().applied_scroll_offset(&mixed_path),
        Some(rgui_lang::ScrollOffset { x: 25.0, y: 20.0 })
    );
    assert_rect(
        node_by_id(runtime.layout(), "fixed_box").border_box,
        Rect::new(45.0, 15.0, 45.0, 35.0),
    );
    let fixed_center = visible_center(node_by_id(runtime.layout(), "fixed_button"));
    assert_eq!(
        runtime.layout().hit_test(fixed_center),
        Some(fixed_button_id)
    );
    push_replay_step(
        &mut history,
        &mut runtime,
        press(fixed_center.x, fixed_center.y),
    );
    push_replay_step(
        &mut history,
        &mut runtime,
        release(fixed_center.x, fixed_center.y),
    );
    assert_eq!(
        history.last().unwrap().messages,
        vec![
            TestEvent::ButtonA,
            TestEvent::OuterButton,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );

    let top_center = visible_center(node_by_id(runtime.layout(), "top"));
    assert_eq!(runtime.layout().hit_test(top_center), Some(top_id));
    push_replay_step(
        &mut history,
        &mut runtime,
        press(top_center.x, top_center.y),
    );
    push_replay_step(
        &mut history,
        &mut runtime,
        release(top_center.x, top_center.y),
    );
    assert_eq!(
        history.last().unwrap().messages,
        vec![TestEvent::Other, TestEvent::Root]
    );

    push_replay_step(&mut history, &mut runtime, tab(false));
    assert_eq!(runtime.focused_node(), Some(scroll_button_id));
    let scrolled_center = visible_center(node_by_id(runtime.layout(), "scroll_button"));
    assert_eq!(
        runtime.layout().hit_test(scrolled_center),
        Some(scroll_button_id)
    );
    runtime.sync(
        replay_view(TestEvent::TargetSecond),
        &replay_sheet(),
        RenderTarget::new(200, 120),
    );
    history.push(replay_snapshot(Vec::new(), &runtime));
    assert_eq!(
        runtime.layout().applied_scroll_offset(&mixed_path),
        Some(rgui_lang::ScrollOffset { x: 25.0, y: 20.0 })
    );
    assert_eq!(runtime.focused_node(), Some(scroll_button_id));
    let synced_center = visible_center(node_by_id(runtime.layout(), "scroll_button"));
    assert_eq!(
        runtime.layout().hit_test(synced_center),
        Some(scroll_button_id)
    );
    push_replay_step(
        &mut history,
        &mut runtime,
        press(synced_center.x, synced_center.y),
    );
    push_replay_step(
        &mut history,
        &mut runtime,
        release(synced_center.x, synced_center.y),
    );
    assert_eq!(
        history.last().unwrap().messages,
        vec![
            TestEvent::TargetSecond,
            TestEvent::Container,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
    push_replay_step(
        &mut history,
        &mut runtime,
        release(synced_center.x, synced_center.y),
    );
    assert!(history.last().unwrap().messages.is_empty());
    history
}

#[test]
fn wheel_crosses_fixed_ancestor_only_when_effective_transform_contains_it() {
    let base = rgui_lang::style! { "
        .root { width: 160px; height: 120px; flex-direction: column; align-items: flex-start; }
        .outer { width: 100px; height: 70px; flex-shrink: 0; overflow: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 40px; height: 160px; flex-shrink: 0; }
        .fixed_box { position: fixed; left: 0px; top: 0px; width: 100px; height: 70px; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .target { width: 60px; height: 30px; flex-shrink: 0; }
    " };
    let transformed = StyleSheet::merge([
        base.clone(),
        StyleSheet::new(vec![class_rule(
            "outer",
            Style {
                transform: Some(Transform::Translate {
                    x: Length::Px(0.0),
                    y: Length::Px(0.0),
                }),
                ..Style::default()
            },
        )]),
    ]);
    let view_node: ViewNode<TestEvent> = ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("outer")
                .class_str("outer")
                .extend_child(ViewNode::new(Tag::Panel).id("tall").class_str("tall"))
                .extend_child(
                    ViewNode::new(Tag::Column)
                        .id("fixed_box")
                        .class_str("fixed_box")
                        .extend_child(button("target", "target", TestEvent::Target)),
                ),
        );

    for (sheet, expected_y) in [(&base, 0.0), (&transformed, 15.0)] {
        let mut runtime = InteractionRuntime::<TestEvent>::new(
            view_node.clone(),
            sheet,
            RenderTarget::new(160, 120),
        );
        let outer_path = node_by_id(runtime.layout(), "outer").source_path.clone();
        let target_center = visible_center(node_by_id(runtime.layout(), "target"));
        assert!(runtime
            .dispatch(wheel(target_center.x, target_center.y, 0.0, 15.0))
            .is_empty());
        assert_eq!(
            runtime.layout().applied_scroll_offset(&outer_path),
            Some(rgui_lang::ScrollOffset {
                x: 0.0,
                y: expected_y
            })
        );
    }
}

fn auto_context_scene(outside_z: i32) -> (ViewNode<TestEvent>, StyleSheet) {
    let base = rgui_lang::style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .outside { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; }
        .ctx { position: relative; left: 20px; top: 20px; width: 100px; height: 70px; flex-shrink: 0; overflow: scroll; flex-direction: column; align-items: flex-start; transform: translate(0px, 0px); }
        .child { width: 60px; height: 30px; flex-shrink: 0; }
        .tall { width: 40px; height: 120px; flex-shrink: 0; }
    " };
    let outside_style = StyleSheet::new(vec![class_rule(
        "outside",
        Style {
            z_index: Some(ZIndex::Integer(outside_z)),
            ..Style::default()
        },
    )]);
    let view_node = ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("outside")
                .class_str("outside")
                .event(EventBinding {
                    name: "click",
                    message: TestEvent::Other,
                }),
        )
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("ctx")
                .class_str("ctx")
                .event(EventBinding {
                    name: "click",
                    message: TestEvent::Parent,
                })
                .extend_child(
                    ViewNode::new(Tag::Panel)
                        .id("child")
                        .class_str("child")
                        .event(EventBinding {
                            name: "click",
                            message: TestEvent::Target,
                        }),
                )
                .extend_child(ViewNode::new(Tag::Panel).id("tall").class_str("tall")),
        );
    (view_node, StyleSheet::merge([base, outside_style]))
}

#[test]
fn auto_transform_context_selects_pointer_and_wheel_target_from_final_stacking_order() {
    let point = Point::new(35.0, 30.0);
    for (outside_z, outside_wins) in [(1, true), (-1, false)] {
        let (view_node, sheet) = auto_context_scene(outside_z);
        let mut runtime = InteractionRuntime::new(view_node, &sheet, VIEWPORT);
        let ctx_path = node_by_id(runtime.layout(), "ctx").source_path.clone();
        let ctx = node_by_id(runtime.layout(), "ctx");
        let outside = node_by_id(runtime.layout(), "outside");
        let child = node_by_id(runtime.layout(), "child");
        assert_eq!(ctx.z_index, ZIndex::Auto);
        assert!(ctx.stacking_context);
        assert!(outside.stacking_context);
        assert!(ctx.clip_rect.contains(point));
        assert!(child.clip_rect.contains(point));
        assert!(outside.border_box.contains(point));
        if outside_wins {
            assert!(ctx.stacking_order < outside.stacking_order);
            assert_eq!(runtime.layout().hit_test(point), Some(outside.id));
        } else {
            assert!(outside.stacking_order < ctx.stacking_order);
            assert_eq!(runtime.layout().hit_test(point), Some(child.id));
        }

        assert!(runtime.dispatch(press(point.x, point.y)).is_empty());
        let messages = runtime.dispatch(release(point.x, point.y));
        if outside_wins {
            assert_eq!(messages, vec![TestEvent::Other, TestEvent::Root]);
        } else {
            assert_eq!(
                messages,
                vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
            );
        }

        assert!(runtime
            .dispatch(wheel(point.x, point.y, 0.0, 20.0))
            .is_empty());
        let expected_offset = if outside_wins {
            rgui_lang::ScrollOffset::default()
        } else {
            rgui_lang::ScrollOffset { x: 0.0, y: 20.0 }
        };
        assert_eq!(
            runtime.layout().applied_scroll_offset(&ctx_path),
            Some(expected_offset)
        );
    }
}

fn fixed_clip_pointer_scene(transformed_ancestor: bool) -> (ViewNode<TestEvent>, StyleSheet) {
    let base = rgui_lang::style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .scroller { width: 100px; height: 60px; flex-shrink: 0; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 40px; height: 100px; flex-shrink: 0; }
        .fixed_button { position: fixed; left: 60px; top: 70px; width: 30px; height: 20px; }
    " };
    let sheet = if transformed_ancestor {
        StyleSheet::merge([
            base,
            StyleSheet::new(vec![class_rule(
                "scroller",
                Style {
                    transform: Some(Transform::Translate {
                        x: Length::Px(0.0),
                        y: Length::Px(0.0),
                    }),
                    ..Style::default()
                },
            )]),
        ])
    } else {
        base
    };
    let view_node = ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("scroller")
                .class_str("scroller")
                .event(EventBinding {
                    name: "click",
                    message: TestEvent::Parent,
                })
                .extend_child(ViewNode::new(Tag::Panel).id("tall").class_str("tall"))
                .extend_child(button("fixed_button", "fixed_button", TestEvent::Target)),
        );
    (view_node, sheet)
}

#[test]
fn fixed_under_transform_ancestor_respects_ancestor_clip_in_pointer_routing() {
    let initial_point = Point::new(75.0, 80.0);

    let (baseline_view, baseline_sheet) = fixed_clip_pointer_scene(false);
    let mut baseline = InteractionRuntime::new(baseline_view, &baseline_sheet, VIEWPORT);
    let baseline_button_id = node_by_id(baseline.layout(), "fixed_button").id;
    let baseline_scroller_path = node_by_id(baseline.layout(), "scroller")
        .source_path
        .clone();
    assert!(baseline
        .layout()
        .is_fixed_viewport_isolated(baseline_button_id));
    assert_eq!(
        baseline.layout().hit_test(initial_point),
        Some(baseline_button_id)
    );
    assert!(baseline
        .dispatch(wheel(initial_point.x, initial_point.y, 0.0, 30.0))
        .is_empty());
    assert_eq!(
        baseline
            .layout()
            .applied_scroll_offset(&baseline_scroller_path),
        Some(rgui_lang::ScrollOffset::default())
    );
    assert!(baseline
        .dispatch(press(initial_point.x, initial_point.y))
        .is_empty());
    assert_eq!(
        baseline.dispatch(release(initial_point.x, initial_point.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );

    let (transformed_view, transformed_sheet) = fixed_clip_pointer_scene(true);
    let mut transformed = InteractionRuntime::new(transformed_view, &transformed_sheet, VIEWPORT);
    let transformed_button_id = node_by_id(transformed.layout(), "fixed_button").id;
    let transformed_scroller_path = node_by_id(transformed.layout(), "scroller")
        .source_path
        .clone();
    assert!(!transformed
        .layout()
        .is_fixed_viewport_isolated(transformed_button_id));
    assert!(!node_by_id(transformed.layout(), "fixed_button").visible);
    assert_ne!(
        transformed.layout().hit_test(initial_point),
        Some(transformed_button_id)
    );
    assert!(transformed
        .dispatch(press(initial_point.x, initial_point.y))
        .is_empty());
    assert_eq!(
        transformed.dispatch(release(initial_point.x, initial_point.y)),
        vec![TestEvent::Root]
    );

    let scroll_point = Point::new(10.0, 10.0);
    assert!(transformed
        .dispatch(wheel(scroll_point.x, scroll_point.y, 0.0, 35.0))
        .is_empty());
    assert_eq!(
        transformed
            .layout()
            .applied_scroll_offset(&transformed_scroller_path),
        Some(rgui_lang::ScrollOffset { x: 0.0, y: 35.0 })
    );
    let fixed_button = node_by_id(transformed.layout(), "fixed_button");
    assert!(fixed_button.visible);
    let hit = visible_center(fixed_button);
    assert_eq!(
        transformed.layout().hit_test(hit),
        Some(transformed_button_id)
    );
    assert!(transformed.dispatch(press(hit.x, hit.y)).is_empty());
    assert_eq!(
        transformed.dispatch(release(hit.x, hit.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
}

fn conditional_replay_sheet() -> StyleSheet {
    rgui_lang::style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .default_spot { width: 30px; height: 20px; flex-shrink: 0; }
        .zero_spot { width: 30px; height: 20px; flex-shrink: 0; transform: translate(0px, 0px); }
        .scroller { width: 100px; height: 60px; flex-shrink: 0; overflow-y: scroll; flex-direction: column; align-items: flex-start; transform: translate(0px, 0px); }
        .tall { width: 40px; height: 100px; flex-shrink: 0; }
        .fixed_button { position: fixed; left: 60px; top: 70px; width: 30px; height: 20px; }
    " }
}

fn conditional_replay_view(
    fixed_message: TestEvent,
    default_message: TestEvent,
) -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("default_spot")
                .class_str("default_spot")
                .event(EventBinding {
                    name: "click",
                    message: default_message,
                }),
        )
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("zero_spot")
                .class_str("zero_spot")
                .event(EventBinding {
                    name: "click",
                    message: TestEvent::Container,
                }),
        )
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("scroller")
                .class_str("scroller")
                .event(EventBinding {
                    name: "click",
                    message: TestEvent::Parent,
                })
                .extend_child(ViewNode::new(Tag::Panel).id("tall").class_str("tall"))
                .extend_child(button("fixed_button", "fixed_button", fixed_message)),
        )
}

#[derive(Debug, Clone, PartialEq)]
struct ConditionalReplaySnapshot {
    messages: Vec<TestEvent>,
    focus: Option<LayoutNodeId>,
    layout: LayoutTree,
    display_list: DisplayList,
    scroll_offsets: Vec<(Vec<usize>, ScrollOffset)>,
    hit_tests: Vec<Option<LayoutNodeId>>,
}

fn conditional_replay_snapshot(
    messages: Vec<TestEvent>,
    runtime: &InteractionRuntime<TestEvent>,
) -> ConditionalReplaySnapshot {
    let layout = runtime.layout();
    let scroll_offsets = layout
        .nodes()
        .iter()
        .filter_map(|node| {
            layout
                .applied_scroll_offset(&node.source_path)
                .map(|offset| (node.source_path.clone(), offset))
        })
        .collect();
    let mut hit_points = vec![
        Point::new(0.0, 0.0),
        Point::new(10.0, 10.0),
        Point::new(15.0, 30.0),
        Point::new(75.0, 85.0),
        Point::new(120.0, 110.0),
    ];
    for id in ["default_spot", "zero_spot", "scroller", "fixed_button"] {
        hit_points.push(visible_center(node_by_id(layout, id)));
    }
    ConditionalReplaySnapshot {
        messages,
        focus: runtime.focused_node(),
        layout: layout.clone(),
        display_list: layout.display_list(),
        scroll_offsets,
        hit_tests: hit_points
            .into_iter()
            .map(|point| layout.hit_test(point))
            .collect(),
    }
}

fn push_conditional_replay_step(
    history: &mut Vec<ConditionalReplaySnapshot>,
    runtime: &mut InteractionRuntime<TestEvent>,
    event: InputEvent,
) {
    let messages = runtime.dispatch(event);
    history.push(conditional_replay_snapshot(messages, runtime));
}

fn conditional_replay_script() -> Vec<ConditionalReplaySnapshot> {
    let mut runtime = InteractionRuntime::new(
        conditional_replay_view(TestEvent::Target, TestEvent::Other),
        &conditional_replay_sheet(),
        VIEWPORT,
    );
    let mut history = vec![conditional_replay_snapshot(Vec::new(), &runtime)];
    let scroller_path = node_by_id(runtime.layout(), "scroller").source_path.clone();
    let default_spot = node_by_id(runtime.layout(), "default_spot");
    let zero_spot = node_by_id(runtime.layout(), "zero_spot");
    assert!(!default_spot.stacking_context);
    assert!(zero_spot.stacking_context);
    assert_eq!(zero_spot.z_index, ZIndex::Auto);
    assert!(!node_by_id(runtime.layout(), "fixed_button").visible);
    assert!(!runtime
        .layout()
        .is_fixed_viewport_isolated(node_by_id(runtime.layout(), "fixed_button").id));

    let default_center = visible_center(default_spot);
    push_conditional_replay_step(
        &mut history,
        &mut runtime,
        press(default_center.x, default_center.y),
    );
    push_conditional_replay_step(
        &mut history,
        &mut runtime,
        release(default_center.x, default_center.y),
    );
    assert_eq!(
        history.last().unwrap().messages,
        vec![TestEvent::Other, TestEvent::Root]
    );

    let zero_center = visible_center(node_by_id(runtime.layout(), "zero_spot"));
    push_conditional_replay_step(
        &mut history,
        &mut runtime,
        press(zero_center.x, zero_center.y),
    );
    push_conditional_replay_step(
        &mut history,
        &mut runtime,
        release(zero_center.x, zero_center.y),
    );
    assert_eq!(
        history.last().unwrap().messages,
        vec![TestEvent::Container, TestEvent::Root]
    );

    push_conditional_replay_step(&mut history, &mut runtime, wheel(10.0, 50.0, 0.0, 35.0));
    assert_eq!(
        runtime.layout().applied_scroll_offset(&scroller_path),
        Some(rgui_lang::ScrollOffset { x: 0.0, y: 35.0 })
    );
    let fixed_button = node_by_id(runtime.layout(), "fixed_button");
    assert!(fixed_button.visible);
    let fixed_center = visible_center(fixed_button);
    assert_eq!(
        runtime.layout().hit_test(fixed_center),
        Some(fixed_button.id)
    );
    push_conditional_replay_step(
        &mut history,
        &mut runtime,
        press(fixed_center.x, fixed_center.y),
    );
    push_conditional_replay_step(
        &mut history,
        &mut runtime,
        release(fixed_center.x, fixed_center.y),
    );
    assert_eq!(
        history.last().unwrap().messages,
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert!(runtime.focused_node().is_some());

    runtime.sync(
        conditional_replay_view(TestEvent::TargetSecond, TestEvent::Other),
        &conditional_replay_sheet(),
        VIEWPORT,
    );
    history.push(conditional_replay_snapshot(Vec::new(), &runtime));
    assert_eq!(
        runtime.layout().applied_scroll_offset(&scroller_path),
        Some(rgui_lang::ScrollOffset { x: 0.0, y: 35.0 })
    );
    let synced_button = node_by_id(runtime.layout(), "fixed_button");
    assert!(synced_button.visible);
    let synced_center = visible_center(synced_button);
    push_conditional_replay_step(
        &mut history,
        &mut runtime,
        press(synced_center.x, synced_center.y),
    );
    push_conditional_replay_step(
        &mut history,
        &mut runtime,
        release(synced_center.x, synced_center.y),
    );
    assert_eq!(
        history.last().unwrap().messages,
        vec![TestEvent::TargetSecond, TestEvent::Parent, TestEvent::Root]
    );
    push_conditional_replay_step(
        &mut history,
        &mut runtime,
        release(synced_center.x, synced_center.y),
    );
    assert!(history.last().unwrap().messages.is_empty());
    history
}

#[test]
fn zero_translate_and_conditional_fixed_scripts_replay_identically() {
    let first = conditional_replay_script();
    let second = conditional_replay_script();
    assert_eq!(first, second);
    assert_eq!(first.len(), second.len());
    assert!(first.iter().any(|snapshot| !snapshot.messages.is_empty()));
    assert!(first.iter().any(|snapshot| snapshot
        .scroll_offsets
        .iter()
        .any(|(_, offset)| offset.y > 0.0)));
    assert!(first.iter().any(|snapshot| snapshot.focus.is_some()));
}

#[test]
fn independent_runtimes_replay_translated_scrolled_synced_script_identically() {
    let first = replay_script();
    let second = replay_script();
    assert_eq!(first, second);
    assert_eq!(first.len(), second.len());
    assert!(first.iter().any(|snapshot| !snapshot.messages.is_empty()));
    assert!(first
        .iter()
        .any(|snapshot| snapshot.focus.is_some() && snapshot.messages.is_empty()));
    assert!(first.iter().any(|snapshot| snapshot
        .scroll_offsets
        .iter()
        .any(|(_, offset)| offset.x > 0.0 && offset.y > 0.0)));
}
