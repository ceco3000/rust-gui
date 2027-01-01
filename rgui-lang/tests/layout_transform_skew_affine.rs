use rgui_graphics_core::{Affine2D, ConvexPolygon, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .expect("missing node")
}

#[test]
fn skew_uses_default_center_or_explicit_local_origin_and_parent_after_own() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; }
        .center { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform: skew(45deg, 0deg); }
        .explicit { position: absolute; left: 100px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: skew(-20deg, 10deg); }
        .outer { position: absolute; left: 20px; top: 90px; width: 100px; height: 60px; transform-origin: 10px 5px; transform: skew(30deg, -10deg); }
        .middle { position: absolute; left: 15px; top: 10px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: rotate(90deg); }
        .leaf { position: absolute; left: 5px; top: 2px; width: 8px; height: 6px; transform-origin: 2px 1px; transform: scale(2, -0.5); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="center" class="center" />
            <Panel id="explicit" class="explicit" />
            <Column id="outer" class="outer"><Column id="middle" class="middle"><Panel id="leaf" class="leaf" /></Column></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let center = node_by_id(&tree, "center");
    let explicit = node_by_id(&tree, "explicit");
    let outer = node_by_id(&tree, "outer");
    let middle = node_by_id(&tree, "middle");
    let leaf = node_by_id(&tree, "leaf");
    let expected_center = Affine2D::translation(10.0, 20.0)
        .after(Affine2D::translation(20.0, 10.0))
        .after(Affine2D::skew_degrees(45.0, 0.0))
        .after(Affine2D::translation(-20.0, -10.0));
    assert_eq!(center.local_to_final, expected_center);
    assert_eq!(
        center.border_polygon,
        ConvexPolygon::from_rect(center.local_border_box).transformed(center.local_to_final)
    );
    assert_eq!(center.border_box, center.border_polygon.bounds());
    assert_eq!((center.skew_x_degrees, center.skew_y_degrees), (45.0, 0.0));
    let expected_explicit = Affine2D::translation(100.0, 20.0)
        .after(Affine2D::translation(4.0, 3.0))
        .after(Affine2D::skew_degrees(-20.0, 10.0))
        .after(Affine2D::translation(-4.0, -3.0));
    assert_eq!(explicit.local_to_final, expected_explicit);
    let expected_middle = outer
        .local_to_final
        .after(Affine2D::translation(15.0, 10.0))
        .after(Affine2D::rotation_degrees(90.0));
    assert_eq!(middle.local_to_final, expected_middle);
    let expected_leaf_own = Affine2D::translation(2.0, 1.0)
        .after(Affine2D::scaling(2.0, -0.5))
        .after(Affine2D::translation(-2.0, -1.0));
    assert_eq!(
        leaf.local_to_final,
        middle
            .local_to_final
            .after(Affine2D::translation(5.0, 2.0))
            .after(expected_leaf_own)
    );
    for node in tree.nodes() {
        assert_eq!(node.border_box, node.border_polygon.bounds());
        assert_eq!(node.content_box, node.content_polygon.bounds());
    }
}

#[test]
fn zero_skew_and_origin_only_control_transform_identity_not_visual_geometry() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; }
        .zero { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform: skew(0deg); }
        .both { position: absolute; left: 70px; top: 20px; width: 40px; height: 20px; transform: skew(0deg, 0deg); }
        .origin { position: absolute; left: 130px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="zero" class="zero" /><Panel id="both" class="both" /><Panel id="origin" class="origin" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let zero = node_by_id(&tree, "zero");
    let both = node_by_id(&tree, "both");
    let origin = node_by_id(&tree, "origin");
    assert_eq!(zero.local_to_final, Affine2D::translation(10.0, 20.0));
    assert_eq!(both.local_to_final, Affine2D::translation(70.0, 20.0));
    assert_eq!(origin.local_to_final, Affine2D::translation(130.0, 20.0));
    assert!(zero.stacking_context && both.stacking_context);
    assert!(!origin.stacking_context);
}
