use rgui_graphics_core::{Color, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, LayoutNode, LayoutTree, Length, Point, Selector, SelectorPart, Style,
    StyleRule, StyleSheet, Tag, Transform, TransformOrigin, ViewNode,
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
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn assert_public_geometry_is_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for value in [
            node.translate.x,
            node.translate.y,
            node.scale.x,
            node.scale.y,
            node.rotate,
            node.transform_origin.x,
            node.transform_origin.y,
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
            node.local_border_box.x,
            node.local_border_box.y,
            node.local_border_box.width,
            node.local_border_box.height,
            node.local_content_box.x,
            node.local_content_box.y,
            node.local_content_box.width,
            node.local_content_box.height,
            node.local_to_final.a,
            node.local_to_final.b,
            node.local_to_final.c,
            node.local_to_final.d,
            node.local_to_final.tx,
            node.local_to_final.ty,
        ] {
            assert!(value.is_finite(), "non-finite public geometry in {node:?}");
            if value == 0.0 {
                assert_eq!(
                    value.to_bits(),
                    0.0_f32.to_bits(),
                    "negative zero in {node:?}"
                );
            }
        }
        for rect in [node.border_box, node.content_box, node.clip_rect] {
            assert!(rect.width >= 0.0 && rect.height >= 0.0);
            assert!(rect.x + rect.width >= rect.x);
            assert!(rect.y + rect.height >= rect.y);
            assert!((rect.x + rect.width).is_finite());
            assert!((rect.y + rect.height).is_finite());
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
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
    }
}

fn assert_repeatable_queries(
    view_node: &ViewNode<()>,
    sheet: &StyleSheet,
    target: RenderTarget,
    probe_points: &[Point],
) -> LayoutTree {
    let first = compute_layout(view_node, sheet, target);
    let second = compute_layout(view_node, sheet, target);
    assert_eq!(first.target(), second.target());
    assert_eq!(first.root(), second.root());
    assert_eq!(first.nodes().len(), second.nodes().len());
    for (left, right) in first.nodes().iter().zip(second.nodes()) {
        assert_eq!(left.id, right.id);
        assert_eq!(left.parent, right.parent);
        assert_eq!(left.children, right.children);
        assert_eq!(left.source_path, right.source_path);
        assert_eq!(left.translate, right.translate);
        assert_eq!(left.scale, right.scale);
        assert_eq!(left.rotate, right.rotate);
        assert_eq!(left.transform_origin, right.transform_origin);
        assert_eq!(left.border_box, right.border_box);
        assert_eq!(left.local_border_box, right.local_border_box);
        assert_eq!(left.content_box, right.content_box);
        assert_eq!(left.local_content_box, right.local_content_box);
        assert_eq!(left.local_to_final, right.local_to_final);
        assert_eq!(left.border_polygon, right.border_polygon);
        assert_eq!(left.content_polygon, right.content_polygon);
        assert_eq!(left.clip_polygon, right.clip_polygon);
        assert_eq!(left.clip_rect, right.clip_rect);
        assert_eq!(left.visible, right.visible);
        assert_eq!(left.stacking_order, right.stacking_order);
    }
    let first_display = first.display_list();
    let second_display = second.display_list();
    assert_eq!(first_display.target, second_display.target);
    assert_eq!(first_display.clear, second_display.clear);
    assert_eq!(first_display.commands.len(), second_display.commands.len());
    for (left, right) in first_display.commands.iter().zip(&second_display.commands) {
        assert_eq!(left, right);
    }
    for point in probe_points {
        assert_eq!(first.hit_test(*point), second.hit_test(*point));
    }
    first
}

#[test]
fn non_finite_and_extreme_scale_and_origin_are_normalized_and_repeatable() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(120.0)),
                height: Some(Length::Px(80.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "target",
            Style {
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::Scale {
                    x: f32::NAN,
                    y: f32::INFINITY,
                }),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(f32::NEG_INFINITY),
                    y: Length::Px(f32::MAX),
                }),
                ..Style::default()
            },
        ),
    ]);
    let view_node = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(ViewNode::new(Tag::Panel).id("target").class_str("target"));
    let first = assert_repeatable_queries(
        &view_node,
        &sheet,
        RenderTarget::new(120, 80),
        &[
            Point::new(0.0, 0.0),
            Point::new(60.0, 40.0),
            Point::new(120.0, 80.0),
            Point::new(f32::NAN, 0.0),
        ],
    );
    assert_public_geometry_is_safe(&first);
    let target = node_by_id(&first, "target");
    assert_eq!(target.scale, Point::new(1.0, 1.0));
    assert_eq!(target.transform_origin.x, 0.0);
    assert_eq!(target.transform_origin.y, f32::MAX / 4.0);
}

#[test]
fn negative_zero_and_extreme_components_match_exact_bits_and_bounds() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(120.0)),
                height: Some(Length::Px(80.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "extreme-scale",
            Style {
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::Scale {
                    x: f32::MAX,
                    y: -f32::MAX,
                }),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(f32::MAX),
                    y: Length::Px(-f32::MAX),
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "extreme-translate",
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(10.0)),
                transform: Some(Transform::Translate {
                    x: Length::Px(f32::MAX),
                    y: Length::Px(f32::NEG_INFINITY),
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "negative-zero-scale",
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(10.0)),
                transform: Some(Transform::Scale { x: -0.0, y: -0.0 }),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(-0.0),
                    y: Length::Px(-0.0),
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "negative-zero-translate",
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(10.0)),
                transform: Some(Transform::Translate {
                    x: Length::Px(-0.0),
                    y: Length::Px(-0.0),
                }),
                ..Style::default()
            },
        ),
    ]);
    let view_node = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("extreme-scale")
                .class_str("extreme-scale"),
        )
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("extreme-translate")
                .class_str("extreme-translate"),
        )
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("negative-zero-scale")
                .class_str("negative-zero-scale"),
        )
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("negative-zero-translate")
                .class_str("negative-zero-translate"),
        );
    let tree = assert_repeatable_queries(
        &view_node,
        &sheet,
        RenderTarget::new(120, 80),
        &[Point::new(0.0, 0.0), Point::new(60.0, 40.0)],
    );
    assert_public_geometry_is_safe(&tree);

    let extreme_scale = node_by_id(&tree, "extreme-scale");
    assert_eq!(extreme_scale.scale, Point::new(1_000_000.0, -1_000_000.0));
    assert_eq!(
        extreme_scale.transform_origin,
        Point::new(f32::MAX / 4.0, -(f32::MAX / 4.0))
    );

    let extreme_translate = node_by_id(&tree, "extreme-translate");
    assert_eq!(extreme_translate.translate, Point::new(f32::MAX / 4.0, 0.0));

    let negative_zero_scale = node_by_id(&tree, "negative-zero-scale");
    for value in [
        negative_zero_scale.scale.x,
        negative_zero_scale.scale.y,
        negative_zero_scale.transform_origin.x,
        negative_zero_scale.transform_origin.y,
    ] {
        assert_eq!(value.to_bits(), 0.0_f32.to_bits());
    }

    let negative_zero_translate = node_by_id(&tree, "negative-zero-translate");
    for value in [
        negative_zero_translate.translate.x,
        negative_zero_translate.translate.y,
    ] {
        assert_eq!(value.to_bits(), 0.0_f32.to_bits());
    }
}

#[test]
fn zero_viewport_preserves_explicit_sizes_but_clips_all_geometry_repeatably() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(160.0)),
                height: Some(Length::Px(100.0)),
                background_color: Some(Color::rgb(10, 20, 30)),
                ..Style::default()
            },
        ),
        class_rule(
            "target",
            Style {
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::Scale { x: 2.0, y: 0.5 }),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(10.0),
                    y: Length::Px(10.0),
                }),
                background_color: Some(Color::rgb(200, 30, 40)),
                ..Style::default()
            },
        ),
    ]);
    let view_node = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(ViewNode::new(Tag::Panel).id("target").class_str("target"));
    let tree = assert_repeatable_queries(
        &view_node,
        &sheet,
        RenderTarget::new(0, 0),
        &[
            Point::new(0.0, 0.0),
            Point::new(1.0, 1.0),
            Point::new(f32::INFINITY, 0.0),
        ],
    );
    assert_public_geometry_is_safe(&tree);
    assert_eq!(tree.target(), RenderTarget::new(0, 0));
    assert!(tree.nodes().iter().all(|node| !node.visible));
    let root = tree.node(tree.root()).expect("root node");
    assert_eq!(root.border_box.width, 160.0);
    assert_eq!(root.border_box.height, 100.0);
    let target = node_by_id(&tree, "target");
    assert_eq!(target.clip_rect, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(target.border_box.width > 0.0);
    assert!(target.border_box.height > 0.0);
}

#[test]
fn sixteen_level_mixed_scale_translate_origin_chain_is_deterministic() {
    let static_scale_sheet = style! { "
        .scale2 { transform: scale(2); }
        .scaleneg2 { transform: scale(-2); }
        .scale0 { transform: scale(0); }
        .scalehalf { transform: scale(0.5); }
    " };
    let static_classes = ["scale2", "scaleneg2", "scale0", "scalehalf"];
    let mut rules = static_scale_sheet.rules().to_vec();
    const LEVEL_COUNT: usize = 16;
    for depth in 0..LEVEL_COUNT {
        let width = 160.0 - depth as f32 * 6.0;
        let height = 100.0 - depth as f32 * 4.0;
        let transform = match depth {
            5 => Some(Transform::Translate {
                x: Length::Px(f32::MAX),
                y: Length::Px(f32::NEG_INFINITY),
            }),
            10 => Some(Transform::Scale {
                x: f32::MAX,
                y: -f32::MAX,
            }),
            14 => Some(Transform::Scale {
                x: f32::NAN,
                y: f32::INFINITY,
            }),
            _ => None,
        };
        let transform_origin = match depth % 4 {
            0 => Some(TransformOrigin {
                x: Length::Px(f32::MAX),
                y: Length::Px(-f32::MAX),
            }),
            1 => Some(TransformOrigin {
                x: Length::Px(f32::NEG_INFINITY),
                y: Length::Px(-0.0),
            }),
            2 => Some(TransformOrigin {
                x: Length::Px(f32::INFINITY),
                y: Length::Px(f32::MAX),
            }),
            _ => Some(TransformOrigin {
                x: Length::Px(-0.0),
                y: Length::Px(-0.0),
            }),
        };
        rules.push(class_rule(
            &format!("level{depth}"),
            Style {
                width: Some(Length::Px(width.max(8.0))),
                height: Some(Length::Px(height.max(8.0))),
                transform,
                transform_origin,
                background_color: Some(Color::rgba(40 + depth as u8 * 10, 80, 120, 255)),
                ..Style::default()
            },
        ));
    }
    let sheet = StyleSheet::new(rules);
    let mut nested = ViewNode::new(Tag::Panel)
        .id("level15")
        .class_str("level15 scalehalf");
    for depth in (0..15).rev() {
        nested = ViewNode::new(Tag::Row)
            .id(format!("level{depth}"))
            .class_str(&format!(
                "level{depth} {}",
                static_classes[depth % static_classes.len()]
            ))
            .extend_child(nested);
    }
    let tree = assert_repeatable_queries(
        &nested,
        &sheet,
        RenderTarget::new(240, 160),
        &[
            Point::new(0.0, 0.0),
            Point::new(120.0, 80.0),
            Point::new(239.0, 159.0),
            Point::new(f32::INFINITY, 0.0),
            Point::new(0.0, f32::NAN),
        ],
    );
    assert_public_geometry_is_safe(&tree);
    assert_eq!(tree.nodes().len(), LEVEL_COUNT);
    assert_eq!(
        node_by_id(&tree, "level5").translate,
        Point::new(f32::MAX / 4.0, 0.0)
    );
    assert_eq!(
        node_by_id(&tree, "level10").scale,
        Point::new(1_000_000.0, -1_000_000.0)
    );
}
