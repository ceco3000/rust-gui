use rgui_graphics_core::{DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, Overflow, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3
            && (actual.y - expected.y).abs() <= 1e-3
            && (actual.width - expected.width).abs() <= 1e-3
            && (actual.height - expected.height).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_geometry_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for rect in [node.border_box, node.content_box, node.clip_rect] {
            assert!(rect.x.is_finite() && rect.y.is_finite());
            assert!(rect.width.is_finite() && rect.height.is_finite());
            assert!(rect.width >= 0.0 && rect.height >= 0.0);
        }
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
    }
}

fn assert_fill_clip(tree: &LayoutTree, node: &LayoutNode) {
    let fill = tree
        .display_list()
        .commands
        .into_iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill)
                if fill.rect == node.local_border_box && fill.affine == node.local_to_final =>
            {
                Some(fill)
            }
            _ => None,
        })
        .expect("visible node must emit a local-space fill");
    let clip = fill.clip.expect("visible node must emit exact clip");
    assert_eq!(clip.rect, node.clip_rect);
    assert_eq!(clip.polygon, node.clip_polygon);
}

#[test]
fn overflow_clip_margin_expands_locally_then_scales_with_node_and_ancestor() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .outer { width: 300px; height: 180px; flex-shrink: 0; align-items: flex-start; transform: scale(0.5); }
        .clip { position: relative; left: 100px; top: 90px; width: 50px; height: 30px; overflow: clip; overflow-clip-margin: 10px; flex-shrink: 0; transform: scale(4); }
        .child { position: absolute; left: 52px; top: 5px; width: 8px; height: 10px; background-color: #ff0000; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer">
                <Column id="clip" class="clip"><Panel id="child" class="child" /></Column>
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let outer = node_by_id(&tree, "outer");
    let clip = node_by_id(&tree, "clip");
    let child = node_by_id(&tree, "child");
    assert_rect(outer.border_box, Rect::new(75.0, 45.0, 150.0, 90.0));
    assert_rect(clip.border_box, Rect::new(87.5, 67.5, 100.0, 60.0));
    assert_rect(child.clip_rect, Rect::new(67.5, 47.5, 140.0, 100.0));
    assert!(child.visible);
    assert!(child.clip_rect.right() >= child.border_box.right() - 1e-3);
    let visible = child.border_box.intersection(child.clip_rect).unwrap();
    let hit = Point::new(
        visible.x + visible.width * 0.5,
        visible.y + visible.height * 0.5,
    );
    assert_eq!(tree.hit_test(hit), Some(child.id));
    assert_fill_clip(&tree, child);
    assert_geometry_safe(&tree);
}

#[test]
fn scaled_ancestors_clip_with_final_borders_and_preserve_descendant_geometry() {
    let sheet = style! { "
        .root { width: 400px; height: 300px; align-items: flex-start; }
        .outer { width: 200px; height: 120px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow-x: hidden; overflow-y: visible; transform-origin: 0px 0px; transform: scale(1.5); }
        .inner { width: 80px; height: 60px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow-x: visible; overflow-y: clip; overflow-clip-margin: 10px; transform-origin: 0px 0px; transform: scale(0.5); }
        .leaf { width: 420px; height: 140px; flex-shrink: 0; background-color: #ff0000; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer">
                <Column id="inner" class="inner"><Panel id="leaf" class="leaf" /></Column>
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(400, 300));
    let outer = node_by_id(&tree, "outer");
    let inner = node_by_id(&tree, "inner");
    let leaf = node_by_id(&tree, "leaf");
    assert_rect(outer.border_box, Rect::new(0.0, 0.0, 300.0, 180.0));
    assert_rect(inner.border_box, Rect::new(0.0, 0.0, 60.0, 45.0));
    assert_rect(leaf.border_box, Rect::new(0.0, 0.0, 315.0, 105.0));
    assert_rect(leaf.content_box, Rect::new(0.0, 0.0, 315.0, 105.0));
    assert_rect(leaf.clip_rect, Rect::new(0.0, 0.0, 300.0, 52.5));
    assert!(leaf.visible);
    assert_eq!(tree.hit_test(Point::new(10.0, 10.0)), Some(leaf.id));
    assert_ne!(tree.hit_test(Point::new(310.0, 10.0)), Some(leaf.id));
    assert_ne!(tree.hit_test(Point::new(10.0, 60.0)), Some(leaf.id));
    assert_fill_clip(&tree, leaf);
    assert_geometry_safe(&tree);
}

#[test]
fn per_axis_clip_margin_expands_only_clip_axes_locally() {
    let sheet = style! { "
        .root { width: 400px; height: 300px; align-items: flex-start; }
        .clip { width: 50px; height: 30px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow-x: clip; overflow-y: visible; overflow-clip-margin: 10px; transform-origin: 0px 0px; transform: scale(2); }
        .child { width: 90px; height: 120px; flex-shrink: 0; background-color: #ff0000; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip" class="clip"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(400, 300));
    let clip = node_by_id(&tree, "clip");
    let child = node_by_id(&tree, "child");
    assert_eq!(clip.overflow_x, Overflow::Clip);
    assert_eq!(clip.overflow_y, Overflow::Visible);
    assert_rect(clip.border_box, Rect::new(0.0, 0.0, 100.0, 60.0));
    assert_rect(child.border_box, Rect::new(0.0, 0.0, 180.0, 240.0));
    assert_rect(child.clip_rect, Rect::new(0.0, 0.0, 120.0, 300.0));
    assert!(child.visible);
    assert_eq!(tree.hit_test(Point::new(10.0, 200.0)), Some(child.id));
    assert_ne!(tree.hit_test(Point::new(150.0, 200.0)), Some(child.id));
    assert_fill_clip(&tree, child);
    assert_geometry_safe(&tree);
}

#[test]
fn negative_and_zero_scaled_axes_normalize_or_collapse_clip_coverage() {
    let negative_sheet = style! { "
        .root { width: 400px; height: 300px; align-items: flex-start; }
        .reflect { position: relative; left: 200px; top: 120px; width: 80px; height: 60px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow: clip; overflow-clip-margin: 10px; transform-origin: 0px 0px; transform: scale(-2, -1.5); }
        .child { width: 160px; height: 100px; flex-shrink: 0; background-color: #ff0000; }
    " };
    let negative_view: ViewNode<()> = view! {
        <Row class="root">
            <Column id="reflect" class="reflect"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let negative = compute_layout(&negative_view, &negative_sheet, RenderTarget::new(400, 300));
    let reflect = node_by_id(&negative, "reflect");
    let child = node_by_id(&negative, "child");
    assert_rect(reflect.border_box, Rect::new(40.0, 30.0, 160.0, 90.0));
    assert_rect(child.border_box, Rect::new(-120.0, -30.0, 320.0, 150.0));
    assert_rect(child.clip_rect, Rect::new(20.0, 15.0, 200.0, 120.0));
    assert!(child.visible);
    assert_eq!(negative.hit_test(Point::new(100.0, 100.0)), Some(child.id));
    assert_ne!(negative.hit_test(Point::new(10.0, 100.0)), Some(child.id));
    assert_ne!(negative.hit_test(Point::new(100.0, 10.0)), Some(child.id));
    assert_fill_clip(&negative, child);
    assert_geometry_safe(&negative);

    let zero_sheet = style! { "
        .root { width: 300px; height: 200px; flex-direction: column; align-items: flex-start; }
        .zero_x { width: 60px; height: 40px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow: clip; overflow-clip-margin: 10px; transform-origin: 0px 0px; transform: scale(0, 2); }
        .zero_y { width: 60px; height: 40px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow: clip; overflow-clip-margin: 10px; transform-origin: 0px 0px; transform: scale(2, 0); }
        .child { width: 30px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let zero_view: ViewNode<()> = view! {
        <Column class="root">
            <Column id="zero_x" class="zero_x"><Panel id="child_x" class="child" /></Column>
            <Column id="zero_y" class="zero_y"><Panel id="child_y" class="child" /></Column>
        </Column>
    };
    let zero = compute_layout(&zero_view, &zero_sheet, RenderTarget::new(300, 200));
    let child_x = node_by_id(&zero, "child_x");
    let child_y = node_by_id(&zero, "child_y");
    assert_eq!(child_x.clip_rect.width, 0.0);
    assert!(!child_x.visible);
    assert_ne!(zero.hit_test(Point::new(1.0, 1.0)), Some(child_x.id));
    assert_eq!(child_y.clip_rect.height, 0.0);
    assert!(!child_y.visible);
    assert_ne!(zero.hit_test(Point::new(1.0, 41.0)), Some(child_y.id));
    assert!(zero
        .display_list()
        .commands
        .iter()
        .all(|command| match command {
            DrawCommand::FillRect(fill) =>
                (fill.rect != child_x.local_border_box || fill.affine != child_x.local_to_final)
                    && (fill.rect != child_y.local_border_box
                        || fill.affine != child_y.local_to_final),
            DrawCommand::StrokeRect(stroke) =>
                (stroke.rect != child_x.local_border_box || stroke.affine != child_x.local_to_final)
                    && (stroke.rect != child_y.local_border_box
                        || stroke.affine != child_y.local_to_final),
        }));
    assert_geometry_safe(&zero);
}

#[test]
fn fixed_clip_resets_without_transform_ancestor_and_inherits_with_transform_ancestor() {
    let isolated_sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip_plain { position: relative; left: 20px; top: 20px; width: 80px; height: 60px; flex-shrink: 0; overflow: clip; overflow-clip-margin: 5px; transform-origin: 10px 10px; }
        .fixed_escape { position: fixed; left: 250px; top: 140px; width: 50px; height: 30px; background-color: #ff0000; transform: translate(-5px, -4px); }
    " };
    let isolated_view: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip_plain" class="clip_plain"><Panel id="fixed_escape" class="fixed_escape" /></Column>
        </Row>
    };
    let isolated = compute_layout(&isolated_view, &isolated_sheet, RenderTarget::new(320, 200));
    let fixed_escape = node_by_id(&isolated, "fixed_escape");
    assert!(isolated.is_fixed_viewport_isolated(fixed_escape.id));
    assert_rect(fixed_escape.border_box, Rect::new(245.0, 136.0, 50.0, 30.0));
    assert_rect(fixed_escape.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(fixed_escape.visible);
    assert_eq!(
        isolated.hit_test(Point::new(260.0, 150.0)),
        Some(fixed_escape.id)
    );
    assert_fill_clip(&isolated, fixed_escape);
    assert_geometry_safe(&isolated);

    let inherited_sheet = style! { "
        .root { width: 400px; height: 300px; align-items: flex-start; }
        .clip_scaled { position: relative; left: 20px; top: 30px; width: 160px; height: 100px; padding: 10px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow: clip; overflow-clip-margin: 10px; transform-origin: 0px 0px; transform: scale(2); }
        .fixed_inherit { position: fixed; left: 130px; top: 80px; width: 60px; height: 50px; flex-shrink: 0; background-color: #ff0000; }
    " };
    let inherited_view: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip_scaled" class="clip_scaled"><Panel id="fixed_inherit" class="fixed_inherit" /></Column>
        </Row>
    };
    let inherited = compute_layout(
        &inherited_view,
        &inherited_sheet,
        RenderTarget::new(400, 300),
    );
    let clip_scaled = node_by_id(&inherited, "clip_scaled");
    let fixed_inherit = node_by_id(&inherited, "fixed_inherit");
    assert!(!inherited.is_fixed_viewport_isolated(fixed_inherit.id));
    assert_rect(clip_scaled.border_box, Rect::new(20.0, 30.0, 320.0, 200.0));
    assert_rect(
        fixed_inherit.border_box,
        Rect::new(300.0, 210.0, 120.0, 100.0),
    );
    assert_rect(fixed_inherit.clip_rect, Rect::new(0.0, 10.0, 360.0, 240.0));
    assert!(fixed_inherit.visible);
    assert_eq!(
        inherited.hit_test(Point::new(320.0, 220.0)),
        Some(fixed_inherit.id)
    );
    assert_ne!(
        inherited.hit_test(Point::new(380.0, 220.0)),
        Some(fixed_inherit.id)
    );
    assert_fill_clip(&inherited, fixed_inherit);
    assert_geometry_safe(&inherited);
}

#[test]
fn clip_margin_expansion_tracks_node_and_ancestor_scale_product() {
    let node_scaled_sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 60px; height: 40px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow: clip; overflow-clip-margin: 10px; transform-origin: 0px 0px; transform: scale(2); }
        .child { width: 100px; height: 80px; flex-shrink: 0; background-color: #ff0000; }
    " };
    let node_scaled_view: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip" class="clip"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let node_scaled = compute_layout(
        &node_scaled_view,
        &node_scaled_sheet,
        RenderTarget::new(320, 200),
    );
    let node_child = node_by_id(&node_scaled, "child");
    assert_rect(node_child.border_box, Rect::new(0.0, 0.0, 200.0, 160.0));
    assert_rect(node_child.clip_rect, Rect::new(0.0, 0.0, 140.0, 100.0));
    assert_eq!(
        node_scaled.hit_test(Point::new(130.0, 90.0)),
        Some(node_child.id)
    );
    assert_ne!(
        node_scaled.hit_test(Point::new(150.0, 110.0)),
        Some(node_child.id)
    );
    assert_fill_clip(&node_scaled, node_child);

    let ancestor_scaled_sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .ancestor { width: 120px; height: 80px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow: clip; overflow-clip-margin: 10px; transform-origin: 0px 0px; transform: scale(0.5); }
        .child { width: 160px; height: 120px; flex-shrink: 0; background-color: #ff0000; }
    " };
    let ancestor_scaled_view: ViewNode<()> = view! {
        <Row class="root">
            <Column id="ancestor" class="ancestor"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let ancestor_scaled = compute_layout(
        &ancestor_scaled_view,
        &ancestor_scaled_sheet,
        RenderTarget::new(320, 200),
    );
    let ancestor_child = node_by_id(&ancestor_scaled, "child");
    assert_rect(ancestor_child.border_box, Rect::new(0.0, 0.0, 80.0, 60.0));
    assert_rect(ancestor_child.clip_rect, Rect::new(0.0, 0.0, 65.0, 45.0));
    assert_eq!(
        ancestor_scaled.hit_test(Point::new(62.0, 42.0)),
        Some(ancestor_child.id)
    );
    assert_ne!(
        ancestor_scaled.hit_test(Point::new(70.0, 50.0)),
        Some(ancestor_child.id)
    );
    assert_fill_clip(&ancestor_scaled, ancestor_child);
    assert_geometry_safe(&node_scaled);
    assert_geometry_safe(&ancestor_scaled);
}
