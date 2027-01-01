use rgui_graphics_core::{Affine2D, Point, RenderTarget};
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

fn absolute_slot(left: f32, top: f32, transform: Transform) -> Style {
    Style {
        position: Some(Position::Absolute),
        left: Some(Inset::Px(left)),
        top: Some(Inset::Px(top)),
        width: Some(Length::Px(40.0)),
        height: Some(Length::Px(20.0)),
        transform: Some(transform),
        ..Style::default()
    }
}

#[test]
fn translate_and_scale_axis_normalization_are_shared() {
    let normalized = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(f32::INFINITY),
            y: Length::Px(f32::NAN),
        },
        TransformFunction::Translate {
            x: Length::Px(-0.0),
            y: Length::Px(-0.0),
        },
        TransformFunction::Translate {
            x: Length::Px(f32::MAX),
            y: Length::Px(f32::MIN),
        },
        TransformFunction::Scale {
            x: f32::INFINITY,
            y: f32::NAN,
        },
        TransformFunction::Scale { x: -0.0, y: -0.0 },
        TransformFunction::Scale {
            x: f32::MAX,
            y: f32::MIN,
        },
    ])
    .expect("normalized list remains valid");
    assert_eq!(
        normalized.as_slice()[0],
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(0.0)
        }
    );
    assert_eq!(
        normalized.as_slice()[2],
        TransformFunction::Translate {
            x: Length::Px(f32::MAX / 4.0),
            y: Length::Px(-f32::MAX / 4.0)
        }
    );
    assert_eq!(
        normalized.as_slice()[3],
        TransformFunction::Scale { x: 1.0, y: 1.0 }
    );
    assert_eq!(
        normalized.as_slice()[5],
        TransformFunction::Scale {
            x: 1_000_000.0,
            y: -1_000_000.0,
        }
    );
    match normalized.as_slice()[1] {
        TransformFunction::Translate {
            x: Length::Px(x),
            y: Length::Px(y),
        } => {
            assert_eq!(x.to_bits(), 0.0_f32.to_bits());
            assert_eq!(y.to_bits(), 0.0_f32.to_bits());
        }
        other => panic!("unexpected {other:?}"),
    }
    match normalized.as_slice()[4] {
        TransformFunction::Scale { x, y } => {
            assert_eq!(x.to_bits(), 0.0_f32.to_bits());
            assert_eq!(y.to_bits(), 0.0_f32.to_bits());
        }
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(Affine2D::translation(12.0, 0.0).tx, 12.0);
    assert_eq!(
        Affine2D {
            a: 2.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 0.0,
            ty: 0.0,
        }
        .inverse()
        .expect("invertible")
        .a,
        0.5
    );
}

#[test]
fn macro_axis_outputs_keep_explicit_zero_unit_identity_and_exact_affines() {
    let sheet = style! { "
        .root { width: 300px; height: 160px; }
        .tx { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: translateX(12px); }
        .ty { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: translateY(9.5px); }
        .sx { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: scaleX(2); }
        .sy { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: scaleY(-0.5); }
        .tx_zero { position: absolute; left: 70px; top: 20px; width: 40px; height: 20px; transform: translateX(0px); }
        .ty_zero { position: absolute; left: 70px; top: 20px; width: 40px; height: 20px; transform: translateY(0px); }
        .sx_zero { position: absolute; left: 130px; top: 20px; width: 40px; height: 20px; transform: scaleX(0); }
        .sy_zero { position: absolute; left: 130px; top: 20px; width: 40px; height: 20px; transform: scaleY(0); }
        .sx_one { position: absolute; left: 190px; top: 20px; width: 40px; height: 20px; transform: scaleX(1); }
        .sy_one { position: absolute; left: 190px; top: 20px; width: 40px; height: 20px; transform: scaleY(1); }
    " };
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::Translate {
            x: Length::Px(12.0),
            y: Length::Px(0.0)
        })
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::Translate {
            x: Length::Px(0.0),
            y: Length::Px(9.5)
        })
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(Transform::Scale { x: 2.0, y: 1.0 })
    );
    assert_eq!(
        sheet.rules()[4].style.transform,
        Some(Transform::Scale { x: 1.0, y: -0.5 })
    );
    assert_eq!(
        sheet.rules()[5].style.transform,
        Some(Transform::Translate {
            x: Length::Px(0.0),
            y: Length::Px(0.0)
        })
    );
    assert_eq!(
        sheet.rules()[6].style.transform,
        Some(Transform::Translate {
            x: Length::Px(0.0),
            y: Length::Px(0.0)
        })
    );
    assert_eq!(
        sheet.rules()[7].style.transform,
        Some(Transform::Scale { x: 0.0, y: 1.0 })
    );
    assert_eq!(
        sheet.rules()[8].style.transform,
        Some(Transform::Scale { x: 1.0, y: 0.0 })
    );
    assert_eq!(
        sheet.rules()[9].style.transform,
        Some(Transform::Scale { x: 1.0, y: 1.0 })
    );
    assert_eq!(
        sheet.rules()[10].style.transform,
        Some(Transform::Scale { x: 1.0, y: 1.0 })
    );

    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="tx" class="tx" /><Panel id="ty" class="ty" />
        <Panel id="sx" class="sx" /><Panel id="sy" class="sy" />
        <Panel id="tx_zero" class="tx_zero" /><Panel id="ty_zero" class="ty_zero" />
        <Panel id="sx_zero" class="sx_zero" /><Panel id="sy_zero" class="sy_zero" />
        <Panel id="sx_one" class="sx_one" /><Panel id="sy_one" class="sy_one" />
    </Row> };
    let target = RenderTarget::new(300, 160);
    let tree = compute_layout(&view_node, &sheet, target);
    assert_eq!(tree, compute_layout(&view_node, &sheet, target));

    let tx = node_by_id(&tree, "tx");
    let ty = node_by_id(&tree, "ty");
    let sx = node_by_id(&tree, "sx");
    let sy = node_by_id(&tree, "sy");
    assert_eq!(
        tx.local_to_final,
        Affine2D {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 22.0,
            ty: 20.0,
        }
    );
    assert_eq!(
        ty.local_to_final,
        Affine2D {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 10.0,
            ty: 29.5,
        }
    );
    assert_eq!(
        sx.local_to_final,
        Affine2D {
            a: 2.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 10.0,
            ty: 20.0,
        }
    );
    assert_eq!(
        sy.local_to_final,
        Affine2D {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: -0.5,
            tx: 10.0,
            ty: 20.0,
        }
    );
    assert_eq!(
        tx.local_to_final.map_point(Point::new(40.0, 20.0)),
        Some(Point::new(62.0, 40.0))
    );
    assert_eq!(
        ty.local_to_final.map_point(Point::new(40.0, 20.0)),
        Some(Point::new(50.0, 49.5))
    );
    assert_eq!(
        sx.local_to_final.map_point(Point::new(40.0, 20.0)),
        Some(Point::new(90.0, 40.0))
    );
    assert_eq!(
        sy.local_to_final.map_point(Point::new(40.0, 20.0)),
        Some(Point::new(50.0, 10.0))
    );
    for node in [tx, ty, sx, sy] {
        assert!(node.local_to_final.inverse().is_some());
        assert_node_finite(node);
    }

    for (id, expected) in [
        (
            "tx_zero",
            TransformFunction::Translate {
                x: Length::Px(0.0),
                y: Length::Px(0.0),
            },
        ),
        (
            "ty_zero",
            TransformFunction::Translate {
                x: Length::Px(0.0),
                y: Length::Px(0.0),
            },
        ),
        ("sx_zero", TransformFunction::Scale { x: 0.0, y: 1.0 }),
        ("sy_zero", TransformFunction::Scale { x: 1.0, y: 0.0 }),
        ("sx_one", TransformFunction::Scale { x: 1.0, y: 1.0 }),
        ("sy_one", TransformFunction::Scale { x: 1.0, y: 1.0 }),
    ] {
        let node = node_by_id(&tree, id);
        assert_eq!(
            node.transform_list,
            Some(TransformList::new(&[expected]).expect("explicit identity list")),
            "{id}"
        );
        assert_eq!(node.transform_list.expect("present list").len(), 1, "{id}");
        assert_node_finite(node);
    }
    for id in ["tx_zero", "ty_zero", "sx_one", "sy_one"] {
        let node = node_by_id(&tree, id);
        assert!(node.visible, "{id}");
        assert!(node.local_to_final.inverse().is_some(), "{id}");
    }
    for id in ["sx_zero", "sy_zero"] {
        let node = node_by_id(&tree, id);
        assert!(!node.visible, "{id}");
        assert_eq!(node.local_to_final.inverse(), None, "{id}");
    }
}

#[test]
fn programmatic_direct_and_list_axis_values_share_clamps_negative_zero_and_determinism() {
    let pairs = [
        (
            "tx_extreme",
            Transform::Translate {
                x: Length::Px(f32::MAX),
                y: Length::Px(-0.0),
            },
            TransformFunction::Translate {
                x: Length::Px(f32::MAX),
                y: Length::Px(-0.0),
            },
            TransformFunction::Translate {
                x: Length::Px(f32::MAX / 4.0),
                y: Length::Px(0.0),
            },
            10.0,
        ),
        (
            "tx_nonfinite",
            Transform::Translate {
                x: Length::Px(f32::INFINITY),
                y: Length::Px(f32::NAN),
            },
            TransformFunction::Translate {
                x: Length::Px(f32::INFINITY),
                y: Length::Px(f32::NAN),
            },
            TransformFunction::Translate {
                x: Length::Px(0.0),
                y: Length::Px(0.0),
            },
            80.0,
        ),
        (
            "tx_zero",
            Transform::Translate {
                x: Length::Px(-0.0),
                y: Length::Px(-0.0),
            },
            TransformFunction::Translate {
                x: Length::Px(-0.0),
                y: Length::Px(-0.0),
            },
            TransformFunction::Translate {
                x: Length::Px(0.0),
                y: Length::Px(0.0),
            },
            150.0,
        ),
        (
            "sx_extreme",
            Transform::Scale {
                x: f32::MAX,
                y: f32::MIN,
            },
            TransformFunction::Scale {
                x: f32::MAX,
                y: f32::MIN,
            },
            TransformFunction::Scale {
                x: 1_000_000.0,
                y: -1_000_000.0,
            },
            220.0,
        ),
        (
            "sx_nonfinite",
            Transform::Scale {
                x: f32::INFINITY,
                y: f32::NAN,
            },
            TransformFunction::Scale {
                x: f32::INFINITY,
                y: f32::NAN,
            },
            TransformFunction::Scale { x: 1.0, y: 1.0 },
            290.0,
        ),
        (
            "sx_zero",
            Transform::Scale { x: -0.0, y: -0.0 },
            TransformFunction::Scale { x: -0.0, y: -0.0 },
            TransformFunction::Scale { x: 0.0, y: 0.0 },
            360.0,
        ),
    ];
    let mut rules = vec![class_rule(
        "root",
        Style {
            width: Some(Length::Px(440.0)),
            height: Some(Length::Px(180.0)),
            ..Style::default()
        },
    )];
    for (index, (name, direct, function, _, left)) in pairs.iter().enumerate() {
        let top = 10.0 + index as f32 * 22.0;
        rules.push(class_rule(
            &format!("{name}_direct"),
            absolute_slot(*left, top, *direct),
        ));
        rules.push(class_rule(
            &format!("{name}_canonical"),
            absolute_slot(
                *left,
                top,
                Transform::List(TransformList::new(&[*function]).expect("canonical axis list")),
            ),
        ));
    }
    let sheet = StyleSheet::new(rules);
    let mut view_node: ViewNode<()> = ViewNode::new(rgui_lang::Tag::Row).class_str("root");
    for (name, _, _, _, _) in &pairs {
        let direct_class = format!("{name}_direct");
        let canonical_class = format!("{name}_canonical");
        view_node = view_node.extend_child(
            ViewNode::new(rgui_lang::Tag::Panel)
                .id(direct_class.clone())
                .class_str(&direct_class),
        );
        view_node = view_node.extend_child(
            ViewNode::new(rgui_lang::Tag::Panel)
                .id(canonical_class.clone())
                .class_str(&canonical_class),
        );
    }
    let target = RenderTarget::new(440, 180);
    let tree = compute_layout(&view_node, &sheet, target);
    let repeated = compute_layout(&view_node, &sheet, target);
    assert_eq!(tree, repeated);
    for node in tree.nodes() {
        assert_node_finite(node);
    }
    for (name, _, _, expected, _) in pairs {
        let direct = node_by_id(&tree, &format!("{name}_direct"));
        let canonical = node_by_id(&tree, &format!("{name}_canonical"));
        let expected_list = TransformList::new(&[expected]).expect("expected normalized axis");
        assert_eq!(direct.transform_list, Some(expected_list), "{name}");
        assert_eq!(direct.local_to_final, canonical.local_to_final, "{name}");
        assert_eq!(direct.border_polygon, canonical.border_polygon, "{name}");
        assert_eq!(direct.clip_polygon, canonical.clip_polygon, "{name}");
        assert_eq!(
            direct.local_to_final.map_point(Point::new(40.0, 20.0)),
            canonical.local_to_final.map_point(Point::new(40.0, 20.0)),
            "{name}"
        );
        assert_eq!(
            direct
                .local_to_final
                .inverse()
                .map(|inverse| inverse.map_point(Point::new(5.5, 7.5))),
            canonical
                .local_to_final
                .inverse()
                .map(|inverse| inverse.map_point(Point::new(5.5, 7.5))),
            "{name}"
        );
    }
    let extreme_translate = node_by_id(&tree, "tx_extreme_direct");
    assert_eq!(extreme_translate.translate.x, f32::MAX / 4.0);
    assert_positive_zero(extreme_translate.translate.y);
    let extreme_scale = node_by_id(&tree, "sx_extreme_direct");
    assert_eq!(extreme_scale.scale.x, 1_000_000.0);
    assert_eq!(extreme_scale.scale.y, -1_000_000.0);
    let zero_scale = node_by_id(&tree, "sx_zero_direct");
    assert_positive_zero(zero_scale.scale.x);
    assert_positive_zero(zero_scale.scale.y);
    assert!(!zero_scale.visible);
    assert_eq!(zero_scale.local_to_final.inverse(), None);
}
