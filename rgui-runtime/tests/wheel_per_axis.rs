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
