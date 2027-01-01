use rgui_lang::Length;
use std::collections::BTreeMap;

use rgui_graphics_core::{Affine2D, Clip, ConvexPolygon, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    ScrollOffset, Selector, SelectorPart, Style, StyleRule, StyleSheet, Transform,
    TransformFunction, TransformList, TransformOrigin, ViewNode, ZIndex,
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

fn node_clip(node: &LayoutNode) -> Option<Clip> {
    Some(Clip::from_polygon(
        node.clip_rect,
        node.clip_polygon.clone(),
    ))
}

fn command_matches_node(command: &DrawCommand, node: &LayoutNode) -> bool {
    let clip = node_clip(node);
    match command {
        DrawCommand::FillRect(fill) => {
            fill.rect == node.local_border_box
                && fill.affine == node.local_to_final
                && fill.clip == clip
        }
        DrawCommand::StrokeRect(stroke) => {
            stroke.rect == node.local_border_box
                && stroke.affine == node.local_to_final
                && stroke.clip == clip
        }
    }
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

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3
            && (actual.y - expected.y).abs() <= 1e-3
            && (actual.width - expected.width).abs() <= 1e-3
            && (actual.height - expected.height).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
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
        assert!(
            (actual - expected).abs() <= 1e-3,
            "{name}: expected {expected:?}, got {actual:?} in {expected:?} vs {actual:?}"
        );
    }
}

fn assert_polygon_close(actual: &ConvexPolygon, expected: &ConvexPolygon) {
    assert_eq!(actual.vertices().len(), expected.vertices().len());
    assert!((actual.area() - expected.area()).abs() <= 1e-1);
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

fn assert_geometry_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for value in [
            node.relative_offset.x,
            node.relative_offset.y,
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
            node.content_box.right(),
            node.content_box.bottom(),
            node.clip_rect.x,
            node.clip_rect.y,
            node.clip_rect.width,
            node.clip_rect.height,
            node.clip_rect.right(),
            node.clip_rect.bottom(),
            node.local_to_final.a,
            node.local_to_final.b,
            node.local_to_final.c,
            node.local_to_final.d,
            node.local_to_final.tx,
            node.local_to_final.ty,
        ] {
            assert!(value.is_finite(), "non-finite geometry value {value:?}");
        }
        for point in node
            .border_polygon
            .vertices()
            .iter()
            .chain(node.content_polygon.vertices())
            .chain(node.clip_polygon.vertices())
        {
            assert!(point.is_finite(), "non-finite polygon vertex {point:?}");
        }
        assert!(node.border_box.width >= 0.0 && node.border_box.height >= 0.0);
        assert!(node.content_box.width >= 0.0 && node.content_box.height >= 0.0);
        assert!(node.clip_rect.width >= 0.0 && node.clip_rect.height >= 0.0);
    }
}

fn matrix(a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32) -> TransformFunction {
    TransformFunction::Matrix { a, b, c, d, tx, ty }
}

#[test]
fn explicit_matrix_variants_establish_context_and_containing_blocks() {
    let unit_matrix = Transform::Matrix {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };
    let zero_matrix = Transform::Matrix {
        a: 0.0,
        b: 0.0,
        c: 0.0,
        d: 0.0,
        tx: 0.0,
        ty: 0.0,
    };
    let unit_list = Transform::List(
        TransformList::new(&[
            matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
            TransformFunction::Translate {
                x: Length::Px(0.0),
                y: Length::Px(0.0),
            },
            TransformFunction::Rotate { degrees: 0.0 },
        ])
        .unwrap(),
    );
    let zero_list = Transform::List(
        TransformList::new(&[
            TransformFunction::Translate {
                x: Length::Px(4.0),
                y: Length::Px(5.0),
            },
            matrix(0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        ])
        .unwrap(),
    );
    let cases = [
        (unit_matrix, false),
        (zero_matrix, true),
        (unit_list, false),
        (zero_list, true),
    ];
    let base = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .anchor { width: 200px; height: 120px; padding: 10px; flex-shrink: 0; }
        .target { position: absolute; left: 10%; top: 20%; width: 50%; height: 25%; }
        .fixed_target { position: fixed; left: 10%; top: 20%; width: 50%; height: 25%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="anchor" class="anchor">
                <Panel id="absolute" class="target" />
                <Panel id="fixed" class="fixed_target" />
            </Column>
        </Row>
    };

    for (transform, is_singular) in cases {
        let sheet = StyleSheet::merge([
            base.clone(),
            StyleSheet::new(vec![class_rule(
                "anchor",
                Style {
                    transform: Some(transform),
                    ..Style::default()
                },
            )]),
        ]);
        let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
        let anchor = node_by_id(&tree, "anchor");
        let absolute = node_by_id(&tree, "absolute");
        let fixed = node_by_id(&tree, "fixed");

        assert!(anchor.transform_list.is_some());
        assert!(anchor.stacking_context);
        assert!(!tree.is_fixed_viewport_isolated(fixed.id));
        assert_rect(
            anchor.local_content_box,
            Rect::new(10.0, 10.0, 180.0, 100.0),
        );
        assert_rect(absolute.local_border_box, Rect::new(0.0, 0.0, 90.0, 25.0));
        assert_rect(fixed.local_border_box, Rect::new(0.0, 0.0, 90.0, 25.0));

        if is_singular {
            assert!(anchor.local_to_final.inverse().is_none());
            assert!(absolute.local_to_final.inverse().is_none());
            assert!(fixed.local_to_final.inverse().is_none());
            assert!(!anchor.visible && !absolute.visible && !fixed.visible);
        } else {
            assert_eq!(anchor.local_to_final, Affine2D::IDENTITY);
            assert_eq!(absolute.local_to_final, Affine2D::translation(28.0, 30.0));
            assert_eq!(fixed.local_to_final, Affine2D::translation(28.0, 30.0));
            assert_rect(absolute.border_box, Rect::new(28.0, 30.0, 90.0, 25.0));
            assert_rect(fixed.border_box, Rect::new(28.0, 30.0, 90.0, 25.0));
        }
        assert_geometry_safe(&tree);
    }
}

#[test]
fn transform_origin_only_does_not_establish_context_or_containing_blocks() {
    let sheet = StyleSheet::merge([
        style! { "
            .root { width: 320px; height: 200px; align-items: flex-start; }
            .anchor { width: 200px; height: 120px; padding: 10px; flex-shrink: 0; }
            .fixed_target { position: fixed; left: 10%; top: 20%; width: 50%; height: 25%; }
        " },
        StyleSheet::new(vec![class_rule(
            "anchor",
            Style {
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(7.0),
                    y: Length::Px(11.0),
                }),
                ..Style::default()
            },
        )]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Column id="anchor" class="anchor"><Panel id="fixed" class="fixed_target" /></Column></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let anchor = node_by_id(&tree, "anchor");
    let fixed = node_by_id(&tree, "fixed");

    assert_eq!(anchor.transform_list, None);
    assert!(!anchor.stacking_context);
    assert!(tree.is_fixed_viewport_isolated(fixed.id));
    assert_eq!(fixed.transform_list, None);
    assert_eq!(fixed.local_to_final, Affine2D::translation(32.0, 40.0));
    assert_rect(fixed.border_box, Rect::new(32.0, 40.0, 160.0, 50.0));
    assert_geometry_safe(&tree);
}

#[test]
fn mixed_matrix_ancestor_uses_unscaled_content_box_and_clips_after_composition() {
    let list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(10.0),
            y: Length::Px(0.0),
        },
        matrix(1.0, 0.5, -0.25, 1.0, 12.0, -4.0),
        TransformFunction::Rotate { degrees: 30.0 },
    ])
    .unwrap();
    let sheet = StyleSheet::merge([
        style! { "
            .root { width: 360px; height: 260px; align-items: flex-start; }
            .anchor { width: 200px; height: 120px; margin: 20px; padding: 10px; flex-shrink: 0; position: relative; overflow: clip; }
            .target { position: absolute; left: 10%; top: 20%; width: 50%; height: 25%; }
            .fixed_target { position: fixed; left: 10%; top: 20%; width: 50%; height: 25%; }
        " },
        StyleSheet::new(vec![class_rule(
            "anchor",
            Style {
                transform: Some(Transform::List(list)),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(10.0),
                    y: Length::Px(20.0),
                }),
                ..Style::default()
            },
        )]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="anchor" class="anchor">
                <Panel id="absolute" class="target" />
                <Panel id="fixed" class="fixed_target" />
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(360, 260));
    let anchor = node_by_id(&tree, "anchor");
    let absolute = node_by_id(&tree, "absolute");
    let fixed = node_by_id(&tree, "fixed");
    let viewport = ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 360.0, 260.0));

    let own = own_affine(list, Point::new(10.0, 20.0));
    let expected_anchor = Affine2D::translation(20.0, 20.0).after(own);
    let expected_target = expected_anchor.after(Affine2D::translation(28.0, 30.0));
    let expected_clip = ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 200.0, 120.0))
        .transformed(expected_anchor)
        .intersection(&viewport);

    assert_eq!(anchor.transform_list, Some(list));
    assert!(anchor.stacking_context);
    assert!(!tree.is_fixed_viewport_isolated(fixed.id));
    assert_rect(
        anchor.local_content_box,
        Rect::new(10.0, 10.0, 180.0, 100.0),
    );
    assert_rect(absolute.local_border_box, Rect::new(0.0, 0.0, 90.0, 25.0));
    assert_rect(fixed.local_border_box, Rect::new(0.0, 0.0, 90.0, 25.0));
    assert_affine_close(anchor.local_to_final, expected_anchor);
    for target in [absolute, fixed] {
        assert_affine_close(target.local_to_final, expected_target);
        assert_eq!(
            target.border_polygon,
            ConvexPolygon::from_rect(target.local_border_box).transformed(target.local_to_final)
        );
        assert_polygon_close(&target.clip_polygon, &expected_clip);
    }
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_without_effective_matrix_ancestor_resets_scroll_displacement_and_clip() {
    let base = style! { "
        .root { width: 300px; height: 200px; flex-direction: column; align-items: flex-start; }
        .scroller { width: 180px; height: 80px; padding: 10px; flex-shrink: 0; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .clip_anchor { width: 100px; height: 50px; flex-shrink: 0; overflow: clip; position: relative; }
        .fixed_target { position: fixed; left: 150px; top: 60px; width: 80px; height: 40px; background-color: #00ff00; }
        .tall { width: 20px; height: 200px; flex-shrink: 0; }
    " };
    let origin_only = StyleSheet::merge([
        base.clone(),
        StyleSheet::new(vec![class_rule(
            "clip_anchor",
            Style {
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(9.0),
                    y: Length::Px(13.0),
                }),
                ..Style::default()
            },
        )]),
    ]);
    let identity_matrix = Transform::Matrix {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };
    let identity_list = Transform::List(
        TransformList::new(&[
            TransformFunction::Translate {
                x: Length::Px(0.0),
                y: Length::Px(0.0),
            },
            matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
            TransformFunction::Rotate { degrees: 0.0 },
        ])
        .unwrap(),
    );
    let transformed_sheets = [identity_matrix, identity_list].map(|transform| {
        StyleSheet::merge([
            base.clone(),
            StyleSheet::new(vec![class_rule(
                "clip_anchor",
                Style {
                    transform: Some(transform),
                    ..Style::default()
                },
            )]),
        ])
    });
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="scroller" class="scroller">
                <Column id="clip_anchor" class="clip_anchor"><Panel id="fixed" class="fixed_target" /></Column>
                <Panel id="tall" class="tall" />
            </Column>
        </Column>
    };
    let target = RenderTarget::new(300, 200);
    let initial = compute_layout(&view_node, &base, target);
    let scroller_path = node_by_id(&initial, "scroller").source_path.clone();
    let requested = BTreeMap::from([(scroller_path.clone(), ScrollOffset { x: 0.0, y: 30.0 })]);
    let base_tree = compute_layout_with_scroll_offsets(&view_node, &base, target, &requested);
    let origin_tree =
        compute_layout_with_scroll_offsets(&view_node, &origin_only, target, &requested);
    let transformed_trees = transformed_sheets
        .map(|sheet| compute_layout_with_scroll_offsets(&view_node, &sheet, target, &requested));

    for tree in [&base_tree, &origin_tree]
        .into_iter()
        .chain(transformed_trees.iter())
    {
        assert_eq!(
            tree.applied_scroll_offset(&scroller_path).unwrap(),
            ScrollOffset { x: 0.0, y: 30.0 }
        );
    }

    for tree in [&base_tree, &origin_tree] {
        let fixed = node_by_id(tree, "fixed");
        assert!(tree.is_fixed_viewport_isolated(fixed.id));
        assert_eq!(fixed.local_to_final, Affine2D::translation(150.0, 60.0));
        assert_rect(fixed.border_box, Rect::new(150.0, 60.0, 80.0, 40.0));
        assert_rect(fixed.clip_rect, Rect::new(0.0, 0.0, 300.0, 200.0));
        assert!(fixed.visible);
        assert!(tree
            .display_list()
            .commands
            .iter()
            .any(|command| command_matches_node(command, fixed)));
    }

    for tree in &transformed_trees {
        let fixed = node_by_id(tree, "fixed");
        assert!(!tree.is_fixed_viewport_isolated(fixed.id));
        assert_ne!(fixed.local_to_final, Affine2D::translation(150.0, 60.0));
        assert_ne!(fixed.clip_rect, Rect::new(0.0, 0.0, 300.0, 200.0));
        assert!(!fixed.visible);
        assert!(!tree
            .display_list()
            .commands
            .iter()
            .any(|command| command_matches_node(command, fixed)));
    }
    assert_geometry_safe(&base_tree);
    assert_geometry_safe(&origin_tree);
    for tree in &transformed_trees {
        assert_geometry_safe(tree);
    }
}

#[test]
fn internal_z_index_does_not_escape_atomic_matrix_context_and_display_hit_agree() {
    let base = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .outside_neg { position: absolute; left: 10px; top: 10px; width: 100px; height: 80px; z-index: -1; background-color: #111111; }
        .ctx { position: relative; left: 20px; top: 20px; width: 100px; height: 80px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; }
        .ctx_neg { position: absolute; left: 10px; top: 10px; width: 70px; height: 40px; z-index: -2; background-color: #ff0000; }
        .ctx_normal { position: absolute; left: 15px; top: 15px; width: 70px; height: 40px; background-color: #00ff00; }
        .ctx_pos { position: absolute; left: 20px; top: 20px; width: 70px; height: 40px; z-index: 10; background-color: #0000ff; }
        .outside_pos { position: absolute; left: 20px; top: 45px; width: 100px; height: 35px; z-index: 3; background-color: #00ffff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="outside_neg" class="outside_neg" />
            <Column id="ctx" class="ctx">
                <Panel id="ctx_neg" class="ctx_neg" />
                <Panel id="ctx_normal" class="ctx_normal" />
                <Panel id="ctx_pos" class="ctx_pos" />
            </Column>
            <Panel id="outside_pos" class="outside_pos" />
        </Row>
    };
    let cases = [
        (
            Transform::Matrix {
                a: 1.0,
                b: 0.0,
                c: 0.0,
                d: 1.0,
                tx: 0.0,
                ty: 0.0,
            },
            false,
        ),
        (
            Transform::List(
                TransformList::new(&[
                    TransformFunction::Translate {
                        x: Length::Px(0.0),
                        y: Length::Px(0.0),
                    },
                    matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
                    TransformFunction::Rotate { degrees: 0.0 },
                ])
                .unwrap(),
            ),
            false,
        ),
        (
            Transform::List(
                TransformList::new(&[
                    matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
                    TransformFunction::Rotate { degrees: 0.0 },
                ])
                .unwrap(),
            ),
            false,
        ),
        (
            Transform::Matrix {
                a: 0.0,
                b: 0.0,
                c: 0.0,
                d: 0.0,
                tx: 0.0,
                ty: 0.0,
            },
            true,
        ),
        (
            Transform::List(
                TransformList::new(&[
                    matrix(0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
                    TransformFunction::Translate {
                        x: Length::Px(0.0),
                        y: Length::Px(0.0),
                    },
                ])
                .unwrap(),
            ),
            true,
        ),
    ];

    for (transform, is_singular) in cases {
        let sheet = StyleSheet::merge([
            base.clone(),
            StyleSheet::new(vec![class_rule(
                "ctx",
                Style {
                    transform: Some(transform),
                    ..Style::default()
                },
            )]),
        ]);
        let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
        let ctx = node_by_id(&tree, "ctx");
        let ctx_neg = node_by_id(&tree, "ctx_neg");
        let ctx_normal = node_by_id(&tree, "ctx_normal");
        let ctx_pos = node_by_id(&tree, "ctx_pos");
        let outside_neg = node_by_id(&tree, "outside_neg");
        let outside_pos = node_by_id(&tree, "outside_pos");

        assert_eq!(ctx.z_index, ZIndex::Auto);
        assert!(ctx.stacking_context);
        assert!(outside_neg.stacking_order < ctx.stacking_order);
        assert!(ctx.stacking_order < ctx_neg.stacking_order);
        assert!(ctx_neg.stacking_order < ctx_normal.stacking_order);
        assert!(ctx_normal.stacking_order < ctx_pos.stacking_order);
        assert!(ctx_pos.stacking_order < outside_pos.stacking_order);

        let commands = tree.display_list().commands;
        let fills: Vec<_> = commands
            .iter()
            .filter(|command| matches!(command, DrawCommand::FillRect(_)))
            .collect();
        if is_singular {
            let expected = [outside_neg, outside_pos];
            assert_eq!(fills.len(), expected.len());
            assert!(expected
                .iter()
                .zip(fills.iter())
                .all(|(node, command)| command_matches_node(command, node)));
            for point in [
                Point::new(32.0, 32.0),
                Point::new(36.0, 36.0),
                Point::new(105.0, 42.0),
            ] {
                assert_eq!(tree.hit_test(point), Some(outside_neg.id));
            }
            assert_eq!(tree.hit_test(Point::new(65.0, 50.0)), Some(outside_pos.id));
            for hidden in [ctx, ctx_neg, ctx_normal, ctx_pos] {
                assert!(!hidden.visible);
            }
        } else {
            let expected = [outside_neg, ctx_neg, ctx_normal, ctx_pos, outside_pos];
            assert_eq!(fills.len(), expected.len());
            assert!(expected
                .iter()
                .zip(fills.iter())
                .all(|(node, command)| command_matches_node(command, node)));
            assert_eq!(tree.hit_test(Point::new(32.0, 32.0)), Some(ctx_neg.id));
            assert_eq!(tree.hit_test(Point::new(36.0, 36.0)), Some(ctx_normal.id));
            assert_eq!(tree.hit_test(Point::new(105.0, 42.0)), Some(ctx_pos.id));
            assert_eq!(tree.hit_test(Point::new(65.0, 50.0)), Some(outside_pos.id));
        }
        assert_geometry_safe(&tree);
    }
}
