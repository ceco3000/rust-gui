use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::Length;
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, TransformFunction, TransformList,
    TransformOrigin, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn class_rule(class: &str, style: rgui_lang::Style) -> rgui_lang::StyleRule {
    rgui_lang::StyleRule {
        selector: rgui_lang::Selector {
            segments: vec![vec![rgui_lang::SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn assert_point_close(actual: Point, expected: Point) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-4 && (actual.y - expected.y).abs() <= 1e-4,
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_rect_close(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-4
            && (actual.y - expected.y).abs() <= 1e-4
            && (actual.width - expected.width).abs() <= 1e-4
            && (actual.height - expected.height).abs() <= 1e-4,
        "expected {expected:?}, got {actual:?}"
    );
}

fn list_function_affine(function: TransformFunction) -> Affine2D {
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
            acc.after(list_function_affine(function))
        })
}

fn own_affine(list: TransformList, origin: Point) -> Affine2D {
    Affine2D::translation(origin.x, origin.y)
        .after(list_affine(list))
        .after(Affine2D::translation(-origin.x, -origin.y))
}

fn rendered_corners(node: &LayoutNode) -> Vec<Point> {
    let rect = node.local_border_box;
    rect_corners(rect)
        .into_iter()
        .map(|point| node.local_to_final.map_point(point).expect("finite map"))
        .collect()
}

fn rect_corners(rect: Rect) -> [Point; 4] {
    [
        Point::new(rect.x, rect.y),
        Point::new(rect.right(), rect.y),
        Point::new(rect.right(), rect.bottom()),
        Point::new(rect.x, rect.bottom()),
    ]
}

#[test]
fn translate_rotate_order_differs_and_matches_outer_after_inner() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; }
        .tr { position: absolute; left: 20px; top: 30px; width: 100px; height: 60px; transform-origin: 0px 0px; transform: translate(10px, 0px) rotate(90deg); }
        .rt { position: absolute; left: 20px; top: 30px; width: 100px; height: 60px; transform-origin: 0px 0px; transform: rotate(90deg) translate(10px, 0px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="tr" class="tr" />
            <Panel id="rt" class="rt" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let tr = node_by_id(&tree, "tr");
    let rt = node_by_id(&tree, "rt");
    let base = Affine2D::translation(20.0, 30.0);
    let expected_tr = base
        .after(Affine2D::translation(10.0, 0.0))
        .after(Affine2D::rotation_degrees(90.0));
    let expected_rt = base
        .after(Affine2D::rotation_degrees(90.0))
        .after(Affine2D::translation(10.0, 0.0));

    assert_eq!(tr.local_to_final, expected_tr);
    assert_eq!(rt.local_to_final, expected_rt);
    assert_ne!(tr.local_to_final, rt.local_to_final);
    assert_ne!(tr.border_polygon, rt.border_polygon);
    assert_eq!(
        tr.border_polygon,
        ConvexPolygon::from_rect(tr.local_border_box).transformed(expected_tr)
    );
    assert_eq!(
        rt.border_polygon,
        ConvexPolygon::from_rect(rt.local_border_box).transformed(expected_rt)
    );
    let expected_corners = [
        (Point::new(0.0, 0.0), Point::new(30.0, 30.0)),
        (Point::new(100.0, 0.0), Point::new(30.0, 130.0)),
        (Point::new(100.0, 60.0), Point::new(-30.0, 130.0)),
        (Point::new(0.0, 60.0), Point::new(-30.0, 30.0)),
    ];
    for (local, expected) in expected_corners {
        let mapped = tr.local_to_final.map_point(local).unwrap();
        assert_point_close(mapped, expected);
        assert_point_close(expected_tr.map_point(local).unwrap(), expected);
        assert!(tr.border_polygon.contains(expected));
    }
    assert_point_close(
        expected_tr.map_point(Point::new(0.0, 0.0)).unwrap(),
        Point::new(30.0, 30.0),
    );
}

#[test]
fn mixed_four_function_list_affine_is_left_fold() {
    let sheet = style! { "
        .root { width: 360px; height: 260px; }
        .mixed { position: absolute; left: 31px; top: 27px; width: 100px; height: 60px; transform-origin: 7px 11px; transform: translate(15px, -8px) scale(2, 0.5) rotate(35deg) skew(18deg, -12deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="mixed" class="mixed" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(360, 260));
    let mixed = node_by_id(&tree, "mixed");
    let list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(15.0),
            y: Length::Px(-8.0),
        },
        TransformFunction::Scale { x: 2.0, y: 0.5 },
        TransformFunction::Rotate { degrees: 35.0 },
        TransformFunction::Skew {
            x_degrees: 18.0,
            y_degrees: -12.0,
        },
    ])
    .unwrap();
    let expected = Affine2D::translation(31.0, 27.0).after(own_affine(list, Point::new(7.0, 11.0)));

    assert_eq!(mixed.local_to_final, expected);
    assert_eq!(
        mixed.border_polygon,
        ConvexPolygon::from_rect(mixed.local_border_box).transformed(expected)
    );
    assert_eq!(mixed.border_box, mixed.border_polygon.bounds());
    assert!(mixed.border_polygon.vertices().len() == 4);
    let corners = rendered_corners(mixed);
    assert!(corners
        .iter()
        .all(|point| mixed.border_polygon.contains(*point)));
    let min_x = corners
        .iter()
        .map(|point| point.x)
        .fold(f32::INFINITY, f32::min);
    let min_y = corners
        .iter()
        .map(|point| point.y)
        .fold(f32::INFINITY, f32::min);
    let max_x = corners
        .iter()
        .map(|point| point.x)
        .fold(f32::NEG_INFINITY, f32::max);
    let max_y = corners
        .iter()
        .map(|point| point.y)
        .fold(f32::NEG_INFINITY, f32::max);
    let expected_aabb = Rect::new(min_x, min_y, max_x - min_x, max_y - min_y);
    assert_rect_close(mixed.border_box, expected_aabb);
}

#[test]
fn origin_is_applied_once_to_whole_list() {
    let sheet = style! { "
        .root { width: 360px; height: 240px; }
        .center { position: absolute; left: 20px; top: 30px; width: 100px; height: 60px; transform: translate(10px, 0px) rotate(90deg) skew(20deg, 0deg); }
        .explicit { position: absolute; left: 20px; top: 30px; width: 100px; height: 60px; transform-origin: 12px 8px; transform: translate(10px, 0px) rotate(90deg) skew(20deg, 0deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="center" class="center" />
            <Panel id="explicit" class="explicit" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(360, 240));
    let list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(10.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Rotate { degrees: 90.0 },
        TransformFunction::Skew {
            x_degrees: 20.0,
            y_degrees: 0.0,
        },
    ])
    .unwrap();
    let center = node_by_id(&tree, "center");
    let explicit = node_by_id(&tree, "explicit");
    let expected_center =
        Affine2D::translation(20.0, 30.0).after(own_affine(list, Point::new(50.0, 30.0)));
    let expected_explicit =
        Affine2D::translation(20.0, 30.0).after(own_affine(list, Point::new(12.0, 8.0)));
    let repeated_pivot = |origin: Point| {
        let with_pivot = list
            .as_slice()
            .iter()
            .copied()
            .fold(Affine2D::IDENTITY, |acc, function| {
                acc.after(Affine2D::translation(origin.x, origin.y))
                    .after(list_function_affine(function))
            })
            .after(Affine2D::translation(-origin.x, -origin.y));
        Affine2D::translation(20.0, 30.0).after(with_pivot)
    };

    assert_eq!(center.transform_origin, Point::new(50.0, 30.0));
    assert_eq!(explicit.transform_origin, Point::new(12.0, 8.0));
    assert_eq!(center.local_to_final, expected_center);
    assert_eq!(explicit.local_to_final, expected_explicit);
    assert_ne!(
        center.local_to_final,
        repeated_pivot(Point::new(50.0, 30.0))
    );
    assert_eq!(
        center.border_polygon,
        ConvexPolygon::from_rect(center.local_border_box).transformed(expected_center)
    );
    assert_eq!(
        explicit.border_polygon,
        ConvexPolygon::from_rect(explicit.local_border_box).transformed(expected_explicit)
    );
}

#[test]
fn ancestor_list_chain_is_parent_after_own() {
    let sheet = style! { "
        .root { width: 360px; height: 260px; flex-direction: column; align-items: flex-start; }
        .outer { width: 120px; height: 80px; padding: 5px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform-origin: 10px 5px; transform: scale(2, 0.5) rotate(30deg); }
        .middle { width: 60px; height: 30px; padding: 3px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform-origin: 3px 4px; transform: rotate(-20deg) translate(6px, 2px); }
        .leaf { width: 20px; height: 10px; flex-shrink: 0; transform-origin: 1px 2px; transform: skew(15deg, -5deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="outer" class="outer">
                <Column id="middle" class="middle"><Panel id="leaf" class="leaf" /></Column>
            </Column>
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(360, 260));
    let outer = node_by_id(&tree, "outer");
    let middle = node_by_id(&tree, "middle");
    let leaf = node_by_id(&tree, "leaf");
    let outer_list = TransformList::new(&[
        TransformFunction::Scale { x: 2.0, y: 0.5 },
        TransformFunction::Rotate { degrees: 30.0 },
    ])
    .unwrap();
    let middle_list = TransformList::new(&[
        TransformFunction::Rotate { degrees: -20.0 },
        TransformFunction::Translate {
            x: Length::Px(6.0),
            y: Length::Px(2.0),
        },
    ])
    .unwrap();
    let leaf_list = TransformList::new(&[TransformFunction::Skew {
        x_degrees: 15.0,
        y_degrees: -5.0,
    }])
    .unwrap();
    let expected_outer = own_affine(outer_list, Point::new(10.0, 5.0));
    let expected_middle = expected_outer
        .after(Affine2D::translation(5.0, 5.0))
        .after(own_affine(middle_list, Point::new(3.0, 4.0)));
    let expected_leaf = expected_middle
        .after(Affine2D::translation(3.0, 3.0))
        .after(own_affine(leaf_list, Point::new(1.0, 2.0)));

    assert_eq!(outer.local_to_final, expected_outer);
    assert_eq!(middle.local_to_final, expected_middle);
    assert_eq!(leaf.local_to_final, expected_leaf);
    assert_eq!(
        middle.local_to_final,
        outer
            .local_to_final
            .after(Affine2D::translation(5.0, 5.0))
            .after(own_affine(middle_list, Point::new(3.0, 4.0)))
    );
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
    }
    let local = Point::new(3.0, 4.0);
    let mapped = leaf.local_to_final.map_point(local).unwrap();
    let inverse = leaf.local_to_final.inverse().unwrap();
    assert_point_close(inverse.map_point(mapped).unwrap(), local);
}

#[test]
fn single_translate_and_singleton_list_preserve_translation_semantics() {
    let sheet = style! { "
        .root { width: 300px; height: 160px; }
        .single { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 15px 5px; transform: translate(7px, -3px); }
    " };
    let singleton = TransformList::new(&[TransformFunction::Translate {
        x: Length::Px(7.0),
        y: Length::Px(-3.0),
    }])
    .unwrap();
    let programmatic_sheet = rgui_lang::StyleSheet::merge([
        sheet.clone(),
        rgui_lang::StyleSheet::new(vec![
            class_rule(
                "singleton",
                rgui_lang::Style {
                    position: Some(rgui_lang::Position::Absolute),
                    left: Some(rgui_lang::Inset::Px(60.0)),
                    top: Some(rgui_lang::Inset::Px(15.0)),
                    width: Some(rgui_lang::Length::Px(40.0)),
                    height: Some(rgui_lang::Length::Px(20.0)),
                    transform_origin: Some(TransformOrigin {
                        x: Length::Px(42.0),
                        y: Length::Px(17.0),
                    }),
                    transform: Some(rgui_lang::Transform::List(singleton)),
                    ..rgui_lang::Style::default()
                },
            ),
            class_rule(
                "negative",
                rgui_lang::Style {
                    position: Some(rgui_lang::Position::Absolute),
                    left: Some(rgui_lang::Inset::Px(120.0)),
                    top: Some(rgui_lang::Inset::Px(20.0)),
                    width: Some(rgui_lang::Length::Px(50.0)),
                    height: Some(rgui_lang::Length::Px(30.0)),
                    transform_origin: Some(TransformOrigin {
                        x: Length::Px(5.0),
                        y: Length::Px(6.0),
                    }),
                    transform: Some(rgui_lang::Transform::List(
                        TransformList::new(&[
                            TransformFunction::Translate {
                                x: Length::Px(5.0),
                                y: Length::Px(-7.0),
                            },
                            TransformFunction::Scale { x: -2.0, y: 0.5 },
                            TransformFunction::Rotate { degrees: -390.0 },
                        ])
                        .unwrap(),
                    )),
                    ..rgui_lang::Style::default()
                },
            ),
        ]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="single" class="single" />
            <Panel id="singleton" class="singleton" />
            <Panel id="negative" class="negative" />
        </Row>
    };
    let tree = compute_layout(&view_node, &programmatic_sheet, RenderTarget::new(300, 160));
    let single = node_by_id(&tree, "single");
    let singleton = node_by_id(&tree, "singleton");
    let negative = node_by_id(&tree, "negative");

    assert_eq!(single.local_to_final, Affine2D::translation(17.0, 17.0));
    assert_eq!(singleton.local_to_final, Affine2D::translation(67.0, 12.0));
    assert_eq!(single.transform_origin, Point::new(15.0, 5.0));
    assert_eq!(singleton.transform_origin, Point::new(42.0, 17.0));
    assert_eq!(single.local_to_final, Affine2D::translation(17.0, 17.0));
    let singleton_list = TransformList::new(&[TransformFunction::Translate {
        x: Length::Px(7.0),
        y: Length::Px(-3.0),
    }])
    .unwrap();
    assert_eq!(
        singleton.local_to_final,
        Affine2D::translation(60.0, 15.0).after(own_affine(singleton_list, Point::new(42.0, 17.0)))
    );

    let negative_list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(5.0),
            y: Length::Px(-7.0),
        },
        TransformFunction::Scale { x: -2.0, y: 0.5 },
        TransformFunction::Rotate { degrees: -30.0 },
    ])
    .unwrap();
    let expected_negative =
        Affine2D::translation(120.0, 20.0).after(own_affine(negative_list, Point::new(5.0, 6.0)));
    assert_eq!(negative.local_to_final, expected_negative);
    assert_eq!(
        negative.local_to_final,
        Affine2D::translation(120.0, 20.0)
            .after(Affine2D::translation(5.0, 6.0))
            .after(Affine2D::translation(5.0, -7.0))
            .after(Affine2D::scaling(-2.0, 0.5))
            .after(Affine2D::rotation_degrees(-30.0))
            .after(Affine2D::translation(-5.0, -6.0))
    );
    for node in [single, singleton, negative] {
        assert!(node.local_to_final.a.is_finite());
        assert!(node.local_to_final.b.is_finite());
        assert!(node.local_to_final.c.is_finite());
        assert!(node.local_to_final.d.is_finite());
        assert!(node.local_to_final.tx.is_finite());
        assert!(node.local_to_final.ty.is_finite());
        assert!(node.local_to_final.inverse().is_some());
    }
}
