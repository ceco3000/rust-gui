use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, Inset, LayoutNode, LayoutTree, Length, Position, Selector,
    SelectorPart, Style, StyleRule, StyleSheet, Transform, TransformFunction, TransformList,
    TransformOrigin, ViewNode,
};

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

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
        .fold(Affine2D::IDENTITY, |acc, function| {
            acc.after(function_affine(function))
        })
}

fn own_affine(list: TransformList, origin: Point) -> Affine2D {
    Affine2D::translation(origin.x, origin.y)
        .after(list_affine(list))
        .after(Affine2D::translation(-origin.x, -origin.y))
}

fn repeated_origin_affine(list: TransformList, origin: Point) -> Affine2D {
    list.as_slice()
        .iter()
        .copied()
        .fold(Affine2D::IDENTITY, |acc, function| {
            acc.after(Affine2D::translation(origin.x, origin.y))
                .after(function_affine(function))
        })
        .after(Affine2D::translation(-origin.x, -origin.y))
}

fn absolute_style(transform: Transform, origin: Option<TransformOrigin>) -> Style {
    Style {
        position: Some(Position::Absolute),
        left: Some(Inset::Px(0.0)),
        top: Some(Inset::Px(0.0)),
        width: Some(Length::Px(100.0)),
        height: Some(Length::Px(60.0)),
        transform: Some(transform),
        transform_origin: origin,
        ..Style::default()
    }
}

fn assert_affine_close(actual: Affine2D, expected: Affine2D) {
    for (name, actual, expected) in [
        ("a", actual.a, expected.a),
        ("b", actual.b, expected.b),
        ("c", actual.c, expected.c),
        ("d", actual.d, expected.d),
        ("tx", actual.tx, expected.tx),
        ("ty", actual.ty, expected.ty),
    ] {
        assert!(
            (actual - expected).abs() <= 1e-4,
            "{name}: expected {expected:?}, got {actual:?}"
        );
    }
}

#[test]
fn matrix_mapping_matches_public_field_formula_and_f64_intermediate_precision() {
    let matrix = Transform::Matrix {
        a: 2.0,
        b: 4.0,
        c: -1.0,
        d: 0.5,
        tx: 10.0,
        ty: -6.0,
    };
    let matrix_list = TransformList::new(&[TransformFunction::Matrix {
        a: 2.0,
        b: 4.0,
        c: -1.0,
        d: 0.5,
        tx: 10.0,
        ty: -6.0,
    }])
    .unwrap();
    let precision = Transform::Matrix {
        a: -731_271.5,
        b: 0.0,
        c: 694_867.5,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };
    let sheet = StyleSheet::merge([
        style! { "
            .root { width: 240px; height: 180px; align-items: flex-start; }
        " },
        StyleSheet::new(vec![
            class_rule(
                "mapped",
                absolute_style(
                    matrix,
                    Some(TransformOrigin {
                        x: Length::Px(0.0),
                        y: Length::Px(0.0),
                    }),
                ),
            ),
            class_rule(
                "precision",
                absolute_style(
                    precision,
                    Some(TransformOrigin {
                        x: Length::Px(0.0),
                        y: Length::Px(0.0),
                    }),
                ),
            ),
        ]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="mapped" class="mapped" />
            <Panel id="precision" class="precision" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 180));
    let mapped = node_by_id(&tree, "mapped");
    let precision_node = node_by_id(&tree, "precision");

    assert_eq!(mapped.transform_list, Some(matrix_list));
    assert_eq!(
        mapped.local_to_final,
        Affine2D {
            a: 2.0,
            b: 4.0,
            c: -1.0,
            d: 0.5,
            tx: 10.0,
            ty: -6.0,
        }
    );
    assert_eq!(
        mapped.local_to_final.map_point(Point::new(2.0, 3.0)),
        Some(Point::new(11.0, 3.5))
    );
    let precision_mapped = precision_node
        .local_to_final
        .map_point(Point::new(-9_129.826, -101_017.87))
        .expect("finite precision mapping");
    assert_eq!(
        precision_mapped.x.to_bits(),
        (-63_517_650_944.0_f64 as f32).to_bits()
    );
    assert_eq!(precision_mapped.y, -101_017.87_f32);
    assert_ne!(
        precision_mapped.x.to_bits(),
        (-63_517_655_040.0_f64 as f32).to_bits()
    );
}

#[test]
fn translate_and_matrix_order_is_non_commutative_and_all_positions_left_fold() {
    let sheet = style! { "
        .root { width: 420px; height: 260px; align-items: flex-start; }
        .tm { position: absolute; left: 0px; top: 0px; width: 10px; height: 10px; transform-origin: 0px 0px; transform: translate(10px, 0px) matrix(2, 0, 0, 3, 0, 0); }
        .mt { position: absolute; left: 0px; top: 0px; width: 10px; height: 10px; transform-origin: 0px 0px; transform: matrix(2, 0, 0, 3, 0, 0) translate(10px, 0px); }
        .first { position: absolute; left: 0px; top: 0px; width: 10px; height: 10px; transform-origin: 0px 0px; transform: matrix(2, 0, 0, 3, 0, 0) translate(10px, 0px) rotate(0deg); }
        .middle { position: absolute; left: 0px; top: 0px; width: 10px; height: 10px; transform-origin: 0px 0px; transform: translate(10px, 0px) matrix(2, 0, 0, 3, 0, 0) skew(0deg, 0deg); }
        .tail { position: absolute; left: 0px; top: 0px; width: 10px; height: 10px; transform-origin: 0px 0px; transform: translate(10px, 0px) rotate(0deg) matrix(2, 0, 0, 3, 0, 0); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="tm" class="tm" />
            <Panel id="mt" class="mt" />
            <Panel id="first" class="first" />
            <Panel id="middle" class="middle" />
            <Panel id="tail" class="tail" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(420, 260));
    let tm = node_by_id(&tree, "tm");
    let mt = node_by_id(&tree, "mt");
    let first = node_by_id(&tree, "first");
    let middle = node_by_id(&tree, "middle");
    let tail = node_by_id(&tree, "tail");

    assert_eq!(
        tm.local_to_final.map_point(Point::new(1.0, 1.0)),
        Some(Point::new(12.0, 3.0))
    );
    assert_eq!(
        mt.local_to_final.map_point(Point::new(1.0, 1.0)),
        Some(Point::new(22.0, 3.0))
    );

    let function = |index| match index {
        0 => TransformFunction::Translate {
            x: Length::Px(10.0),
            y: Length::Px(0.0),
        },
        1 => TransformFunction::Matrix {
            a: 2.0,
            b: 0.0,
            c: 0.0,
            d: 3.0,
            tx: 0.0,
            ty: 0.0,
        },
        2 => TransformFunction::Rotate { degrees: 0.0 },
        3 => TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: 0.0,
        },
        _ => TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(0.0),
        },
    };
    let expected = |indices: &[usize]| indices.iter().copied().map(function).collect::<Vec<_>>();
    let cases = [
        (first, expected(&[1, 0, 2])),
        (middle, expected(&[0, 1, 3])),
        (tail, expected(&[0, 2, 1])),
    ];
    for (node, functions) in cases {
        let list = TransformList::new(&functions).unwrap();
        assert_eq!(node.transform_list, Some(list));
        assert_eq!(node.local_to_final, list_affine(list));
    }
}

#[test]
fn single_matrix_and_every_list_conjugate_origin_once() {
    let single = Transform::Matrix {
        a: 1.5,
        b: 0.25,
        c: -0.5,
        d: 2.0,
        tx: 7.0,
        ty: -4.0,
    };
    let singleton_list = TransformList::new(&[TransformFunction::Matrix {
        a: 1.5,
        b: 0.25,
        c: -0.5,
        d: 2.0,
        tx: 7.0,
        ty: -4.0,
    }])
    .unwrap();
    let mixed_list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(10.0),
            y: Length::Px(5.0),
        },
        TransformFunction::Rotate { degrees: 25.0 },
        TransformFunction::Matrix {
            a: 0.8,
            b: -0.4,
            c: 0.6,
            d: 1.2,
            tx: 4.0,
            ty: -3.0,
        },
        TransformFunction::Skew {
            x_degrees: 12.0,
            y_degrees: -7.0,
        },
    ])
    .unwrap();
    let sheet = StyleSheet::merge([
        style! { "
            .root { width: 300px; height: 240px; align-items: flex-start; }
        " },
        StyleSheet::new(vec![
            class_rule("single", absolute_style(single, None)),
            class_rule(
                "single_explicit",
                absolute_style(
                    single,
                    Some(TransformOrigin {
                        x: Length::Px(12.0),
                        y: Length::Px(8.0),
                    }),
                ),
            ),
            class_rule(
                "singleton",
                absolute_style(Transform::List(singleton_list), None),
            ),
            class_rule(
                "singleton_explicit",
                absolute_style(
                    Transform::List(singleton_list),
                    Some(TransformOrigin {
                        x: Length::Px(12.0),
                        y: Length::Px(8.0),
                    }),
                ),
            ),
            class_rule("mixed", absolute_style(Transform::List(mixed_list), None)),
            class_rule(
                "mixed_explicit",
                absolute_style(
                    Transform::List(mixed_list),
                    Some(TransformOrigin {
                        x: Length::Px(12.0),
                        y: Length::Px(8.0),
                    }),
                ),
            ),
        ]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="single" class="single" />
            <Panel id="single_explicit" class="single_explicit" />
            <Panel id="singleton" class="singleton" />
            <Panel id="singleton_explicit" class="singleton_explicit" />
            <Panel id="mixed" class="mixed" />
            <Panel id="mixed_explicit" class="mixed_explicit" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 240));
    let center = Point::new(50.0, 30.0);
    let explicit = Point::new(12.0, 8.0);
    let cases = [
        ("single", singleton_list, center, false),
        ("single_explicit", singleton_list, explicit, false),
        ("singleton", singleton_list, center, false),
        ("singleton_explicit", singleton_list, explicit, false),
        ("mixed", mixed_list, center, true),
        ("mixed_explicit", mixed_list, explicit, true),
    ];
    for (id, list, origin, should_differ_from_repeated) in cases {
        let node = node_by_id(&tree, id);
        let expected = own_affine(list, origin);
        assert_eq!(node.transform_origin, origin);
        assert_eq!(node.local_to_final, expected);
        for local in [
            Point::new(0.0, 0.0),
            Point::new(23.0, 17.0),
            Point::new(100.0, 60.0),
        ] {
            assert_eq!(
                node.local_to_final.map_point(local),
                expected.map_point(local)
            );
        }
        assert_eq!(
            node.border_polygon,
            ConvexPolygon::from_rect(node.local_border_box).transformed(expected)
        );
        if should_differ_from_repeated {
            assert_ne!(node.local_to_final, repeated_origin_affine(list, origin));
        }
    }
}

#[test]
fn ancestor_matrix_propagation_is_parent_after_own() {
    let sheet = style! { "
        .root { width: 360px; height: 260px; flex-direction: column; align-items: flex-start; }
        .outer { width: 140px; height: 90px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform-origin: 10px 5px; transform: scale(1.5, 0.75) rotate(25deg) matrix(1, 0.25, -0.2, 2, 7, -3); }
        .leaf { width: 40px; height: 30px; flex-shrink: 0; transform-origin: 3px 4px; transform: matrix(-1, 0.2, 0.3, 1, 5, -2) translate(7px, -3px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="outer" class="outer">
                <Panel id="leaf" class="leaf" />
            </Column>
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(360, 260));
    let outer = node_by_id(&tree, "outer");
    let leaf = node_by_id(&tree, "leaf");
    let outer_list = TransformList::new(&[
        TransformFunction::Scale { x: 1.5, y: 0.75 },
        TransformFunction::Rotate { degrees: 25.0 },
        TransformFunction::Matrix {
            a: 1.0,
            b: 0.25,
            c: -0.2,
            d: 2.0,
            tx: 7.0,
            ty: -3.0,
        },
    ])
    .unwrap();
    let leaf_list = TransformList::new(&[
        TransformFunction::Matrix {
            a: -1.0,
            b: 0.2,
            c: 0.3,
            d: 1.0,
            tx: 5.0,
            ty: -2.0,
        },
        TransformFunction::Translate {
            x: Length::Px(7.0),
            y: Length::Px(-3.0),
        },
    ])
    .unwrap();
    let outer_own = own_affine(outer_list, Point::new(10.0, 5.0));
    let leaf_own = own_affine(leaf_list, Point::new(3.0, 4.0));
    let expected_leaf = outer_own.after(leaf_own);

    assert_eq!(outer.local_to_final, outer_own);
    assert_eq!(leaf.local_to_final, expected_leaf);
    assert_eq!(leaf.local_to_final, outer.local_to_final.after(leaf_own));
    assert_eq!(
        leaf.border_polygon,
        ConvexPolygon::from_rect(leaf.local_border_box).transformed(expected_leaf)
    );
    for local in [
        Point::new(0.0, 0.0),
        Point::new(17.0, 9.0),
        Point::new(40.0, 30.0),
    ] {
        assert_affine_close(leaf.local_to_final, outer.local_to_final.after(leaf_own));
        assert!(leaf.border_polygon.contains(
            expected_leaf
                .map_point(local)
                .expect("finite mapped corner")
        ));
    }
}
