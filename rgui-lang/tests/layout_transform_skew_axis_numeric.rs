use rgui_graphics_core::{Affine2D, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, Inset, LayoutNode, LayoutTree, Length, Position, Selector,
    SelectorPart, Style, StyleRule, StyleSheet, Transform, TransformFunction, TransformList,
    ViewNode,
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

fn assert_positive_zero(value: f32) {
    assert!(value.is_finite(), "expected finite value, got {value:?}");
    if value == 0.0 {
        assert_eq!(value.to_bits(), 0.0_f32.to_bits());
    }
}

fn assert_node_finite(node: &LayoutNode) {
    for value in [
        node.border_box.x,
        node.border_box.y,
        node.border_box.width,
        node.border_box.height,
        node.border_box.right(),
        node.border_box.bottom(),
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

#[test]
fn skew_axis_normalization_and_exact_affine_coefficients_are_shared() {
    let normalized = TransformList::new(&[
        TransformFunction::Skew {
            x_degrees: f32::INFINITY,
            y_degrees: f32::NEG_INFINITY,
        },
        TransformFunction::Skew {
            x_degrees: -0.0,
            y_degrees: -0.0,
        },
        TransformFunction::Skew {
            x_degrees: f32::MAX,
            y_degrees: f32::MIN,
        },
    ])
    .expect("safe normalized list");
    assert_eq!(
        normalized.as_slice()[0],
        TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: 0.0,
        }
    );
    match normalized.as_slice()[1] {
        TransformFunction::Skew {
            x_degrees,
            y_degrees,
        } => {
            assert_eq!(x_degrees.to_bits(), 0.0_f32.to_bits());
            assert_eq!(y_degrees.to_bits(), 0.0_f32.to_bits());
        }
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(
        normalized.as_slice()[2],
        TransformFunction::Skew {
            x_degrees: f32::MAX / 4.0,
            y_degrees: -f32::MAX / 4.0,
        }
    );
    assert_eq!(
        Affine2D::skew_degrees(45.0, 0.0),
        Affine2D {
            a: 1.0,
            b: 0.0,
            c: 1.0,
            d: 1.0,
            tx: 0.0,
            ty: 0.0,
        }
    );
    assert_eq!(
        Affine2D::skew_degrees(0.0, 135.0),
        Affine2D {
            a: 1.0,
            b: -1.0,
            c: 0.0,
            d: 1.0,
            tx: 0.0,
            ty: 0.0,
        }
    );
    assert_eq!(
        Affine2D::skew_degrees(-45.0, 0.0),
        Affine2D {
            a: 1.0,
            b: 0.0,
            c: -1.0,
            d: 1.0,
            tx: 0.0,
            ty: 0.0,
        }
    );
    assert_eq!(
        Affine2D::skew_degrees(225.0, 0.0),
        Affine2D::skew_degrees(45.0, 0.0)
    );
    assert_eq!(
        Affine2D::skew_degrees(405.0, 0.0),
        Affine2D::skew_degrees(45.0, 0.0)
    );
    assert_eq!(Affine2D::skew_degrees(90.0, 0.0).c, f32::MAX / 4.0);
    assert_eq!(Affine2D::skew_degrees(f32::NAN, -0.0), Affine2D::IDENTITY);
    assert_eq!(Affine2D::skew_degrees(0.0, 0.0), Affine2D::IDENTITY);
}

#[test]
fn macro_storage_angles_remain_unwrapped_and_programmatic_layout_matches_canonical_list() {
    let sheet = style! { "
        .wrapped_x { transform: skewX(225deg); }
        .wrapped_y { transform: skewY(-225deg); }
        .beyond_x { transform: skewX(405deg); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Skew {
            x_degrees: 225.0,
            y_degrees: 0.0,
        })
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::Skew {
            x_degrees: 0.0,
            y_degrees: -225.0,
        })
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::Skew {
            x_degrees: 405.0,
            y_degrees: 0.0,
        })
    );

    let direct = Transform::Skew {
        x_degrees: 225.0,
        y_degrees: -0.0,
    };
    let zero_direct = Transform::Skew {
        x_degrees: -0.0,
        y_degrees: -0.0,
    };
    let extreme_direct = Transform::Skew {
        x_degrees: f32::MAX,
        y_degrees: f32::MIN,
    };
    let canonical = TransformList::new(&[TransformFunction::Skew {
        x_degrees: 225.0,
        y_degrees: 0.0,
    }])
    .unwrap();
    let zero_canonical = TransformList::new(&[TransformFunction::Skew {
        x_degrees: 0.0,
        y_degrees: 0.0,
    }])
    .unwrap();
    let extreme_canonical = TransformList::new(&[TransformFunction::Skew {
        x_degrees: f32::MAX,
        y_degrees: f32::MIN,
    }])
    .unwrap();
    let programmatic_sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(320.0)),
                height: Some(Length::Px(160.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "direct",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Px(10.0)),
                top: Some(Inset::Px(10.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(direct),
                ..Style::default()
            },
        ),
        class_rule(
            "canonical",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Px(10.0)),
                top: Some(Inset::Px(10.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::List(canonical)),
                ..Style::default()
            },
        ),
        class_rule(
            "zero_direct",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Px(70.0)),
                top: Some(Inset::Px(10.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(zero_direct),
                ..Style::default()
            },
        ),
        class_rule(
            "zero_canonical",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Px(70.0)),
                top: Some(Inset::Px(10.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::List(zero_canonical)),
                ..Style::default()
            },
        ),
        class_rule(
            "extreme_direct",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Px(130.0)),
                top: Some(Inset::Px(10.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(extreme_direct),
                ..Style::default()
            },
        ),
        class_rule(
            "extreme_canonical",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Px(130.0)),
                top: Some(Inset::Px(10.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::List(extreme_canonical)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="direct" class="direct" /><Panel id="canonical" class="canonical" />
        <Panel id="zero_direct" class="zero_direct" /><Panel id="zero_canonical" class="zero_canonical" />
        <Panel id="extreme_direct" class="extreme_direct" /><Panel id="extreme_canonical" class="extreme_canonical" />
    </Row> };
    let target = RenderTarget::new(320, 160);
    let tree = compute_layout(&view_node, &programmatic_sheet, target);
    let repeated = compute_layout(&view_node, &programmatic_sheet, target);
    assert_eq!(tree, repeated);
    for node in tree.nodes() {
        assert_node_finite(node);
    }
    let direct_node = node_by_id(&tree, "direct");
    let canonical_node = node_by_id(&tree, "canonical");
    assert_eq!(direct_node.transform_list, Some(canonical));
    assert_eq!(direct_node.local_to_final, canonical_node.local_to_final);
    assert_eq!(direct_node.border_polygon, canonical_node.border_polygon);
    assert_eq!(
        (direct_node.skew_x_degrees, direct_node.skew_y_degrees),
        (225.0, 0.0)
    );
    assert_positive_zero(direct_node.skew_y_degrees);

    let zero_node = node_by_id(&tree, "zero_direct");
    let zero_canonical_node = node_by_id(&tree, "zero_canonical");
    assert_eq!(zero_node.transform_list, Some(zero_canonical));
    assert_eq!(zero_node.local_to_final, zero_canonical_node.local_to_final);
    assert_positive_zero(zero_node.skew_x_degrees);
    assert_positive_zero(zero_node.skew_y_degrees);

    let extreme_node = node_by_id(&tree, "extreme_direct");
    let extreme_canonical_node = node_by_id(&tree, "extreme_canonical");
    assert_eq!(extreme_node.transform_list, Some(extreme_canonical));
    assert_eq!(
        extreme_node.local_to_final,
        extreme_canonical_node.local_to_final
    );
    assert_eq!(
        (extreme_node.skew_x_degrees, extreme_node.skew_y_degrees),
        (f32::MAX / 4.0, -f32::MAX / 4.0)
    );
}

#[test]
fn ninety_degree_axis_skews_clamp_finitely_and_repeat_without_panicking() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; }
        .x { position: absolute; left: 20px; top: 20px; width: 40px; height: 30px; transform-origin: 8px 6px; transform: skewX(90deg); }
        .y { position: absolute; left: 90px; top: 20px; width: 40px; height: 30px; transform-origin: 8px 6px; transform: skewY(-90deg); }
        .both { position: absolute; left: 160px; top: 20px; width: 40px; height: 30px; transform-origin: 8px 6px; transform: skewX(90deg) skewY(-90deg); }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="x" class="x" /><Panel id="y" class="y" /><Panel id="both" class="both" />
    </Row> };
    let target = RenderTarget::new(240, 160);
    let first = compute_layout(&view_node, &sheet, target);
    let second = compute_layout(&view_node, &sheet, target);
    assert_eq!(first, second);
    for node in first.nodes() {
        assert_node_finite(node);
    }
    let x = node_by_id(&first, "x");
    let y = node_by_id(&first, "y");
    assert_eq!(
        x.transform_list,
        TransformList::new(&[TransformFunction::Skew {
            x_degrees: 90.0,
            y_degrees: 0.0,
        }])
        .ok()
    );
    assert_eq!(
        y.transform_list,
        TransformList::new(&[TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: -90.0,
        }])
        .ok()
    );
    for node in [x, y] {
        for value in [
            node.local_to_final.a,
            node.local_to_final.b,
            node.local_to_final.c,
            node.local_to_final.d,
            node.local_to_final.tx,
            node.local_to_final.ty,
        ] {
            assert!(value.is_finite());
        }
    }
    let repeated = (0..8).fold(Affine2D::IDENTITY, |accumulator, _| {
        accumulator.after(Affine2D::skew_degrees(90.0, -90.0))
    });
    assert!([
        repeated.a,
        repeated.b,
        repeated.c,
        repeated.d,
        repeated.tx,
        repeated.ty,
    ]
    .into_iter()
    .all(f32::is_finite));
}
