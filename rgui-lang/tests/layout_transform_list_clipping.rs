use rgui_graphics_core::{ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn assert_close(actual: f32, expected: f32) {
    let scale = actual.abs().max(expected.abs()).max(1.0);
    assert!(
        (actual - expected).abs() <= 1e-5 * scale,
        "expected {expected}, got {actual}"
    );
}

fn assert_polygon_close(actual: &ConvexPolygon, expected: &ConvexPolygon) {
    assert_close(actual.area(), expected.area());
    assert_eq!(actual.vertices().len(), expected.vertices().len());
    for vertex in actual.vertices() {
        assert!(
            expected
                .vertices()
                .iter()
                .any(|candidate| (candidate.x - vertex.x).abs() <= 1e-4
                    && (candidate.y - vertex.y).abs() <= 1e-4),
            "vertex {vertex:?} missing from {expected:?}"
        );
    }
}

fn find_exact_clip_rejection(node: &LayoutNode) -> Point {
    let bounds = node.border_box;
    let inverse = node.local_to_final.inverse().unwrap();
    (0..64)
        .find_map(|row| {
            (0..64).find_map(|column| {
                let point = Point::new(
                    bounds.x + bounds.width * (column as f32 + 0.5) / 64.0,
                    bounds.y + bounds.height * (row as f32 + 0.5) / 64.0,
                );
                let local = inverse.map_point(point)?;
                (node.border_polygon.contains(point)
                    && !node.clip_polygon.contains(point)
                    && node.local_border_box.contains(local))
                .then_some(point)
            })
        })
        .expect("fixture must contain border-inside, clip-outside points")
}

#[test]
fn mixed_list_ancestor_clips_exactly_in_local_space_without_aabb_fallback() {
    let sheet = style! { "
        .root { width: 320px; height: 240px; }
        .clip { position: absolute; left: 42px; top: 34px; width: 100px; height: 70px; overflow: hidden; transform-origin: 50px 35px; transform: translate(5px, 3px) rotate(20deg) scale(1.2, 0.8) skew(8deg, -6deg); }
        .child { position: absolute; left: 58px; top: 8px; width: 64px; height: 48px; z-index: 10; background-color: #ff0000; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Column id="clip" class="clip"><Panel id="child" class="child" /></Column></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 240));
    let clip = node_by_id(&tree, "clip");
    let child = node_by_id(&tree, "child");
    let outer_polygon =
        ConvexPolygon::from_rect(clip.local_border_box).transformed(clip.local_to_final);
    let viewport = ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 320.0, 240.0));
    let expected = outer_polygon.intersection(&viewport);

    assert_polygon_close(&child.clip_polygon, &expected);
    assert_eq!(child.clip_rect, child.clip_polygon.bounds());
    assert_ne!(
        child.clip_polygon,
        ConvexPolygon::from_rect(child.clip_rect),
        "clip must keep exact transformed polygon instead of screen AABB"
    );
    assert!(child.visible);
    let clip_rejected = find_exact_clip_rejection(child);
    assert!(child.border_polygon.contains(clip_rejected));
    assert!(!child.clip_polygon.contains(clip_rejected));
    assert_ne!(tree.hit_test(clip_rejected), Some(child.id));

    let accepted = child
        .local_to_final
        .map_point(Point::new(28.0, 24.0))
        .unwrap();
    assert!(child.border_polygon.contains(accepted));
    assert!(child.clip_polygon.contains(accepted));
    assert_eq!(tree.hit_test(accepted), Some(child.id));
}

#[test]
fn overflow_clip_margin_expands_local_axes_before_full_list_and_ancestor_intersection() {
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer">
                <Column id="inner" class="inner"><Panel id="leaf" class="leaf" /></Column>
            </Column>
        </Row>
    };
    let tight = style! { "
        .root { width: 340px; height: 280px; }
        .outer { position: absolute; left: 30px; top: 24px; width: 190px; height: 150px; overflow: hidden; transform-origin: 95px 75px; transform: translate(-4px, 5px) rotate(-12deg) scale(1.1, 0.9); }
        .inner { position: absolute; left: 48px; top: 32px; width: 72px; height: 54px; overflow: clip; transform-origin: 8px 6px; transform: translate(6px, -2px) scale(-1.2, 0.8) rotate(25deg) skew(10deg, -5deg); }
        .leaf { position: absolute; left: -24px; top: -18px; width: 120px; height: 90px; z-index: 10; background-color: #00ff00; }
    " };
    let expanded = style! { "
        .root { width: 340px; height: 280px; }
        .outer { position: absolute; left: 30px; top: 24px; width: 190px; height: 150px; overflow: hidden; transform-origin: 95px 75px; transform: translate(-4px, 5px) rotate(-12deg) scale(1.1, 0.9); }
        .inner { position: absolute; left: 48px; top: 32px; width: 72px; height: 54px; overflow: clip; overflow-clip-margin: 12px; transform-origin: 8px 6px; transform: translate(6px, -2px) scale(-1.2, 0.8) rotate(25deg) skew(10deg, -5deg); }
        .leaf { position: absolute; left: -24px; top: -18px; width: 120px; height: 90px; z-index: 10; background-color: #00ff00; }
    " };
    let tight_tree = compute_layout(&view_node, &tight, RenderTarget::new(340, 280));
    let expanded_tree = compute_layout(&view_node, &expanded, RenderTarget::new(340, 280));
    let outer = node_by_id(&expanded_tree, "outer");
    let inner = node_by_id(&expanded_tree, "inner");
    let leaf = node_by_id(&expanded_tree, "leaf");
    let tight_leaf = node_by_id(&tight_tree, "leaf");
    let outer_polygon =
        ConvexPolygon::from_rect(outer.local_border_box).transformed(outer.local_to_final);
    let expanded_local = Rect::new(
        inner.local_border_box.x - 12.0,
        inner.local_border_box.y - 12.0,
        inner.local_border_box.width + 24.0,
        inner.local_border_box.height + 24.0,
    );
    let inner_expanded = ConvexPolygon::from_rect(expanded_local).transformed(inner.local_to_final);
    let viewport = ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 340.0, 280.0));
    let expected = outer_polygon
        .intersection(&inner_expanded)
        .intersection(&viewport);

    assert_polygon_close(&leaf.clip_polygon, &expected);
    assert_eq!(leaf.clip_rect, leaf.clip_polygon.bounds());
    assert!(leaf.clip_polygon.area() > tight_leaf.clip_polygon.area());
    assert_ne!(
        leaf.clip_polygon,
        ConvexPolygon::from_rect(leaf.clip_rect),
        "expanded clip must stay exact after mixed list and ancestor clipping"
    );
    assert!(leaf.visible);

    let base_inner =
        ConvexPolygon::from_rect(inner.local_border_box).transformed(inner.local_to_final);
    let margin_only_local = [
        Point::new(-6.0, inner.local_border_box.height / 2.0),
        Point::new(
            inner.local_border_box.width + 6.0,
            inner.local_border_box.height / 2.0,
        ),
        Point::new(inner.local_border_box.width / 2.0, -6.0),
        Point::new(
            inner.local_border_box.width / 2.0,
            inner.local_border_box.height + 6.0,
        ),
    ];
    let mut saw_margin_expansion = false;
    for local in margin_only_local {
        let point = inner.local_to_final.map_point(local).unwrap();
        assert!(inner_expanded.contains(point));
        assert!(!base_inner.contains(point));
        if outer_polygon.contains(point) && viewport.contains(point) {
            saw_margin_expansion = true;
            assert!(leaf.clip_polygon.contains(point));
            assert!(!tight_leaf.clip_polygon.contains(point));
        }
    }
    assert!(saw_margin_expansion);
}

#[test]
fn visible_uses_positive_local_size_invertible_affine_and_exact_positive_area() {
    let sheet = style! { "
        .root { width: 240px; height: 220px; }
        .clip_parent { position: absolute; left: 40px; top: 40px; width: 80px; height: 80px; overflow: hidden; transform-origin: 40px 40px; transform: rotate(45deg); }
        .positive { position: absolute; left: 30px; top: 25px; width: 20px; height: 18px; transform-origin: 0px 0px; transform: translate(4px, -2px) rotate(10deg); background-color: #00ff00; }
        .zero_width { position: absolute; left: 32px; top: 28px; width: 0px; height: 18px; transform-origin: 0px 0px; transform: scale(2, 1) rotate(5deg); background-color: #ff0000; }
        .singular { position: absolute; left: 32px; top: 28px; width: 20px; height: 18px; transform-origin: 0px 0px; transform: translate(0px, 0px) skew(45deg, 45deg); background-color: #0000ff; }
        .outside { position: absolute; left: 30px; top: -41px; width: 20px; height: 20px; transform-origin: 10px 10px; transform: rotate(45deg); background-color: #ffff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip_parent" class="clip_parent">
                <Panel id="positive" class="positive" />
                <Panel id="zero_width" class="zero_width" />
                <Panel id="singular" class="singular" />
                <Panel id="outside" class="outside" />
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 220));
    let positive = node_by_id(&tree, "positive");
    let zero_width = node_by_id(&tree, "zero_width");
    let singular = node_by_id(&tree, "singular");
    let outside = node_by_id(&tree, "outside");

    assert!(positive.local_border_box.width > 0.0 && positive.local_border_box.height > 0.0);
    assert!(positive.local_to_final.inverse().is_some());
    assert!(
        positive
            .border_polygon
            .intersection(&positive.clip_polygon)
            .area()
            > 0.0
    );
    assert!(positive.visible);

    assert_eq!(zero_width.local_border_box.width, 0.0);
    assert!(!zero_width.visible);
    assert!(singular.local_to_final.inverse().is_none());
    assert!(!singular.visible);

    assert!(outside.border_box.intersects(outside.clip_rect));
    assert_eq!(
        outside
            .border_polygon
            .intersection(&outside.clip_polygon)
            .area(),
        0.0
    );
    assert!(!outside.visible);
    let outside_center = outside
        .local_to_final
        .map_point(Point::new(10.0, 10.0))
        .unwrap();
    assert_ne!(tree.hit_test(outside_center), Some(outside.id));
}
