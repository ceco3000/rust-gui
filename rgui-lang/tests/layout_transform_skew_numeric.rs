use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Length, Selector, SelectorPart, Style,
    StyleRule, StyleSheet, Transform, TransformOrigin, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn finite_affine(affine: Affine2D) -> bool {
    [affine.a, affine.b, affine.c, affine.d, affine.tx, affine.ty]
        .into_iter()
        .all(f32::is_finite)
}

fn finite_polygon(polygon: &ConvexPolygon) -> bool {
    polygon
        .vertices()
        .iter()
        .all(|point| point.x.is_finite() && point.y.is_finite())
}

#[test]
fn layout_skew_matrix_matches_exact_45_90_135_rules_and_repeats_deterministically() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .a { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: skew(45deg, 0deg); }
        .b { position: absolute; left: 70px; top: 20px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: skew(0deg, 135deg); }
        .c { position: absolute; left: 130px; top: 20px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: skew(225deg, 0deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="a" class="a" /><Panel id="b" class="b" /><Panel id="c" class="c" /></Row>
    };
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    assert_eq!(first, second);
    let a = node_by_id(&first, "a");
    let b = node_by_id(&first, "b");
    let c = node_by_id(&first, "c");
    assert_eq!(
        Affine2D::translation(10.0, 20.0).after(Affine2D::skew_degrees(45.0, 0.0)),
        a.local_to_final
    );
    assert_eq!(
        Affine2D::translation(70.0, 20.0).after(Affine2D::skew_degrees(0.0, 135.0)),
        b.local_to_final
    );
    assert_eq!(
        Affine2D::translation(130.0, 20.0).after(Affine2D::skew_degrees(225.0, 0.0)),
        c.local_to_final
    );
    assert_eq!(
        a.border_polygon,
        ConvexPolygon::from_rect(a.local_border_box).transformed(a.local_to_final)
    );
    assert_eq!(
        a.local_to_final.map_point(Point::new(2.0, 3.0)),
        Some(Point::new(15.0, 23.0))
    );
}

#[test]
fn none_and_zero_skew_share_unit_visual_geometry_but_differ_in_transform_identity() {
    let sheet = style! { "
        .root { width: 160px; height: 100px; }
        .none { position: absolute; left: 10px; top: 10px; width: 30px; height: 20px; }
        .zero { position: absolute; left: 70px; top: 10px; width: 30px; height: 20px; transform: skew(0deg, 0deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="none" class="none" /><Panel id="zero" class="zero" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(160, 100));
    let none = node_by_id(&tree, "none");
    let zero = node_by_id(&tree, "zero");
    assert_eq!(zero.local_border_box, none.local_border_box);
    assert_eq!(
        zero.border_polygon.vertices().len(),
        none.border_polygon.vertices().len()
    );
    assert_eq!(zero.border_box.width, none.border_box.width);
    assert_eq!(zero.border_box.height, none.border_box.height);
    assert_eq!(zero.visible, none.visible);
    assert!(zero.stacking_context && !none.stacking_context);
}

#[test]
fn programmatic_non_finite_negative_zero_and_singular_skew_stay_finite_and_deterministic() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(240.0)),
                height: Some(Length::Px(160.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "nan-x",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                left: Some(rgui_lang::Inset::Px(10.0)),
                top: Some(rgui_lang::Inset::Px(20.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(0.0),
                    y: Length::Px(0.0),
                }),
                transform: Some(Transform::Skew {
                    x_degrees: f32::NAN,
                    y_degrees: 45.0,
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "infinite-y",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                left: Some(rgui_lang::Inset::Px(70.0)),
                top: Some(rgui_lang::Inset::Px(20.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(0.0),
                    y: Length::Px(0.0),
                }),
                transform: Some(Transform::Skew {
                    x_degrees: 45.0,
                    y_degrees: f32::INFINITY,
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "negative-zero",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                left: Some(rgui_lang::Inset::Px(130.0)),
                top: Some(rgui_lang::Inset::Px(20.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(0.0),
                    y: Length::Px(0.0),
                }),
                transform: Some(Transform::Skew {
                    x_degrees: -0.0,
                    y_degrees: -0.0,
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "singular",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                left: Some(rgui_lang::Inset::Px(10.0)),
                top: Some(rgui_lang::Inset::Px(90.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::Skew {
                    x_degrees: 45.0,
                    y_degrees: 45.0,
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "near-singular",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                left: Some(rgui_lang::Inset::Px(70.0)),
                top: Some(rgui_lang::Inset::Px(90.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::Skew {
                    x_degrees: 30.0,
                    y_degrees: 60.0,
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "extreme",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                left: Some(rgui_lang::Inset::Px(130.0)),
                top: Some(rgui_lang::Inset::Px(90.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::Skew {
                    x_degrees: 90.0,
                    y_degrees: 0.0,
                }),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="nan-x" class="nan-x" /><Panel id="infinite-y" class="infinite-y" />
            <Panel id="negative-zero" class="negative-zero" /><Panel id="singular" class="singular" />
            <Panel id="near-singular" class="near-singular" /><Panel id="extreme" class="extreme" />
        </Row>
    };
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    assert_eq!(first, second);

    let nan_x = node_by_id(&first, "nan-x");
    assert_eq!(nan_x.skew_x_degrees.to_bits(), 0.0_f32.to_bits());
    assert_eq!(nan_x.skew_y_degrees, 45.0);
    assert_eq!(
        nan_x.local_to_final,
        Affine2D::translation(10.0, 20.0).after(Affine2D::skew_degrees(0.0, 45.0))
    );

    let infinite_y = node_by_id(&first, "infinite-y");
    assert_eq!(infinite_y.skew_x_degrees, 45.0);
    assert_eq!(infinite_y.skew_y_degrees.to_bits(), 0.0_f32.to_bits());
    assert_eq!(
        infinite_y.local_to_final,
        Affine2D::translation(70.0, 20.0).after(Affine2D::skew_degrees(45.0, 0.0))
    );

    let negative_zero = node_by_id(&first, "negative-zero");
    assert_eq!(negative_zero.skew_x_degrees.to_bits(), 0.0_f32.to_bits());
    assert_eq!(negative_zero.skew_y_degrees.to_bits(), 0.0_f32.to_bits());
    assert!(negative_zero.stacking_context);

    for id in ["singular", "near-singular", "extreme"] {
        let node = node_by_id(&first, id);
        assert!(finite_affine(node.local_to_final));
        assert!(finite_polygon(&node.border_polygon));
        assert!(finite_polygon(&node.content_polygon));
        assert!(finite_polygon(&node.clip_polygon));
        assert_eq!(node.local_to_final.inverse(), None);
        assert!(!node.visible);
    }
    assert!(node_by_id(&first, "singular")
        .border_polygon
        .vertices()
        .is_empty());
    assert!(node_by_id(&first, "extreme")
        .border_polygon
        .vertices()
        .is_empty());
    assert!(first.display_list().commands.is_empty());
}
