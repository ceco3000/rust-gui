mod support;

use rgui_graphics_core::Point;
use rgui_lang::{style, EventBinding, LayoutNodeId, LayoutTree, StyleSheet, Tag, ViewNode};
use rgui_runtime::InteractionRuntime;
use support::{
    enter_down, enter_up, press, release, space_down, space_up, tab, tab_up, TestEvent, VIEWPORT,
};

fn rack_styles() -> StyleSheet {
    style! { "
        .rack { width: 200px; height: 120px; padding: 4px; }
        .item { width: 80px; height: 30px; }
        .hidden { width: 0px; height: 0px; }
        .large-button { width: 120px; height: 80px; padding: 4px; }
        .inner-hit { width: 40px; height: 20px; }
        .badge { width: 10px; height: 10px; }
        .prefixed { width: 20px; height: 10px; }
        .panel-middle { width: 80px; height: 30px; }
    " }
}

fn button(id: &str, class: &str, event: TestEvent) -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Button)
        .class_str(class)
        .id(id)
        .event(EventBinding {
            name: "click",
            message: event,
        })
}

fn rack() -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(button("a", "item", TestEvent::ButtonA))
        .extend_child(button("b", "item", TestEvent::ButtonB))
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn rack_with_badge() -> ViewNode<TestEvent> {
    let badge = ViewNode::new(Tag::Label).class_str("badge");
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(button("a", "item", TestEvent::ButtonA).extend_child(badge))
        .extend_child(button("b", "item", TestEvent::ButtonB))
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn rack_with_prefix() -> ViewNode<TestEvent> {
    let prefix = ViewNode::new(Tag::Label).class_str("prefixed");
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(prefix)
        .extend_child(button("a", "item", TestEvent::ButtonA))
        .extend_child(button("b", "item", TestEvent::ButtonB))
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn rack_with_changed_middle_id() -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(button("a", "item", TestEvent::ButtonA))
        .extend_child(button("changed", "item", TestEvent::ButtonB))
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn rack_with_middle_tag_changed() -> ViewNode<TestEvent> {
    let middle = ViewNode::new(Tag::Panel)
        .class_str("panel-middle")
        .id("b")
        .event(EventBinding {
            name: "click",
            message: TestEvent::ButtonB,
        });
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(button("a", "item", TestEvent::ButtonA))
        .extend_child(middle)
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn rack_with_hidden_middle() -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(button("a", "item", TestEvent::ButtonA))
        .extend_child(button("b", "item hidden", TestEvent::ButtonB))
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn rack_without_middle() -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(button("a", "item", TestEvent::ButtonA))
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn single_button_rack() -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .extend_child(button("only", "item", TestEvent::ButtonA))
}

fn no_button_rack() -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .extend_child(ViewNode::new(Tag::Label).class_str("badge"))
}

fn nested_button_view() -> ViewNode<TestEvent> {
    let inner = ViewNode::new(Tag::Panel)
        .class_str("inner-hit")
        .event(EventBinding {
            name: "click",
            message: TestEvent::InnerButton,
        });
    let outer = button("outer", "large-button", TestEvent::OuterButton).extend_child(inner);
    let other = button("b", "item", TestEvent::ButtonB);
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(outer)
        .extend_child(other)
}

fn id_at_path(layout: &LayoutTree, path: &[usize]) -> LayoutNodeId {
    layout
        .nodes()
        .iter()
        .find(|node| node.source_path == path)
        .unwrap_or_else(|| panic!("missing layout node at path {path:?}"))
        .id
}

fn center_of_path(layout: &LayoutTree, path: &[usize]) -> Point {
    let node = layout
        .nodes()
        .iter()
        .find(|node| node.source_path == path)
        .unwrap_or_else(|| panic!("missing layout node at path {path:?}"));
    Point::new(
        node.border_box.x + node.border_box.width / 2.0,
        node.border_box.y + node.border_box.height / 2.0,
    )
}

#[test]
fn tab_and_shift_tab_cycle_visible_buttons_in_preorder() {
    let mut runtime = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
    let first = id_at_path(runtime.layout(), &[0]);
    let second = id_at_path(runtime.layout(), &[1]);
    let third = id_at_path(runtime.layout(), &[2]);

    assert_eq!(runtime.focused_node(), None);
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(first));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(second));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(third));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(first));

    assert!(runtime.dispatch(tab(true)).is_empty());
    assert_eq!(runtime.focused_node(), Some(third));
    assert!(runtime.dispatch(tab(true)).is_empty());
    assert_eq!(runtime.focused_node(), Some(second));
    assert!(runtime.dispatch(tab(true)).is_empty());
    assert_eq!(runtime.focused_node(), Some(first));
    assert!(runtime.dispatch(tab(true)).is_empty());
    assert_eq!(runtime.focused_node(), Some(third));

    assert!(runtime.dispatch(tab_up(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(third));
    assert!(runtime.dispatch(tab_up(true)).is_empty());
    assert_eq!(runtime.focused_node(), Some(third));
}

#[test]
fn tab_from_none_single_and_no_candidates_matches_specification() {
    let mut forward = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
    assert!(forward.dispatch(tab(false)).is_empty());
    assert_eq!(
        forward.focused_node(),
        Some(id_at_path(forward.layout(), &[0]))
    );

    let mut backward = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
    assert!(backward.dispatch(tab(true)).is_empty());
    assert_eq!(
        backward.focused_node(),
        Some(id_at_path(backward.layout(), &[2]))
    );

    let mut single = InteractionRuntime::new(single_button_rack(), &rack_styles(), VIEWPORT);
    let only = id_at_path(single.layout(), &[0]);
    assert!(single.dispatch(tab(false)).is_empty());
    assert_eq!(single.focused_node(), Some(only));
    assert!(single.dispatch(tab(true)).is_empty());
    assert_eq!(single.focused_node(), Some(only));

    let mut none = InteractionRuntime::new(no_button_rack(), &rack_styles(), VIEWPORT);
    assert!(none.dispatch(tab(false)).is_empty());
    assert_eq!(none.focused_node(), None);
    assert!(none.dispatch(tab(true)).is_empty());
    assert_eq!(none.focused_node(), None);
}

#[test]
fn invisible_buttons_are_excluded_from_focus_candidates() {
    let mut runtime = InteractionRuntime::new(
        ViewNode::new(Tag::Column)
            .class_str("rack")
            .extend_child(button("hidden", "item hidden", TestEvent::ButtonA))
            .extend_child(button("visible", "item", TestEvent::ButtonB)),
        &rack_styles(),
        VIEWPORT,
    );
    let visible = id_at_path(runtime.layout(), &[1]);
    let hidden = id_at_path(runtime.layout(), &[0]);
    assert!(!runtime.layout().node(hidden).unwrap().visible);

    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(visible));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(visible));
    assert!(runtime.dispatch(tab(true)).is_empty());
    assert_eq!(runtime.focused_node(), Some(visible));
}

#[test]
fn click_transfers_focus_to_nearest_visible_button_and_non_button_keeps_focus() {
    let mut runtime = InteractionRuntime::new(nested_button_view(), &rack_styles(), VIEWPORT);
    let outer = id_at_path(runtime.layout(), &[0]);
    let other = id_at_path(runtime.layout(), &[1]);

    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(outer));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(other));

    let inner_center = center_of_path(runtime.layout(), &[0, 0]);
    assert!(runtime
        .dispatch(press(inner_center.x, inner_center.y))
        .is_empty());
    assert_eq!(
        runtime.dispatch(release(inner_center.x, inner_center.y)),
        vec![TestEvent::InnerButton, TestEvent::OuterButton,]
    );
    assert_eq!(runtime.focused_node(), Some(outer));

    assert!(runtime.dispatch(press(160.0, 20.0)).is_empty());
    assert!(runtime.dispatch(release(160.0, 20.0)).is_empty());
    assert_eq!(runtime.focused_node(), Some(outer));
}

#[test]
fn sync_preserves_focus_by_path_and_id_even_when_node_id_changes() {
    let mut runtime = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert!(runtime.dispatch(tab(false)).is_empty());
    let old_focus = runtime.focused_node().unwrap();
    assert_eq!(
        runtime
            .layout()
            .node(old_focus)
            .unwrap()
            .source_id
            .as_deref(),
        Some("b")
    );

    runtime.sync(rack_with_badge(), &rack_styles(), VIEWPORT);
    let new_focus = runtime.focused_node().unwrap();
    assert_ne!(old_focus, new_focus);
    assert_eq!(new_focus, id_at_path(runtime.layout(), &[1]));
    let node = runtime.layout().node(new_focus).unwrap();
    assert!(node.visible);
    assert_eq!(node.tag, Tag::Button);
    assert_eq!(node.source_id.as_deref(), Some("b"));
}

#[test]
fn sync_clears_focus_when_path_id_tag_visibility_or_existence_is_invalidated() {
    let cases: Vec<(&str, ViewNode<TestEvent>)> = vec![
        ("path shifted", rack_with_prefix()),
        ("source id changed", rack_with_changed_middle_id()),
        ("tag changed", rack_with_middle_tag_changed()),
        ("became invisible", rack_with_hidden_middle()),
        ("removed", rack_without_middle()),
    ];

    for (label, next_view) in cases {
        let mut runtime = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
        assert!(runtime.dispatch(tab(false)).is_empty(), "{label}");
        assert!(runtime.dispatch(tab(false)).is_empty(), "{label}");
        assert_eq!(
            runtime
                .layout()
                .node(runtime.focused_node().unwrap())
                .unwrap()
                .source_id
                .as_deref(),
            Some("b"),
            "{label}"
        );

        runtime.sync(next_view, &rack_styles(), VIEWPORT);
        assert_eq!(runtime.focused_node(), None, "{label}");
        assert!(runtime.dispatch(enter_down()).is_empty(), "{label}");
        assert!(runtime.dispatch(space_down(false)).is_empty(), "{label}");
    }
}

#[test]
fn enter_and_space_activate_focused_button_and_keyup_does_not_repeat() {
    let button = ViewNode::new(Tag::Button)
        .class_str("item")
        .id("a")
        .event(EventBinding {
            name: "click",
            message: TestEvent::ButtonA,
        })
        .event(EventBinding {
            name: "click",
            message: TestEvent::Parent,
        });
    let root = ViewNode::new(Tag::Column)
        .class_str("rack")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(button);
    let mut runtime = InteractionRuntime::new(root, &rack_styles(), VIEWPORT);
    let focused = id_at_path(runtime.layout(), &[0]);

    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(focused));
    assert_eq!(
        runtime.dispatch(enter_down()),
        vec![TestEvent::ButtonA, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(focused));
    assert!(runtime.dispatch(enter_up()).is_empty());
    assert_eq!(runtime.focused_node(), Some(focused));

    assert_eq!(
        runtime.dispatch(space_down(false)),
        vec![TestEvent::ButtonA, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(
        runtime.dispatch(space_down(true)),
        vec![TestEvent::ButtonA, TestEvent::Parent, TestEvent::Root]
    );
    assert!(runtime.dispatch(space_up(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(focused));
}

#[test]
fn keyboard_activation_keeps_pointer_press_state_intact() {
    let mut runtime = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
    let center = center_of_path(runtime.layout(), &[0]);

    assert!(runtime.dispatch(tab(false)).is_empty());
    assert!(runtime.dispatch(press(center.x, center.y)).is_empty());
    assert_eq!(runtime.dispatch(enter_down()), vec![TestEvent::ButtonA]);
    assert_eq!(
        runtime.dispatch(release(center.x, center.y)),
        vec![TestEvent::ButtonA]
    );
}

#[test]
fn keyboard_activation_without_focus_is_inert() {
    let mut runtime = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
    assert!(runtime.dispatch(enter_down()).is_empty());
    assert!(runtime.dispatch(space_down(false)).is_empty());
    assert!(runtime.dispatch(space_down(true)).is_empty());
    assert_eq!(runtime.focused_node(), None);
}
