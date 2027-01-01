use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Length, Selector, SelectorPart, Style,
    StyleRule, StyleSheet, Transform, TransformFunction, TransformList, TransformOrigin, ViewNode,
};

const MAX_EXTENT: f32 = f32::MAX / 4.0;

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

fn resolve_length(value: Length, base: f32) -> f32 {
    match value {
        Length::Px(value) => {
            if value.is_finite() {
                if value == 0.0 {
                    0.0
                } else {
                    value.clamp(-MAX_EXTENT, MAX_EXTENT)
                }
            } else {
                0.0
            }
        }
        Length::Percent(percent) => {
            let normalized = if percent.is_finite() {
                if percent == 0.0 {
                    0.0
                } else {
                    percent.clamp(-MAX_EXTENT, MAX_EXTENT)
                }
            } else {
                0.0
            };
            let resolved = f64::from(base.clamp(0.0, MAX_EXTENT)) * f64::from(normalized) / 100.0;
            if !resolved.is_finite() {
                0.0
            } else {
                let clamped = resolved.clamp(-f64::from(MAX_EXTENT), f64::from(MAX_EXTENT)) as f32;
                if clamped == 0.0 {
                    0.0
                } else {
                    clamped
                }
            }
        }
    }
}

fn function_affine(function: TransformFunction, width: f32, height: f32) -> Affine2D {
    match function {
        TransformFunction::Translate { x, y } => {
            Affine2D::translation(resolve_length(x, width), resolve_length(y, height))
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

fn list_affine(list: TransformList, width: f32, height: f32) -> Affine2D {
    list.as_slice()
        .iter()
        .copied()
        .fold(Affine2D::IDENTITY, |accumulator, function| {
            accumulator.after(function_affine(function, width, height))
        })
}

fn visual_affine(list: TransformList, origin: Point, width: f32, height: f32) -> Affine2D {
    if let [TransformFunction::Translate { x, y }] = list.as_slice() {
        return Affine2D::translation(resolve_length(*x, width), resolve_length(*y, height));
    }
    Affine2D::translation(origin.x, origin.y)
        .after(list_affine(list, width, height))
        .after(Affine2D::translation(-origin.x, -origin.y))
}

fn assert_close(actual: f32, expected: f32) {
    let scale = actual.abs().max(expected.abs()).max(1.0);
    assert!(
        (actual - expected).abs() <= 1e-4 * scale,
        "expected {expected}, got {actual}"
    );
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
        let scale = actual.abs().max(expected.abs()).max(1.0);
        assert!(
            (actual - expected).abs() <= 1e-3 * scale,
            "{name}: expected {expected}, got {actual}"
        );
    }
}

fn assert_polygon_close(actual: &ConvexPolygon, expected: &ConvexPolygon) {
    assert_close(actual.area(), expected.area());
    assert_eq!(actual.vertices().len(), expected.vertices().len());
    for vertex in actual.vertices() {
        assert!(
            expected
                .vertices()
                .iter()
                .any(|candidate| (candidate.x - vertex.x).abs() <= 1e-3
                    && (candidate.y - vertex.y).abs() <= 1e-3),
            "vertex {vertex:?} missing from {expected:?}"
        );
    }
}

fn assert_positive_zero(value: f32) {
    assert!(value.is_finite(), "expected finite value, got {value:?}");
    if value == 0.0 {
        assert_eq!(value.to_bits(), 0.0_f32.to_bits());
    }
}

fn assert_node_safe(node: &LayoutNode) {
    for value in [
        node.border_box.x,
        node.border_box.y,
        node.border_box.width,
        node.border_box.height,
        node.content_box.x,
        node.content_box.y,
        node.content_box.width,
        node.content_box.height,
        node.clip_rect.x,
        node.clip_rect.y,
        node.clip_rect.width,
        node.clip_rect.height,
        node.local_to_final.a,
        node.local_to_final.b,
        node.local_to_final.c,
        node.local_to_final.d,
        node.local_to_final.tx,
        node.local_to_final.ty,
        node.transform_origin.x,
        node.transform_origin.y,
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

fn find_aabb_outside(polygon: &ConvexPolygon) -> Point {
    let bounds = polygon.bounds();
    (0..96)
        .find_map(|row| {
            (0..96).find_map(|column| {
                let point = Point::new(
                    bounds.x + bounds.width * (column as f32 + 0.5) / 96.0,
                    bounds.y + bounds.height * (row as f32 + 0.5) / 96.0,
                );
                (bounds.contains(point) && !polygon.contains(point)).then_some(point)
            })
        })
        .expect("polygon must leave at least one conservative AABB point outside")
}

fn find_border_inside_clip_outside(node: &LayoutNode) -> Point {
    let bounds = node.border_box;
    let inverse = node.local_to_final.inverse().unwrap();
    (0..120)
        .find_map(|row| {
            (0..120).find_map(|column| {
                let point = Point::new(
                    bounds.x + bounds.width * (column as f32 + 0.5) / 120.0,
                    bounds.y + bounds.height * (row as f32 + 0.5) / 120.0,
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
fn percentage_origins_produce_exact_polygons_conservative_aabbs_and_inverse_hits() {
    let sheet = style! { "
        .root { width: 360px; height: 300px; }
        .shape { position: absolute; left: 40px; top: 30px; width: 84px; height: 38px; padding: 4px; border-width: 2px; background-color: #336699; }
        .scale { transform-origin: 25% 50%; transform: scale(1.4, 0.65); }
        .rotate { transform-origin: 100% 100%; transform: rotate(32deg); }
        .skew { transform-origin: -10% 150%; transform: skew(14deg, -7deg); }
        .matrix { transform-origin: 10% 20px; transform: matrix(1.2, 0.25, -0.2, 0.8, 8, -4); }
        .forward { transform-origin: 135% -10%; transform: translate(10%, -5%) rotate(25deg) scale(0.85, 1.15) skew(8deg, -4deg); }
        .reverse { transform-origin: 135% -10%; transform: skew(8deg, -4deg) scale(0.85, 1.15) rotate(25deg) translate(10%, -5%); }
        .clip_parent { position: absolute; left: 28px; top: 24px; width: 160px; height: 130px; overflow: hidden; transform-origin: 25% 75%; transform: translate(4%, -3%) rotate(14deg) scale(1.08, 0.92); }
        .child { position: absolute; left: 42px; top: 16px; width: 94px; height: 58px; transform-origin: 100% 25%; transform: translate(-8%, 12%) scale(1.25, 0.7) rotate(-24deg) skew(12deg, -8deg); background-color: #ff0000; }
    " };
    let root: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Panel id="scale" class="shape scale" />
            <Panel id="rotate" class="shape rotate" />
            <Panel id="skew" class="shape skew" />
            <Panel id="matrix" class="shape matrix" />
            <Panel id="forward" class="shape forward" />
            <Panel id="reverse" class="shape reverse" />
            <Column id="clip_parent" class="clip_parent"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let target = RenderTarget::new(360, 300);
    let tree = compute_layout(&root, &sheet, target);
    let repeated = compute_layout(&root, &sheet, target);
    assert_eq!(tree, repeated);
    assert_eq!(node_by_id(&tree, "root").local_to_final, Affine2D::IDENTITY);

    let cases = [
        (
            "scale",
            TransformList::new(&[TransformFunction::Scale { x: 1.4, y: 0.65 }]).unwrap(),
            Point::new(21.0, 19.0),
        ),
        (
            "rotate",
            TransformList::new(&[TransformFunction::Rotate { degrees: 32.0 }]).unwrap(),
            Point::new(84.0, 38.0),
        ),
        (
            "skew",
            TransformList::new(&[TransformFunction::Skew {
                x_degrees: 14.0,
                y_degrees: -7.0,
            }])
            .unwrap(),
            Point::new(-8.4, 57.0),
        ),
        (
            "matrix",
            TransformList::new(&[TransformFunction::Matrix {
                a: 1.2,
                b: 0.25,
                c: -0.2,
                d: 0.8,
                tx: 8.0,
                ty: -4.0,
            }])
            .unwrap(),
            Point::new(8.4, 20.0),
        ),
        (
            "forward",
            TransformList::new(&[
                TransformFunction::Translate {
                    x: Length::Percent(10.0),
                    y: Length::Percent(-5.0),
                },
                TransformFunction::Rotate { degrees: 25.0 },
                TransformFunction::Scale { x: 0.85, y: 1.15 },
                TransformFunction::Skew {
                    x_degrees: 8.0,
                    y_degrees: -4.0,
                },
            ])
            .unwrap(),
            Point::new(113.4, -3.8),
        ),
        (
            "reverse",
            TransformList::new(&[
                TransformFunction::Skew {
                    x_degrees: 8.0,
                    y_degrees: -4.0,
                },
                TransformFunction::Scale { x: 0.85, y: 1.15 },
                TransformFunction::Rotate { degrees: 25.0 },
                TransformFunction::Translate {
                    x: Length::Percent(10.0),
                    y: Length::Percent(-5.0),
                },
            ])
            .unwrap(),
            Point::new(113.4, -3.8),
        ),
    ];
    for (id, expected_list, expected_origin) in cases {
        let node = node_by_id(&tree, id);
        assert_eq!(node.transform_list, Some(expected_list), "{id}");
        assert_eq!(node.transform_origin, expected_origin, "{id}");
        let expected_affine = Affine2D::translation(40.0, 30.0).after(visual_affine(
            expected_list,
            expected_origin,
            84.0,
            38.0,
        ));
        assert_affine_close(node.local_to_final, expected_affine);
        assert_eq!(
            node.border_polygon,
            ConvexPolygon::from_rect(node.local_border_box).transformed(expected_affine)
        );
        assert_eq!(
            node.content_polygon,
            ConvexPolygon::from_rect(node.local_content_box).transformed(expected_affine)
        );
        assert_eq!(node.border_box, node.border_polygon.bounds());
        assert_eq!(node.content_box, node.content_polygon.bounds());
        assert!(node.visible);
        assert_node_safe(node);

        let local_center = Point::new(
            node.local_border_box.width / 2.0,
            node.local_border_box.height / 2.0,
        );
        let mapped_center = node.local_to_final.map_point(local_center).unwrap();
        assert!(node.border_polygon.contains(mapped_center));
        let recovered = node
            .local_to_final
            .inverse()
            .unwrap()
            .map_point(mapped_center)
            .unwrap();
        assert_close(recovered.x, local_center.x);
        assert_close(recovered.y, local_center.y);

        let isolated: ViewNode<()> = view! {
            <Row id="root" class="root">
                <Panel id="target" class="shape target" />
            </Row>
        };
        let base_sheet = style! { "
            .root { width: 360px; height: 300px; }
            .shape { position: absolute; left: 40px; top: 30px; width: 84px; height: 38px; padding: 4px; border-width: 2px; background-color: #336699; }
        " };
        let isolated_sheet = StyleSheet::merge([
            base_sheet,
            StyleSheet::new(vec![class_rule(
                "target",
                Style {
                    transform: Some(Transform::List(expected_list)),
                    transform_origin: Some(TransformOrigin {
                        x: Length::Px(expected_origin.x),
                        y: Length::Px(expected_origin.y),
                    }),
                    ..Style::default()
                },
            )]),
        ]);
        let isolated_tree = compute_layout(&isolated, &isolated_sheet, target);
        let isolated_node = node_by_id(&isolated_tree, "target");
        assert_affine_close(isolated_node.local_to_final, expected_affine);
        assert_eq!(
            isolated_tree.hit_test(mapped_center),
            Some(isolated_node.id),
            "{id}"
        );
        if id != "scale" {
            let aabb_outside = find_aabb_outside(&isolated_node.border_polygon);
            assert!(!isolated_node.border_polygon.contains(aabb_outside));
            assert_ne!(isolated_tree.hit_test(aabb_outside), Some(isolated_node.id));
        }
    }
    assert_ne!(
        node_by_id(&tree, "forward").local_to_final,
        node_by_id(&tree, "reverse").local_to_final
    );

    let parent = node_by_id(&tree, "clip_parent");
    let child = node_by_id(&tree, "child");
    let parent_list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Percent(4.0),
            y: Length::Percent(-3.0),
        },
        TransformFunction::Rotate { degrees: 14.0 },
        TransformFunction::Scale { x: 1.08, y: 0.92 },
    ])
    .unwrap();
    let child_list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Percent(-8.0),
            y: Length::Percent(12.0),
        },
        TransformFunction::Scale { x: 1.25, y: 0.7 },
        TransformFunction::Rotate { degrees: -24.0 },
        TransformFunction::Skew {
            x_degrees: 12.0,
            y_degrees: -8.0,
        },
    ])
    .unwrap();
    let parent_origin = Point::new(40.0, 97.5);
    let child_origin = Point::new(94.0, 14.5);
    let expected_parent = Affine2D::translation(28.0, 24.0).after(visual_affine(
        parent_list,
        parent_origin,
        160.0,
        130.0,
    ));
    let expected_child = expected_parent
        .after(Affine2D::translation(42.0, 16.0))
        .after(visual_affine(child_list, child_origin, 94.0, 58.0));
    assert_eq!(parent.transform_origin, parent_origin);
    assert_eq!(child.transform_origin, child_origin);
    assert_affine_close(parent.local_to_final, expected_parent);
    assert_affine_close(child.local_to_final, expected_child);
    let outer_polygon =
        ConvexPolygon::from_rect(parent.local_border_box).transformed(parent.local_to_final);
    let viewport = ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 360.0, 300.0));
    let expected_clip = outer_polygon.intersection(&viewport);
    assert_polygon_close(&child.clip_polygon, &expected_clip);
    assert_eq!(child.clip_rect, child.clip_polygon.bounds());
    assert_ne!(
        &child.clip_polygon,
        &ConvexPolygon::from_rect(child.clip_rect)
    );
    let clip_rejected = find_border_inside_clip_outside(child);
    assert!(child.border_polygon.contains(clip_rejected));
    assert!(!child.clip_polygon.contains(clip_rejected));
    assert_ne!(tree.hit_test(clip_rejected), Some(child.id));
    let accepted = child
        .local_to_final
        .map_point(Point::new(47.0, 29.0))
        .unwrap();
    assert!(child.border_polygon.contains(accepted));
    assert!(child.clip_polygon.contains(accepted));
    assert_eq!(tree.hit_test(accepted), Some(child.id));
    for node in tree.nodes() {
        assert_node_safe(node);
    }
}

#[test]
fn percentage_origin_singular_combinations_are_finite_invisible_unhittable_and_emit_nothing() {
    let sheet = style! { "
        .root { width: 260px; height: 200px; }
        .normal { position: absolute; left: 18px; top: 18px; width: 96px; height: 54px; background-color: #00aa00; }
        .zero_x { position: absolute; left: 60px; top: 20px; width: 80px; height: 60px; transform-origin: 25% 50%; transform: translate(10%, 5%) scale(0, 1); background-color: #ff0000; z-index: 5; }
        .zero_matrix { position: absolute; left: 60px; top: 20px; width: 80px; height: 60px; transform-origin: 100% 100%; transform: matrix(0, 0, 0, 0, 0, 0) rotate(35deg); background-color: #ff0000; z-index: 5; }
        .skew_pair { position: absolute; left: 60px; top: 20px; width: 80px; height: 60px; transform-origin: -20% 140%; transform: skew(45deg, 45deg) scale(1.3, 0.8); background-color: #ff0000; z-index: 5; }
        .nested_singular { position: absolute; left: 15px; top: 100px; width: 100px; height: 70px; transform-origin: 100% 0%; transform: scale(0.0003, 1) scale(0.0003, 1); }
        .child_singular { position: absolute; left: 8px; top: 7px; width: 50px; height: 40px; transform-origin: 50% 100%; transform: rotate(25deg) scale(0.001, 1); background-color: #0000ff; }
    " };
    let root: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Panel id="normal" class="normal" />
            <Panel id="zero_x" class="zero_x" />
            <Panel id="zero_matrix" class="zero_matrix" />
            <Panel id="skew_pair" class="skew_pair" />
            <Column id="nested_singular" class="nested_singular"><Panel id="child_singular" class="child_singular" /></Column>
        </Row>
    };
    let target = RenderTarget::new(260, 200);
    let tree = compute_layout(&root, &sheet, target);
    let repeated = compute_layout(&root, &sheet, target);
    assert_eq!(tree, repeated);
    let normal = node_by_id(&tree, "normal");
    assert!(normal.visible);
    assert_eq!(tree.display_list().commands.len(), 1);
    for id in [
        "zero_x",
        "zero_matrix",
        "skew_pair",
        "nested_singular",
        "child_singular",
    ] {
        let node = node_by_id(&tree, id);
        assert_eq!(node.local_to_final.inverse(), None, "{id}");
        assert!(!node.visible, "{id}");
        assert_node_safe(node);
        let local_center = Point::new(
            node.local_border_box.width / 2.0,
            node.local_border_box.height / 2.0,
        );
        if let Some(point) = node.local_to_final.map_point(local_center) {
            assert_ne!(tree.hit_test(point), Some(node.id), "{id}");
        }
        assert!(tree
            .display_list()
            .commands
            .iter()
            .all(|command| match command {
                rgui_graphics_core::DrawCommand::FillRect(fill) =>
                    fill.affine != node.local_to_final,
                rgui_graphics_core::DrawCommand::StrokeRect(stroke) =>
                    stroke.affine != node.local_to_final,
            }));
    }
}
