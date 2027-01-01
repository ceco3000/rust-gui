use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, Rect, RenderTarget};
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

fn function_affine(function: TransformFunction) -> Affine2D {
    match function {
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
    }
}

fn list_affine(list: TransformList) -> Affine2D {
    list.as_slice()
        .iter()
        .copied()
        .fold(Affine2D::IDENTITY, |accumulator, function| {
            accumulator.after(function_affine(function))
        })
}

fn own_affine(list: TransformList, origin: Point) -> Affine2D {
    Affine2D::translation(origin.x, origin.y)
        .after(list_affine(list))
        .after(Affine2D::translation(-origin.x, -origin.y))
}

fn assert_positive_zero(value: f32) {
    assert!(value.is_finite(), "expected finite value, got {value:?}");
    if value == 0.0 {
        assert_eq!(value.to_bits(), 0.0_f32.to_bits());
    }
}

fn assert_rect_safe(rect: Rect) {
    for value in [
        rect.x,
        rect.y,
        rect.width,
        rect.height,
        rect.right(),
        rect.bottom(),
    ] {
        assert_positive_zero(value);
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
        assert_positive_zero(value);
    }
    for polygon in [
        &node.border_polygon,
        &node.content_polygon,
        &node.clip_polygon,
    ] {
        for vertex in polygon.vertices() {
            assert_positive_zero(vertex.x);
            assert_positive_zero(vertex.y);
        }
    }
}

fn assert_polygon_inside_rect(polygon: &ConvexPolygon, bounds: Rect) {
    for vertex in polygon.vertices() {
        assert!(vertex.x >= bounds.x && vertex.x <= bounds.right());
        assert!(vertex.y >= bounds.y && vertex.y <= bounds.bottom());
    }
}

fn assert_aabb_has_outside_point(polygon: &ConvexPolygon) -> Point {
    let bounds = polygon.bounds();
    let outside = (0..32).find_map(|row| {
        (0..32).find_map(|column| {
            let point = Point::new(
                bounds.x + bounds.width * (column as f32 + 0.5) / 32.0,
                bounds.y + bounds.height * (row as f32 + 0.5) / 32.0,
            );
            (bounds.contains(point) && !polygon.contains(point)).then_some(point)
        })
    });
    outside.expect("mixed affine polygon must not fill its conservative AABB")
}

#[test]
fn mixed_four_function_list_has_exact_polygon_conservative_aabb_and_no_negative_zero() {
    let sheet = style! { "
        .root { width: 300px; height: 220px; }
        .shape { position: absolute; left: 34px; top: 28px; width: 84px; height: 38px; padding: 4px; background-color: #336699; transform-origin: 17px 9px; transform: translate(12px, -7px) scale(-1.5, 0.75) rotate(-25deg) skew(12deg, -8deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="shape" class="shape" /></Row>
    };
    let target = RenderTarget::new(300, 220);
    let tree = compute_layout(&view_node, &sheet, target);
    let repeated = compute_layout(&view_node, &sheet, target);
    assert_eq!(tree, repeated);

    let shape = node_by_id(&tree, "shape");
    let expected_list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(12.0),
            y: Length::Px(-7.0),
        },
        TransformFunction::Scale { x: -1.5, y: 0.75 },
        TransformFunction::Rotate { degrees: -25.0 },
        TransformFunction::Skew {
            x_degrees: 12.0,
            y_degrees: -8.0,
        },
    ])
    .unwrap();
    let expected_final =
        Affine2D::translation(34.0, 28.0).after(own_affine(expected_list, Point::new(17.0, 9.0)));

    assert_eq!(shape.transform_list, Some(expected_list));
    assert_eq!(shape.local_to_final, expected_final);
    assert_eq!(
        shape.border_polygon,
        ConvexPolygon::from_rect(shape.local_border_box).transformed(expected_final)
    );
    assert_eq!(
        shape.content_polygon,
        ConvexPolygon::from_rect(shape.local_content_box).transformed(expected_final)
    );
    assert_eq!(shape.border_box, shape.border_polygon.bounds());
    assert_eq!(shape.content_box, shape.content_polygon.bounds());
    assert_rect_safe(shape.local_border_box);
    assert_rect_safe(shape.border_box);
    assert_polygon_inside_rect(&shape.border_polygon, shape.border_box);
    assert!(
        shape.border_polygon.area() < shape.border_box.width * shape.border_box.height,
        "transformed polygon must be strictly smaller than its conservative AABB"
    );
    let aabb_only = assert_aabb_has_outside_point(&shape.border_polygon);
    assert!(!shape.border_polygon.contains(aabb_only));
    assert!(shape.local_to_final.inverse().is_some());
    assert_node_safe(
        tree.nodes()
            .iter()
            .find(|node| node.id == shape.id)
            .unwrap(),
    );
    for node in tree.nodes() {
        assert_node_safe(node);
    }
}

#[test]
fn reflected_ancestor_lists_compose_with_child_list_and_keep_local_bounds_canonical() {
    let sheet = style! { "
        .root { width: 360px; height: 260px; }
        .outer { position: absolute; left: 18px; top: 12px; width: 180px; height: 120px; transform-origin: 20px 10px; transform: translate(5px, -3px) scale(-1, 0.8) rotate(12deg); }
        .middle { position: absolute; left: 12px; top: 14px; width: 100px; height: 70px; transform-origin: 5px 7px; transform: rotate(15deg) scale(1.2, 0.5) translate(-6px, 4px); }
        .leaf { position: absolute; left: 8px; top: 6px; width: 40px; height: 24px; transform-origin: 3px 2px; transform: rotate(-30deg) skew(10deg, -5deg) scale(-2, 1) translate(4px, -3px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer">
                <Column id="middle" class="middle"><Panel id="leaf" class="leaf" /></Column>
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(360, 260));
    let repeated = compute_layout(&view_node, &sheet, RenderTarget::new(360, 260));
    assert_eq!(tree, repeated);

    let outer = node_by_id(&tree, "outer");
    let middle = node_by_id(&tree, "middle");
    let leaf = node_by_id(&tree, "leaf");
    let outer_list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(5.0),
            y: Length::Px(-3.0),
        },
        TransformFunction::Scale { x: -1.0, y: 0.8 },
        TransformFunction::Rotate { degrees: 12.0 },
    ])
    .unwrap();
    let middle_list = TransformList::new(&[
        TransformFunction::Rotate { degrees: 15.0 },
        TransformFunction::Scale { x: 1.2, y: 0.5 },
        TransformFunction::Translate {
            x: Length::Px(-6.0),
            y: Length::Px(4.0),
        },
    ])
    .unwrap();
    let leaf_list = TransformList::new(&[
        TransformFunction::Rotate { degrees: -30.0 },
        TransformFunction::Skew {
            x_degrees: 10.0,
            y_degrees: -5.0,
        },
        TransformFunction::Scale { x: -2.0, y: 1.0 },
        TransformFunction::Translate {
            x: Length::Px(4.0),
            y: Length::Px(-3.0),
        },
    ])
    .unwrap();
    let expected_outer =
        Affine2D::translation(18.0, 12.0).after(own_affine(outer_list, Point::new(20.0, 10.0)));
    let expected_middle = expected_outer
        .after(Affine2D::translation(12.0, 14.0))
        .after(own_affine(middle_list, Point::new(5.0, 7.0)));
    let expected_leaf = expected_middle
        .after(Affine2D::translation(8.0, 6.0))
        .after(own_affine(leaf_list, Point::new(3.0, 2.0)));

    assert_eq!(outer.local_to_final, expected_outer);
    assert_eq!(middle.local_to_final, expected_middle);
    assert_eq!(leaf.local_to_final, expected_leaf);
    assert_eq!(leaf.local_border_box, Rect::new(0.0, 0.0, 40.0, 24.0));
    for node in [outer, middle, leaf] {
        assert_eq!(
            node.border_polygon,
            ConvexPolygon::from_rect(node.local_border_box).transformed(node.local_to_final)
        );
        assert_eq!(
            node.content_polygon,
            ConvexPolygon::from_rect(node.local_content_box).transformed(node.local_to_final)
        );
        assert_eq!(node.border_box, node.border_polygon.bounds());
        assert_eq!(node.content_box, node.content_polygon.bounds());
        assert!(node.border_box.width >= 0.0 && node.border_box.height >= 0.0);
        assert!(node.local_to_final.inverse().is_some());
    }
    let determinant = leaf.local_to_final.a * leaf.local_to_final.d
        - leaf.local_to_final.b * leaf.local_to_final.c;
    assert!(
        determinant > 0.0,
        "two reflecting layers must cancel orientation parity"
    );
    let local = Point::new(7.0, 9.0);
    let mapped = leaf.local_to_final.map_point(local).unwrap();
    let recovered = leaf
        .local_to_final
        .inverse()
        .unwrap()
        .map_point(mapped)
        .unwrap();
    assert!((recovered.x - local.x).abs() < 1e-3);
    assert!((recovered.y - local.y).abs() < 1e-3);
    for node in tree.nodes() {
        assert_node_safe(node);
    }
}
