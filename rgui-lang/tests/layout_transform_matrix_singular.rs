use rgui_graphics_core::{Color, Point, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Length, Position, Selector, SelectorPart,
    Style, StyleRule, StyleSheet, Transform, TransformOrigin, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn assert_rect_safe(rect: rgui_graphics_core::Rect) {
    for value in [
        rect.x,
        rect.y,
        rect.width,
        rect.height,
        rect.right(),
        rect.bottom(),
    ] {
        assert!(value.is_finite(), "non-finite rect coordinate {value:?}");
        if value == 0.0 {
            assert_eq!(value.to_bits(), 0.0_f32.to_bits());
        }
    }
    assert!(rect.width >= 0.0 && rect.height >= 0.0);
}

fn assert_node_safe(node: &LayoutNode) {
    assert_rect_safe(node.local_border_box);
    assert_rect_safe(node.local_content_box);
    assert_rect_safe(node.border_box);
    assert_rect_safe(node.content_box);
    assert_rect_safe(node.clip_rect);
    for value in [
        node.local_to_final.a,
        node.local_to_final.b,
        node.local_to_final.c,
        node.local_to_final.d,
        node.local_to_final.tx,
        node.local_to_final.ty,
    ] {
        assert!(value.is_finite(), "non-finite affine component {value:?}");
        if value == 0.0 {
            assert_eq!(value.to_bits(), 0.0_f32.to_bits());
        }
    }
    for polygon in [
        &node.border_polygon,
        &node.content_polygon,
        &node.clip_polygon,
    ] {
        for vertex in polygon.vertices() {
            assert!(vertex.x.is_finite() && vertex.y.is_finite());
            if vertex.x == 0.0 {
                assert_eq!(vertex.x.to_bits(), 0.0_f32.to_bits());
            }
            if vertex.y == 0.0 {
                assert_eq!(vertex.y.to_bits(), 0.0_f32.to_bits());
            }
        }
    }
}

fn display_contains_color(tree: &LayoutTree, color: Color) -> bool {
    tree.display_list()
        .commands
        .iter()
        .any(|command| match command {
            rgui_graphics_core::DrawCommand::FillRect(fill) => fill.color == color,
            rgui_graphics_core::DrawCommand::StrokeRect(stroke) => stroke.color == color,
        })
}

fn assert_singular_node(tree: &LayoutTree, id: &str, probe: Point) {
    let node = node_by_id(tree, id);
    assert!(
        node.local_to_final.inverse().is_none(),
        "{id} must be non-invertible"
    );
    assert!(!node.visible, "{id} must be invisible");
    assert_node_safe(node);
    assert_ne!(
        tree.hit_test(probe),
        Some(node.id),
        "{id} must not capture hits"
    );
}

#[test]
fn zero_determinant_near_singular_list_and_ancestor_combinations_degrade_together() {
    let sheet = style! { "
        .root { width: 380px; height: 280px; }
        .backdrop { position: absolute; left: 0px; top: 0px; width: 380px; height: 280px; z-index: 1; background-color: #00aa00; }
        .det_zero { position: absolute; left: 30px; top: 30px; width: 80px; height: 60px; z-index: 10; background-color: #ff0000; transform-origin: 0px 0px; transform: matrix(1, 2, 2, 4, 0, 0); }
        .zero_row { position: absolute; left: 40px; top: 40px; width: 80px; height: 60px; z-index: 10; background-color: #00ffff; transform-origin: 0px 0px; transform: matrix(0, 0, 0, 1, 0, 0); }
        .all_zero { position: absolute; left: 50px; top: 50px; width: 80px; height: 60px; z-index: 10; background-color: #0000ff; transform-origin: 0px 0px; transform: matrix(0, 0, 0, 0, 0, 0); }
        .near_singular { position: absolute; left: 60px; top: 60px; width: 80px; height: 60px; z-index: 10; background-color: #ffff00; transform-origin: 0px 0px; transform: matrix(1, 0, 1, 0.0000001, 0, 0); }
        .list_singular { position: absolute; left: 70px; top: 70px; width: 80px; height: 60px; z-index: 10; background-color: #ff00ff; transform-origin: 0px 0px; transform: matrix(2, 0, 0, 2, 0, 0) rotate(12deg) matrix(0, 0, 0, 0, 0, 0); }
        .composed { position: absolute; left: 80px; top: 80px; width: 80px; height: 60px; z-index: 10; background-color: #888800; transform-origin: 0px 0px; transform: matrix(0.0003, 0, 0, 1, 0, 0) matrix(0.0003, 0, 0, 1, 0, 0); }
        .matrix_old { position: absolute; left: 90px; top: 90px; width: 80px; height: 60px; z-index: 10; background-color: #008888; transform-origin: 0px 0px; transform: matrix(1, 0, 1, 1, 0, 0) scale(0, 1); }
        .outer_singular { position: absolute; left: 160px; top: 160px; width: 120px; height: 90px; transform-origin: 0px 0px; transform: matrix(1, 2, 2, 4, 0, 0); }
        .child_nonsingular { position: absolute; left: 10px; top: 5px; width: 60px; height: 40px; background-color: #123456; transform-origin: 0px 0px; transform: matrix(2, 0, 0, 2, 0, 0); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="backdrop" class="backdrop" />
            <Panel id="det_zero" class="det_zero" />
            <Panel id="zero_row" class="zero_row" />
            <Panel id="all_zero" class="all_zero" />
            <Panel id="near_singular" class="near_singular" />
            <Panel id="list_singular" class="list_singular" />
            <Panel id="composed" class="composed" />
            <Panel id="matrix_old" class="matrix_old" />
            <Column id="outer_singular" class="outer_singular"><Panel id="child_nonsingular" class="child_nonsingular" /></Column>
        </Row>
    };
    let target = RenderTarget::new(380, 280);
    let tree = compute_layout(&view_node, &sheet, target);
    let repeated = compute_layout(&view_node, &sheet, target);
    assert_eq!(tree, repeated);
    let backdrop = node_by_id(&tree, "backdrop");
    let probe = Point::new(100.0, 100.0);
    assert_eq!(tree.hit_test(probe), Some(backdrop.id));
    assert_eq!(tree.hit_test(probe), repeated.hit_test(probe));

    for id in [
        "det_zero",
        "zero_row",
        "all_zero",
        "near_singular",
        "list_singular",
        "composed",
        "matrix_old",
        "outer_singular",
        "child_nonsingular",
    ] {
        assert_singular_node(&tree, id, probe);
    }
    let list_singular = node_by_id(&tree, "list_singular");
    let matrix_old = node_by_id(&tree, "matrix_old");
    let child = node_by_id(&tree, "child_nonsingular");
    assert_eq!(matrix_old.transform_list.unwrap().as_slice().len(), 2);
    assert_eq!(child.transform_list.unwrap().as_slice().len(), 1);
    let positive_affine = rgui_graphics_core::Affine2D {
        a: 0.0003,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };
    assert!(positive_affine.inverse().is_some());
    assert!(list_singular.local_to_final.inverse().is_none());

    let singular_colors = [
        Color::rgb(255, 0, 0),
        Color::rgb(0, 255, 255),
        Color::rgb(0, 0, 255),
        Color::rgb(255, 255, 0),
        Color::rgb(255, 0, 255),
        Color::rgb(0x88, 0x88, 0),
        Color::rgb(0, 0x88, 0x88),
        Color::rgb(0x12, 0x34, 0x56),
    ];
    for color in singular_colors {
        assert!(
            !display_contains_color(&tree, color),
            "singular color {color:?} must not emit commands"
        );
    }
    assert!(display_contains_color(&tree, Color::rgb(0, 170, 0)));
}

#[test]
fn finite_matrix_component_mapping_overflow_degrades_without_non_finite_geometry() {
    let base = style! { "
        .root { width: 320px; height: 220px; }
        .backdrop { position: absolute; left: 0px; top: 0px; width: 320px; height: 220px; z-index: 1; background-color: #00aa00; }
    " };
    let overflow_color = Color::rgb(0x44, 0x22, 0x99);
    let sheet = StyleSheet::merge([
        base,
        StyleSheet::new(vec![class_rule(
            "overflow_matrix",
            Style {
                position: Some(Position::Absolute),
                left: Some(rgui_lang::Inset::Px(0.0)),
                top: Some(rgui_lang::Inset::Px(0.0)),
                width: Some(Length::Px(f32::MAX / 4.0)),
                height: Some(Length::Px(60.0)),
                background_color: Some(overflow_color),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(0.0),
                    y: Length::Px(0.0),
                }),
                transform: Some(Transform::Matrix {
                    a: 8.0,
                    b: 0.0,
                    c: 4.0,
                    d: 4.0,
                    tx: 0.0,
                    ty: 0.0,
                }),
                ..Style::default()
            },
        )]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="backdrop" class="backdrop" />
            <Panel id="overflow" class="overflow_matrix" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 220));
    let repeated = compute_layout(&view_node, &sheet, RenderTarget::new(320, 220));
    assert_eq!(tree, repeated);
    let overflow = node_by_id(&tree, "overflow");
    let backdrop = node_by_id(&tree, "backdrop");
    assert!(overflow.local_border_box.width > 0.0);
    assert!(overflow.local_to_final.a.is_finite() && overflow.local_to_final.c.is_finite());
    assert!(overflow.local_to_final.inverse().is_none());
    assert!(!overflow.visible);
    assert_node_safe(overflow);
    assert!(!display_contains_color(&tree, overflow_color));
    let probe = Point::new(120.0, 90.0);
    assert_eq!(tree.hit_test(probe), Some(backdrop.id));
    assert_eq!(tree.hit_test(probe), repeated.hit_test(probe));
}

#[test]
fn zero_viewport_and_degenerate_clip_are_finite_invisible_and_repeatable() {
    let sheet = style! { "
        .root { width: 260px; height: 180px; }
        .matrix { width: 100px; height: 60px; background-color: #336699; transform-origin: 4px 5px; transform: matrix(1.2, 0.2, -0.3, 0.9, 8, 6); }
        .singular { width: 80px; height: 40px; background-color: #aa3300; transform-origin: 0px 0px; transform: matrix(1, 2, 2, 4, 0, 0); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel id="matrix" class="matrix" />
            <Panel id="singular" class="singular" />
        </Column>
    };
    let target = RenderTarget::new(0, 0);
    let tree = compute_layout(&view_node, &sheet, target);
    let repeated = compute_layout(&view_node, &sheet, target);
    assert_eq!(tree, repeated);
    assert!(tree.display_list().commands.is_empty());
    for node in tree.nodes() {
        assert!(!node.visible);
        assert_node_safe(node);
    }
    assert!(node_by_id(&tree, "singular")
        .local_to_final
        .inverse()
        .is_none());
    for probe in [
        Point::new(0.0, 0.0),
        Point::new(40.0, 30.0),
        Point::new(f32::NAN, 10.0),
        Point::new(f32::INFINITY, 10.0),
    ] {
        assert_eq!(tree.hit_test(probe), None);
    }
}
