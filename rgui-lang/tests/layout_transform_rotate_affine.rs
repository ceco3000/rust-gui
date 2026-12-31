use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn assert_close(actual: Point, expected: Point) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-4 && (actual.y - expected.y).abs() <= 1e-4,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn rotate_uses_local_origin_and_parent_after_own_order() {
    let sheet = style! { "
        .root { width: 200px; height: 160px; align-items: flex-start; }
        .rot { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 10px 5px; transform: rotate(90deg); }
        .outer { position: absolute; left: 0px; top: 0px; width: 100px; height: 80px; align-items: flex-start; transform-origin: 0px 0px; transform: rotate(90deg); }
        .child { width: 20px; height: 10px; flex-shrink: 0; transform: translate(5px, 0px); }
        .mirror { position: absolute; left: 0px; top: 0px; width: 10px; height: 10px; transform-origin: 0px 0px; transform: scale(-2, 1); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="rot" class="rot" />
            <Column id="outer" class="outer"><Panel id="child" class="child" /></Column>
            <Panel id="mirror" class="mirror" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 160));
    let rot = node_by_id(&tree, "rot");
    let outer = node_by_id(&tree, "outer");
    let child = node_by_id(&tree, "child");
    let mirror = node_by_id(&tree, "mirror");
    assert_eq!(rot.rotate, 90.0);
    assert_eq!(
        rot.local_to_final.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(25.0, 15.0))
    );
    assert_eq!(
        child.local_to_final.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(0.0, 5.0))
    );
    assert_eq!(
        child.local_to_final,
        outer
            .local_to_final
            .after(Affine2D::translation(0.0, 0.0))
            .after(Affine2D::translation(5.0, 0.0))
    );
    assert_eq!(
        child.border_polygon,
        ConvexPolygon::from_rect(child.local_border_box).transformed(child.local_to_final)
    );
    assert_eq!(child.border_box, child.border_polygon.bounds());
    assert_eq!(
        mirror.local_to_final.map_point(Point::new(10.0, 0.0)),
        Some(Point::new(-20.0, 0.0))
    );
    for node in tree.nodes() {
        assert_eq!(node.border_box, node.border_polygon.bounds());
        assert_eq!(node.content_box, node.content_polygon.bounds());
        assert!(node.local_border_box.x == 0.0 && node.local_border_box.y == 0.0);
    }
}

#[test]
fn translate_ignores_nonzero_transform_origin() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .moved { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 15px 5px; transform: translate(7px, -3px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="moved" class="moved" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let moved = node_by_id(&tree, "moved");
    assert_eq!(moved.transform_origin, Point::new(15.0, 5.0));
    assert_eq!(moved.translate, Point::new(7.0, -3.0));
    assert_eq!(moved.local_to_final, Affine2D::translation(17.0, 17.0));
    assert_eq!(
        moved.local_to_final.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(17.0, 17.0))
    );
}

#[test]
fn ancestor_rotation_and_non_uniform_scale_compose_with_child_affine() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; }
        .outer { position: absolute; left: 20px; top: 30px; width: 100px; height: 60px; transform-origin: 10px 5px; transform: rotate(90deg); }
        .middle { position: absolute; left: 15px; top: 10px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: scale(2, 0.5); }
        .leaf { position: absolute; left: 5px; top: 2px; width: 8px; height: 6px; transform-origin: 2px 1px; transform: rotate(90deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer">
                <Column id="middle" class="middle"><Panel id="leaf" class="leaf" /></Column>
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let outer = node_by_id(&tree, "outer");
    let middle = node_by_id(&tree, "middle");
    let leaf = node_by_id(&tree, "leaf");
    let expected_middle = outer
        .local_to_final
        .after(Affine2D::translation(15.0, 10.0))
        .after(Affine2D::scaling(2.0, 0.5));
    assert_eq!(middle.local_to_final, expected_middle);
    let expected_leaf = middle
        .local_to_final
        .after(Affine2D::translation(5.0, 2.0))
        .after(
            Affine2D::translation(2.0, 1.0)
                .after(Affine2D::rotation_degrees(90.0))
                .after(Affine2D::translation(-2.0, -1.0)),
        );
    assert_eq!(leaf.local_to_final, expected_leaf);
    let origin = leaf.local_to_final.map_point(Point::new(0.0, 0.0)).unwrap();
    let basis = leaf.local_to_final.map_point(Point::new(1.0, 0.0)).unwrap();
    assert_close(
        Point::new(basis.x - origin.x, basis.y - origin.y),
        Point::new(-0.5, 0.0),
    );
}
