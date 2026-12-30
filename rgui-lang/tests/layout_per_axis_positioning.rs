use std::collections::BTreeMap;

use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    ScrollOffset, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

#[test]
fn sticky_selects_x_and_y_scroll_ancestors_independently() {
    let sheet = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: column; }
        .outer { width: 80px; height: 60px; overflow-x: scroll; overflow-y: hidden; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { width: 50px; height: 40px; overflow-x: visible; overflow-y: auto; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .wide { width: 110px; height: 10px; flex-shrink: 0; }
        .filler { width: 10px; height: 30px; flex-shrink: 0; }
        .sticky { position: sticky; left: 0px; top: 0px; width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="outer" class="outer"><Column id="inner" class="inner"><Panel class="wide" /><Panel class="filler" /><Panel id="sticky" class="sticky" /></Column></Column></Column>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(120, 100));
    let outer = node_by_id(&base, "outer").source_path.clone();
    let inner = node_by_id(&base, "inner").source_path.clone();
    let outer_only = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(120, 100),
        &BTreeMap::from([(outer.clone(), ScrollOffset { x: 20.0, y: 0.0 })]),
    );
    let inner_only = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(120, 100),
        &BTreeMap::from([(inner.clone(), ScrollOffset { x: 0.0, y: 20.0 })]),
    );
    assert_eq!(
        node_by_id(&outer_only, "sticky").border_box.y,
        node_by_id(&base, "sticky").border_box.y
    );
    assert!(
        (node_by_id(&outer_only, "sticky").border_box.x - node_by_id(&base, "sticky").border_box.x)
            .abs()
            <= 1e-3
    );
    assert_eq!(
        node_by_id(&inner_only, "sticky").border_box.x,
        node_by_id(&base, "sticky").border_box.x
    );
    let sticky = node_by_id(&inner_only, "sticky").border_box;
    let inner_box = node_by_id(&inner_only, "inner").border_box;
    assert!(sticky.y >= inner_box.y - 1e-3);
    assert!(sticky.bottom() <= inner_box.bottom() + 1e-3);
}

#[test]
fn fixed_resets_both_axes_and_relative_absolute_descendants_consume_axis_clips() {
    let sheet = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: column; }
        .outer { position: relative; width: 60px; height: 40px; overflow-x: scroll; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .wide { width: 120px; height: 20px; flex-shrink: 0; }
        .relative { position: relative; left: 5px; top: 30px; width: 80px; height: 15px; flex-shrink: 0; background-color: #ff0000; }
        .absolute { position: absolute; left: 10px; top: 45px; width: 20px; height: 10px; background-color: #00ff00; }
        .fixed { position: fixed; left: 90px; top: 10px; width: 25px; height: 25px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="outer" class="outer"><Panel class="wide" /><Panel id="relative" class="relative" /><Panel id="absolute" class="absolute" /><Panel id="fixed" class="fixed" /></Column></Column>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(120, 100));
    let outer = node_by_id(&base, "outer").source_path.clone();
    let scrolled = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(120, 100),
        &BTreeMap::from([(outer, ScrollOffset { x: 20.0, y: 20.0 })]),
    );
    assert_eq!(
        node_by_id(&scrolled, "fixed").border_box,
        node_by_id(&base, "fixed").border_box
    );
    let relative_base = node_by_id(&base, "relative").border_box;
    let relative_scrolled = node_by_id(&scrolled, "relative").border_box;
    assert!((relative_scrolled.x - (relative_base.x - 20.0)).abs() <= 1e-3);
    assert!((relative_scrolled.y - relative_base.y).abs() <= 1e-3);
    let absolute_base = node_by_id(&base, "absolute").border_box;
    let absolute_scrolled = node_by_id(&scrolled, "absolute").border_box;
    assert!((absolute_scrolled.x - (absolute_base.x - 20.0)).abs() <= 1e-3);
    assert!((absolute_scrolled.y - absolute_base.y).abs() <= 1e-3);
    let relative_node = node_by_id(&scrolled, "relative");
    assert_eq!(relative_node.clip_rect.width, 60.0);
    assert!(relative_node.clip_rect.height > 15.0);
    assert!(scrolled
        .hit_test(Point::new(
            relative_node.clip_rect.x + 2.0,
            relative_node.border_box.y + 2.0,
        ))
        .is_some());
}
