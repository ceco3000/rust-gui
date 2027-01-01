use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, RenderTarget};
use rgui_lang::Length;
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, TransformFunction, TransformList, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn list_affine(functions: &[TransformFunction]) -> Affine2D {
    functions
        .iter()
        .copied()
        .fold(Affine2D::IDENTITY, |accumulator, function| {
            let next = match function {
                TransformFunction::Translate {
                    x: Length::Px(x),
                    y: Length::Px(y),
                } => Affine2D::translation(x, y),
                TransformFunction::Translate { .. } => {
                    panic!("legacy affine helper only accepts pixel translate")
                }
                TransformFunction::Scale { x, y } => Affine2D::scaling(x, y),
                TransformFunction::Rotate { degrees } => Affine2D::rotation_degrees(degrees),
                TransformFunction::Skew {
                    x_degrees,
                    y_degrees,
                } => Affine2D::skew_degrees(x_degrees, y_degrees),
                TransformFunction::Matrix { a, b, c, d, tx, ty } => Affine2D { a, b, c, d, tx, ty },
            };
            accumulator.after(next)
        })
}

fn own_affine(functions: &[TransformFunction], origin: Point) -> Affine2D {
    Affine2D::translation(origin.x, origin.y)
        .after(list_affine(functions))
        .after(Affine2D::translation(-origin.x, -origin.y))
}

fn assert_equivalent_node(left: &LayoutNode, right: &LayoutNode, label: &str) {
    assert_eq!(left.transform_list, right.transform_list, "{label}");
    assert_eq!(left.local_to_final, right.local_to_final, "{label}");
    assert_eq!(left.border_polygon, right.border_polygon, "{label}");
    assert_eq!(left.content_polygon, right.content_polygon, "{label}");
    assert_eq!(left.clip_polygon, right.clip_polygon, "{label}");
    assert_eq!(left.border_box, right.border_box, "{label}");
    assert_eq!(left.content_box, right.content_box, "{label}");
    assert_eq!(left.clip_rect, right.clip_rect, "{label}");
    assert_eq!(
        left.local_to_final.inverse().is_some(),
        right.local_to_final.inverse().is_some(),
        "{label}"
    );
    assert_eq!(left.visible, right.visible, "{label}");
    assert_eq!(left.stacking_context, right.stacking_context, "{label}");
}

fn assert_axes_node(tree: &LayoutTree, id: &str, functions: &[TransformFunction], origin: Point) {
    let node = node_by_id(tree, id);
    assert_eq!(
        node.transform_list,
        Some(TransformList::new(functions).expect("valid axis function list")),
        "{id}"
    );
    assert_eq!(
        node.local_to_final,
        Affine2D::translation(10.0, 20.0).after(own_affine(functions, origin)),
        "{id}"
    );
    assert_eq!(
        node.border_polygon,
        ConvexPolygon::from_rect(node.local_border_box).transformed(node.local_to_final),
        "{id}"
    );
    assert_eq!(
        node.content_polygon,
        ConvexPolygon::from_rect(node.local_content_box).transformed(node.local_to_final),
        "{id}"
    );
    assert_eq!(node.border_box, node.border_polygon.bounds(), "{id}");
    assert_eq!(node.clip_rect, node.clip_polygon.bounds(), "{id}");
    assert!(node.local_to_final.inverse().is_some(), "{id}");
}

#[test]
fn axis_aliases_match_canonical_translate_and_scale_in_layout() {
    let alias_sheet = style! { "
        .root { width: 320px; height: 220px; }
        .tx { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: translateX(12px); }
        .ty { position: absolute; left: 70px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: translateY(-4.5px); }
        .sx { position: absolute; left: 10px; top: 80px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: scaleX(2); }
        .sy { position: absolute; left: 70px; top: 80px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: scaleY(-0.5); }
    " };
    let canonical_sheet = style! { "
        .root { width: 320px; height: 220px; }
        .tx1 { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: translate(12px); }
        .tx2 { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: translate(12px, 0px); }
        .ty2 { position: absolute; left: 70px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: translate(0px, -4.5px); }
        .sx2 { position: absolute; left: 10px; top: 80px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: scale(2, 1); }
        .sy2 { position: absolute; left: 70px; top: 80px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: scale(1, -0.5); }
    " };
    let alias_view: ViewNode<()> = view! { <Row class="root">
        <Panel id="tx" class="tx" /><Panel id="ty" class="ty" />
        <Panel id="sx" class="sx" /><Panel id="sy" class="sy" />
    </Row> };
    let canonical_view: ViewNode<()> = view! { <Row class="root">
        <Panel id="tx1" class="tx1" /><Panel id="tx2" class="tx2" />
        <Panel id="ty2" class="ty2" /><Panel id="sx2" class="sx2" /><Panel id="sy2" class="sy2" />
    </Row> };
    let alias = compute_layout(&alias_view, &alias_sheet, RenderTarget::new(320, 220));
    let canonical = compute_layout(
        &canonical_view,
        &canonical_sheet,
        RenderTarget::new(320, 220),
    );
    for (alias_id, canonical_id) in [
        ("tx", "tx1"),
        ("tx", "tx2"),
        ("ty", "ty2"),
        ("sx", "sx2"),
        ("sy", "sy2"),
    ] {
        assert_equivalent_node(
            node_by_id(&alias, alias_id),
            node_by_id(&canonical, canonical_id),
            &format!("{alias_id} vs {canonical_id}"),
        );
    }
    assert_eq!(
        compute_layout(&alias_view, &alias_sheet, RenderTarget::new(320, 220)),
        alias
    );
}

#[test]
fn axis_aliases_distinguish_y_and_single_argument_scale() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .slot { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; }
        .ty { transform: translateY(7px); }
        .tx_with_y_value { transform: translate(7px); }
        .sy { transform: scaleY(2); }
        .single_scale { transform: scale(2); }
        .double_scale { transform: scale(2, 2); }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="ty" class="slot ty" />
        <Panel id="tx_with_y_value" class="slot tx_with_y_value" />
        <Panel id="sy" class="slot sy" />
        <Panel id="single_scale" class="slot single_scale" />
        <Panel id="double_scale" class="slot double_scale" />
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let origin = Point::new(4.0, 3.0);
    let ty_functions = [TransformFunction::Translate {
        x: Length::Px(0.0),
        y: Length::Px(7.0),
    }];
    let tx_functions = [TransformFunction::Translate {
        x: Length::Px(7.0),
        y: Length::Px(0.0),
    }];
    let sy_functions = [TransformFunction::Scale { x: 1.0, y: 2.0 }];
    let scale_functions = [TransformFunction::Scale { x: 2.0, y: 2.0 }];
    assert_axes_node(&tree, "ty", &ty_functions, origin);
    assert_axes_node(&tree, "tx_with_y_value", &tx_functions, origin);
    assert_axes_node(&tree, "sy", &sy_functions, origin);
    assert_axes_node(&tree, "single_scale", &scale_functions, origin);
    assert_axes_node(&tree, "double_scale", &scale_functions, origin);
    assert_ne!(
        node_by_id(&tree, "ty").transform_list,
        node_by_id(&tree, "tx_with_y_value").transform_list
    );
    assert_ne!(
        node_by_id(&tree, "ty").local_to_final,
        node_by_id(&tree, "tx_with_y_value").local_to_final
    );
    assert_ne!(
        node_by_id(&tree, "sy").transform_list,
        node_by_id(&tree, "single_scale").transform_list
    );
    assert_eq!(
        node_by_id(&tree, "single_scale").transform_list,
        node_by_id(&tree, "double_scale").transform_list
    );
    assert_eq!(
        node_by_id(&tree, "single_scale").local_to_final,
        node_by_id(&tree, "double_scale").local_to_final
    );
}

#[test]
fn axis_lists_keep_order_capacity_and_origin_application() {
    let sheet = style! { "
        .root { width: 360px; height: 220px; }
        .slot { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; }
        .first_tx { transform: translateX(10px) rotate(25deg); }
        .first_ty { transform: translateY(7px) scale(2, 3); }
        .first_sx { transform: scaleX(2) translate(4px, 5px); }
        .first_sy { transform: scaleY(0.5) skewX(10deg); }
        .middle_tx { transform: rotate(20deg) translateX(3px) scale(2); }
        .middle_ty { transform: skewY(10deg) translateY(-2px) rotate(15deg); }
        .middle_sx { transform: translate(1px, 2px) scaleX(3) skew(5deg, -4deg); }
        .middle_sy { transform: matrix(1, 0, 0, 1, 4, 5) scaleY(0.5) translateY(2px); }
        .last_tx { transform: rotate(10deg) translate(5px, 0px) translateX(4px); }
        .last_ty { transform: scale(2, 3) rotate(5deg) translateY(7px); }
        .last_sx { transform: skewX(10deg) translate(1px, 2px) scaleX(0.5); }
        .last_sy { transform: translateX(1px) rotate(15deg) scaleY(1.5); }
        .eight_a { transform: translateX(3px) rotate(15deg) scaleY(0.5) skew(5deg, -4deg) skewX(10deg) skewY(-5deg) matrix(1, 0, 0, 1, 4, 5) scaleX(2); }
        .eight_b { transform: translateY(7px) translate(1px, 2px) scale(2, 3) rotate(15deg) skewY(-5deg) matrix(1, 0, 0, 1, 4, 5) translateX(4px) scaleX(2); }
        .order_a { transform: translateX(20px) scaleY(2) rotate(30deg); }
        .order_b { transform: rotate(30deg) scaleY(2) translateX(20px); }
        .order_c { transform: scaleX(2) translateY(10px) matrix(1, 0, 0, 1, 5, 0); }
        .order_d { transform: matrix(1, 0, 0, 1, 5, 0) translateY(10px) scaleX(2); }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="first_tx" class="slot first_tx" /><Panel id="first_ty" class="slot first_ty" />
        <Panel id="first_sx" class="slot first_sx" /><Panel id="first_sy" class="slot first_sy" />
        <Panel id="middle_tx" class="slot middle_tx" /><Panel id="middle_ty" class="slot middle_ty" />
        <Panel id="middle_sx" class="slot middle_sx" /><Panel id="middle_sy" class="slot middle_sy" />
        <Panel id="last_tx" class="slot last_tx" /><Panel id="last_ty" class="slot last_ty" />
        <Panel id="last_sx" class="slot last_sx" /><Panel id="last_sy" class="slot last_sy" />
        <Panel id="eight_a" class="slot eight_a" /><Panel id="eight_b" class="slot eight_b" />
        <Panel id="order_a" class="slot order_a" /><Panel id="order_b" class="slot order_b" />
        <Panel id="order_c" class="slot order_c" /><Panel id="order_d" class="slot order_d" />
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(360, 220));
    let origin = Point::new(4.0, 3.0);
    let first_tx = [
        TransformFunction::Translate {
            x: Length::Px(10.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Rotate { degrees: 25.0 },
    ];
    let first_ty = [
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(7.0),
        },
        TransformFunction::Scale { x: 2.0, y: 3.0 },
    ];
    let first_sx = [
        TransformFunction::Scale { x: 2.0, y: 1.0 },
        TransformFunction::Translate {
            x: Length::Px(4.0),
            y: Length::Px(5.0),
        },
    ];
    let first_sy = [
        TransformFunction::Scale { x: 1.0, y: 0.5 },
        TransformFunction::Skew {
            x_degrees: 10.0,
            y_degrees: 0.0,
        },
    ];
    let middle_tx = [
        TransformFunction::Rotate { degrees: 20.0 },
        TransformFunction::Translate {
            x: Length::Px(3.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Scale { x: 2.0, y: 2.0 },
    ];
    let middle_ty = [
        TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: 10.0,
        },
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(-2.0),
        },
        TransformFunction::Rotate { degrees: 15.0 },
    ];
    let middle_sx = [
        TransformFunction::Translate {
            x: Length::Px(1.0),
            y: Length::Px(2.0),
        },
        TransformFunction::Scale { x: 3.0, y: 1.0 },
        TransformFunction::Skew {
            x_degrees: 5.0,
            y_degrees: -4.0,
        },
    ];
    let middle_sy = [
        TransformFunction::Matrix {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 4.0,
            ty: 5.0,
        },
        TransformFunction::Scale { x: 1.0, y: 0.5 },
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(2.0),
        },
    ];
    let last_tx = [
        TransformFunction::Rotate { degrees: 10.0 },
        TransformFunction::Translate {
            x: Length::Px(5.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Translate {
            x: Length::Px(4.0),
            y: Length::Px(0.0),
        },
    ];
    let last_ty = [
        TransformFunction::Scale { x: 2.0, y: 3.0 },
        TransformFunction::Rotate { degrees: 5.0 },
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(7.0),
        },
    ];
    let last_sx = [
        TransformFunction::Skew {
            x_degrees: 10.0,
            y_degrees: 0.0,
        },
        TransformFunction::Translate {
            x: Length::Px(1.0),
            y: Length::Px(2.0),
        },
        TransformFunction::Scale { x: 0.5, y: 1.0 },
    ];
    let last_sy = [
        TransformFunction::Translate {
            x: Length::Px(1.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Rotate { degrees: 15.0 },
        TransformFunction::Scale { x: 1.0, y: 1.5 },
    ];
    let eight_a = [
        TransformFunction::Translate {
            x: Length::Px(3.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Rotate { degrees: 15.0 },
        TransformFunction::Scale { x: 1.0, y: 0.5 },
        TransformFunction::Skew {
            x_degrees: 5.0,
            y_degrees: -4.0,
        },
        TransformFunction::Skew {
            x_degrees: 10.0,
            y_degrees: 0.0,
        },
        TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: -5.0,
        },
        TransformFunction::Matrix {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 4.0,
            ty: 5.0,
        },
        TransformFunction::Scale { x: 2.0, y: 1.0 },
    ];
    let eight_b = [
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(7.0),
        },
        TransformFunction::Translate {
            x: Length::Px(1.0),
            y: Length::Px(2.0),
        },
        TransformFunction::Scale { x: 2.0, y: 3.0 },
        TransformFunction::Rotate { degrees: 15.0 },
        TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: -5.0,
        },
        TransformFunction::Matrix {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 4.0,
            ty: 5.0,
        },
        TransformFunction::Translate {
            x: Length::Px(4.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Scale { x: 2.0, y: 1.0 },
    ];
    for (id, functions) in [
        ("first_tx", &first_tx[..]),
        ("first_ty", &first_ty[..]),
        ("first_sx", &first_sx[..]),
        ("first_sy", &first_sy[..]),
        ("middle_tx", &middle_tx[..]),
        ("middle_ty", &middle_ty[..]),
        ("middle_sx", &middle_sx[..]),
        ("middle_sy", &middle_sy[..]),
        ("last_tx", &last_tx[..]),
        ("last_ty", &last_ty[..]),
        ("last_sx", &last_sx[..]),
        ("last_sy", &last_sy[..]),
        ("eight_a", &eight_a[..]),
        ("eight_b", &eight_b[..]),
    ] {
        assert_axes_node(&tree, id, functions, origin);
    }
    assert_eq!(
        node_by_id(&tree, "eight_a")
            .transform_list
            .expect("eight item a")
            .len(),
        8
    );
    assert_eq!(
        node_by_id(&tree, "eight_b")
            .transform_list
            .expect("eight item b")
            .len(),
        8
    );
    let order = [
        TransformFunction::Translate {
            x: Length::Px(20.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Scale { x: 1.0, y: 2.0 },
        TransformFunction::Rotate { degrees: 30.0 },
    ];
    let reverse = [
        TransformFunction::Rotate { degrees: 30.0 },
        TransformFunction::Scale { x: 1.0, y: 2.0 },
        TransformFunction::Translate {
            x: Length::Px(20.0),
            y: Length::Px(0.0),
        },
    ];
    let matrix_order = [
        TransformFunction::Scale { x: 2.0, y: 1.0 },
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(10.0),
        },
        TransformFunction::Matrix {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 5.0,
            ty: 0.0,
        },
    ];
    let matrix_reverse = [
        TransformFunction::Matrix {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 5.0,
            ty: 0.0,
        },
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(10.0),
        },
        TransformFunction::Scale { x: 2.0, y: 1.0 },
    ];
    assert_axes_node(&tree, "order_a", &order, origin);
    assert_axes_node(&tree, "order_b", &reverse, origin);
    assert_axes_node(&tree, "order_c", &matrix_order, origin);
    assert_axes_node(&tree, "order_d", &matrix_reverse, origin);
    assert_ne!(
        node_by_id(&tree, "order_a").local_to_final,
        node_by_id(&tree, "order_b").local_to_final
    );
    assert_ne!(
        node_by_id(&tree, "order_c").local_to_final,
        node_by_id(&tree, "order_d").local_to_final
    );
}

#[test]
fn direct_translate_origins_and_parent_after_own_composition_are_exact() {
    let sheet = style! { "
        .root { width: 360px; height: 220px; }
        .slot { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; }
        .tx_direct { transform: translateX(12px); }
        .tx_list { transform: translateX(12px) rotate(0deg); }
        .sx_direct { transform: scaleX(2); }
        .sx_list { transform: scaleX(2) translate(0px, 0px); }
        .sx_default { transform: scaleX(2); transform-origin: 0px 0px; }
        .parent { position: absolute; left: 20px; top: 30px; width: 120px; height: 70px; transform-origin: 10px 5px; transform: rotate(30deg) translateX(12px); }
        .child { position: absolute; left: 5px; top: 6px; width: 20px; height: 10px; transform-origin: 4px 3px; transform: translateY(-4px) scaleX(2); }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="tx_direct" class="slot tx_direct" />
        <Panel id="tx_list" class="slot tx_list" />
        <Panel id="sx_direct" class="slot sx_direct" />
        <Panel id="sx_list" class="slot sx_list" />
        <Panel id="sx_default" class="slot sx_default" />
        <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(360, 220));
    let slot_origin = Point::new(4.0, 3.0);
    let translate_functions = [TransformFunction::Translate {
        x: Length::Px(12.0),
        y: Length::Px(0.0),
    }];
    let translate_list_functions = [
        TransformFunction::Translate {
            x: Length::Px(12.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Rotate { degrees: 0.0 },
    ];
    let scale_functions = [TransformFunction::Scale { x: 2.0, y: 1.0 }];
    let scale_list_functions = [
        TransformFunction::Scale { x: 2.0, y: 1.0 },
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(0.0),
        },
    ];
    let expected_translate =
        Affine2D::translation(10.0, 20.0).after(Affine2D::translation(12.0, 0.0));
    assert_axes_node(&tree, "tx_direct", &translate_functions, slot_origin);
    assert_axes_node(&tree, "tx_list", &translate_list_functions, slot_origin);
    assert_eq!(
        node_by_id(&tree, "tx_direct").local_to_final,
        expected_translate
    );
    assert_eq!(
        node_by_id(&tree, "tx_list").local_to_final,
        expected_translate
    );
    assert_axes_node(&tree, "sx_direct", &scale_functions, slot_origin);
    assert_axes_node(&tree, "sx_list", &scale_list_functions, slot_origin);
    assert_eq!(
        node_by_id(&tree, "sx_direct").local_to_final,
        node_by_id(&tree, "sx_list").local_to_final
    );
    assert_axes_node(&tree, "sx_default", &scale_functions, Point::new(0.0, 0.0));

    let parent = node_by_id(&tree, "parent");
    let child = node_by_id(&tree, "child");
    let parent_functions = [
        TransformFunction::Rotate { degrees: 30.0 },
        TransformFunction::Translate {
            x: Length::Px(12.0),
            y: Length::Px(0.0),
        },
    ];
    let child_functions = [
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(-4.0),
        },
        TransformFunction::Scale { x: 2.0, y: 1.0 },
    ];
    let expected_parent = Affine2D::translation(20.0, 30.0)
        .after(own_affine(&parent_functions, Point::new(10.0, 5.0)));
    assert_eq!(parent.local_to_final, expected_parent);
    assert_eq!(
        child.local_to_final,
        expected_parent
            .after(Affine2D::translation(5.0, 6.0))
            .after(own_affine(&child_functions, Point::new(4.0, 3.0)))
    );
    assert_eq!(
        child.border_polygon,
        ConvexPolygon::from_rect(child.local_border_box).transformed(child.local_to_final)
    );
    assert_eq!(
        child.content_polygon,
        ConvexPolygon::from_rect(child.local_content_box).transformed(child.local_to_final)
    );
    let inverse = child
        .local_to_final
        .inverse()
        .expect("invertible child transform");
    let local = Point::new(7.0, 4.0);
    let mapped = child
        .local_to_final
        .map_point(local)
        .expect("finite forward map");
    let recovered = inverse.map_point(mapped).expect("finite inverse map");
    assert!((recovered.x - local.x).abs() <= 1e-4);
    assert!((recovered.y - local.y).abs() <= 1e-4);
}
