mod support;

use rgui_graphics_core::RenderTarget;
use rgui_lang::{style, view, LayoutTree, ScrollOffset, ViewNode};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{press, release, tab, wheel, TestEvent};

fn mixed_scroll_styles() -> rgui_lang::StyleSheet {
    style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: row; }
        .outer { width: 80px; height: 60px; overflow-x: scroll; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { width: 50px; height: 40px; overflow-x: visible; overflow-y: auto; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .target { width: 120px; height: 100px; flex-shrink: 0; background-color: #ff0000; }
        .button { width: 30px; height: 20px; flex-shrink: 0; }
    " }
}

fn mixed_scroll_view() -> ViewNode<TestEvent> {
    view! {
        <Row class="root">
            <Column id="outer" class="outer"><Column id="inner" class="inner"><Panel id="target" class="target" /></Column></Column>
            <Button id="action" class="button" label="Action" on-click={TestEvent::ButtonA} />
        </Row>
    }
}

fn path_for(tree: &LayoutTree, id: &str) -> Vec<usize> {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
        .source_path
        .clone()
}

fn non_scroll_ancestor_styles() -> rgui_lang::StyleSheet {
    style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: column; }
        .clip { width: 100px; height: 80px; overflow: clip; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .hidden { width: 90px; height: 70px; overflow: hidden; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .visible { width: 80px; height: 60px; overflow: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .button { width: 60px; height: 30px; flex-shrink: 0; }
    " }
}

fn non_scroll_ancestor_view() -> ViewNode<TestEvent> {
    view! {
        <Column class="root">
            <Column id="clip" class="clip">
                <Column id="hidden" class="hidden">
                    <Column id="visible" class="visible">
                        <Button id="action" class="button" label="Action" on-click={TestEvent::ButtonA} />
                    </Column>
                </Column>
            </Column>
        </Column>
    }
}

fn all_axes_non_scroll_styles() -> rgui_lang::StyleSheet {
    style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: row; }
        .outer { width: 80px; height: 60px; overflow-x: clip; overflow-y: hidden; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { width: 50px; height: 40px; overflow-x: visible; overflow-y: clip; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .target { width: 120px; height: 100px; flex-shrink: 0; background-color: #ff0000; }
        .button { width: 30px; height: 20px; flex-shrink: 0; }
    " }
}

fn two_scroll_view() -> ViewNode<TestEvent> {
    view! {
        <Row class="root">
            <Column id="left" class="left"><Panel id="left_target" class="target" /></Column>
            <Column id="right" class="right"><Panel id="right_target" class="target" /></Column>
        </Row>
    }
}

fn two_scroll_both_styles() -> rgui_lang::StyleSheet {
    style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; flex-direction: row; }
        .left { width: 80px; height: 60px; overflow-x: scroll; overflow-y: scroll; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .right { width: 80px; height: 60px; overflow-x: scroll; overflow-y: scroll; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .target { width: 200px; height: 200px; flex-shrink: 0; }
    " }
}

fn two_scroll_mixed_styles() -> rgui_lang::StyleSheet {
    style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; flex-direction: row; }
        .left { width: 80px; height: 60px; overflow-x: clip; overflow-y: scroll; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .right { width: 80px; height: 60px; overflow-x: auto; overflow-y: clip; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .target { width: 200px; height: 200px; flex-shrink: 0; }
    " }
}

fn two_scroll_non_scroll_styles() -> rgui_lang::StyleSheet {
    style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; flex-direction: row; }
        .left { width: 80px; height: 60px; overflow-x: clip; overflow-y: hidden; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .right { width: 80px; height: 60px; overflow-x: visible; overflow-y: clip; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .target { width: 200px; height: 200px; flex-shrink: 0; }
    " }
}

#[test]
fn wheel_routes_axes_to_different_ancestors_and_preserves_focus_and_press() {
    let styles = mixed_scroll_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(
        mixed_scroll_view(),
        &styles,
        RenderTarget::new(120, 100),
    );
    let outer = path_for(runtime.layout(), "outer");
    let inner = path_for(runtime.layout(), "inner");
    assert!(runtime.dispatch(wheel(10.0, 10.0, 12.0, 30.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer),
        Some(ScrollOffset { x: 12.0, y: 0.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner),
        Some(ScrollOffset { x: 0.0, y: 30.0 })
    );

    assert_eq!(runtime.focused_node(), None);
    assert!(runtime.dispatch(tab(false)).is_empty());
    let focused = runtime.focused_node().expect("button receives focus");
    assert!(runtime.dispatch(press(90.0, 10.0)).is_empty());
    assert!(runtime.dispatch(wheel(10.0, 10.0, 1.0, 2.0)).is_empty());
    assert_eq!(runtime.focused_node(), Some(focused));
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer),
        Some(ScrollOffset { x: 13.0, y: 0.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner),
        Some(ScrollOffset { x: 0.0, y: 32.0 })
    );
    assert_eq!(
        runtime.dispatch(release(90.0, 10.0)),
        vec![TestEvent::ButtonA]
    );
    assert_eq!(runtime.focused_node(), Some(focused));
}

#[test]
fn wheel_is_atomic_on_any_nonfinite_component_and_sync_keeps_either_scroll_axis() {
    let styles = mixed_scroll_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(
        mixed_scroll_view(),
        &styles,
        RenderTarget::new(120, 100),
    );
    let outer = path_for(runtime.layout(), "outer");
    let inner = path_for(runtime.layout(), "inner");
    assert!(runtime.dispatch(wheel(10.0, 10.0, 7.0, 9.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer),
        Some(ScrollOffset { x: 7.0, y: 0.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner),
        Some(ScrollOffset { x: 0.0, y: 9.0 })
    );
    let before_layout = runtime.layout().clone();
    for event in [
        wheel(10.0, 10.0, f32::NAN, 5.0),
        wheel(10.0, 10.0, 5.0, f32::INFINITY),
        wheel(f32::NEG_INFINITY, 10.0, 5.0, 5.0),
        wheel(10.0, f32::NAN, 5.0, 5.0),
    ] {
        assert!(runtime.dispatch(event).is_empty());
        assert_eq!(runtime.layout(), &before_layout);
    }

    let sync_only_y_scroll = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: column; }
        .outer { width: 80px; height: 60px; overflow-x: hidden; overflow-y: scroll; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { width: 50px; height: 40px; overflow-x: visible; overflow-y: auto; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .target { width: 120px; height: 100px; }
    " };
    let sync_view: ViewNode<TestEvent> = view! {
        <Column class="root"><Column id="outer" class="outer"><Column id="inner" class="inner"><Panel id="target" class="target" /></Column></Column></Column>
    };
    runtime.sync(sync_view, &sync_only_y_scroll, RenderTarget::new(120, 100));
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner),
        Some(ScrollOffset { x: 0.0, y: 9.0 })
    );
    assert!(runtime
        .dispatch(InputEvent::Wheel {
            position: rgui_graphics_core::Point::new(-10.0, -10.0),
            delta: rgui_graphics_core::Point::new(1.0, 1.0),
        })
        .is_empty());
}

#[test]
fn wheel_with_only_clip_hidden_visible_ancestors_leaves_state_unchanged() {
    let styles = non_scroll_ancestor_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(
        non_scroll_ancestor_view(),
        &styles,
        RenderTarget::new(120, 100),
    );
    assert!(runtime.dispatch(tab(false)).is_empty());
    let focused = runtime.focused_node().expect("button receives focus");
    let paths: Vec<_> = ["clip", "hidden", "visible", "action"]
        .into_iter()
        .map(|id| path_for(runtime.layout(), id))
        .collect();
    for path in &paths {
        assert_eq!(runtime.layout().applied_scroll_offset(path), None);
    }
    let before_layout = runtime.layout().clone();

    for event in [
        wheel(10.0, 10.0, 24.0, -36.0),
        wheel(10.0, 10.0, -12.0, 18.0),
    ] {
        assert!(runtime.dispatch(event).is_empty());
        assert_eq!(runtime.layout(), &before_layout);
        assert_eq!(runtime.focused_node(), Some(focused));
        for path in &paths {
            assert_eq!(runtime.layout().applied_scroll_offset(path), None);
        }
    }
}

#[test]
fn sync_removes_scroll_keys_when_every_axis_becomes_clip_hidden_or_visible() {
    let styles = mixed_scroll_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(
        mixed_scroll_view(),
        &styles,
        RenderTarget::new(120, 100),
    );
    let outer = path_for(runtime.layout(), "outer");
    let inner = path_for(runtime.layout(), "inner");
    assert!(runtime.dispatch(wheel(10.0, 10.0, 12.0, 30.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer),
        Some(ScrollOffset { x: 12.0, y: 0.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner),
        Some(ScrollOffset { x: 0.0, y: 30.0 })
    );

    let non_scroll_styles = all_axes_non_scroll_styles();
    runtime.sync(
        mixed_scroll_view(),
        &non_scroll_styles,
        RenderTarget::new(120, 100),
    );
    assert_eq!(runtime.layout().applied_scroll_offset(&outer), None);
    assert_eq!(runtime.layout().applied_scroll_offset(&inner), None);
    let non_scroll_layout = runtime.layout().clone();
    assert!(runtime.dispatch(wheel(10.0, 10.0, 20.0, -40.0)).is_empty());
    assert_eq!(runtime.layout(), &non_scroll_layout);
    assert_eq!(runtime.layout().applied_scroll_offset(&outer), None);
    assert_eq!(runtime.layout().applied_scroll_offset(&inner), None);

    runtime.sync(mixed_scroll_view(), &styles, RenderTarget::new(120, 100));
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );
}

#[test]
fn sync_retains_mixed_scroll_key_and_clamps_only_scrollable_axes() {
    let scrolling = two_scroll_both_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(
        two_scroll_view(),
        &scrolling,
        RenderTarget::new(200, 100),
    );
    let left = path_for(runtime.layout(), "left");
    let right = path_for(runtime.layout(), "right");
    assert!(runtime
        .dispatch(wheel(10.0, 10.0, 10_000.0, 10_000.0))
        .is_empty());
    assert!(runtime
        .dispatch(wheel(90.0, 10.0, 10_000.0, 10_000.0))
        .is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&left),
        Some(ScrollOffset { x: 120.0, y: 140.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&right),
        Some(ScrollOffset { x: 120.0, y: 140.0 })
    );

    let mixed = two_scroll_mixed_styles();
    runtime.sync(two_scroll_view(), &mixed, RenderTarget::new(200, 100));
    assert_eq!(
        runtime.layout().applied_scroll_offset(&left),
        Some(ScrollOffset { x: 0.0, y: 140.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&right),
        Some(ScrollOffset { x: 120.0, y: 0.0 })
    );

    let non_scroll = two_scroll_non_scroll_styles();
    runtime.sync(two_scroll_view(), &non_scroll, RenderTarget::new(200, 100));
    assert_eq!(runtime.layout().applied_scroll_offset(&left), None);
    assert_eq!(runtime.layout().applied_scroll_offset(&right), None);

    runtime.sync(two_scroll_view(), &scrolling, RenderTarget::new(200, 100));
    assert_eq!(
        runtime.layout().applied_scroll_offset(&left),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&right),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );
}

#[test]
fn wheel_nonfinite_events_with_clip_ancestor_are_atomic_and_preserve_focus() {
    let styles = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; flex-direction: row; }
        .clipped { width: 80px; height: 60px; overflow: clip; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .button { width: 60px; height: 30px; flex-shrink: 0; }
        .scroller { width: 80px; height: 60px; overflow: scroll; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .tall { width: 80px; height: 200px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<TestEvent> = view! {
        <Row class="root">
            <Column id="clipped" class="clipped">
                <Button id="action" class="button" label="Action" on-click={TestEvent::ButtonA} />
            </Column>
            <Column id="scroller" class="scroller"><Panel class="tall" /></Column>
        </Row>
    };
    let mut runtime =
        InteractionRuntime::<TestEvent>::new(view_node, &styles, RenderTarget::new(200, 100));
    let scroller = path_for(runtime.layout(), "scroller");
    assert!(runtime.dispatch(wheel(90.0, 10.0, 0.0, 30.0)).is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&scroller),
        Some(ScrollOffset { x: 0.0, y: 30.0 })
    );
    assert!(runtime.dispatch(tab(false)).is_empty());
    let focused = runtime.focused_node().expect("button receives focus");
    let before_layout = runtime.layout().clone();

    for event in [
        wheel(f32::NAN, 10.0, 5.0, 5.0),
        wheel(10.0, f32::INFINITY, 5.0, 5.0),
        wheel(f32::NEG_INFINITY, 10.0, -5.0, 7.0),
        wheel(10.0, 10.0, f32::INFINITY, 5.0),
        wheel(10.0, 10.0, 5.0, f32::NEG_INFINITY),
    ] {
        assert!(runtime.dispatch(event).is_empty());
        assert_eq!(runtime.layout(), &before_layout);
        assert_eq!(runtime.focused_node(), Some(focused));
        assert_eq!(
            runtime.layout().applied_scroll_offset(&scroller),
            Some(ScrollOffset { x: 0.0, y: 30.0 })
        );
    }
}
