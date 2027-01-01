use rgui_graphics_core::{Affine2D, Point, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    Length, Position, ScrollOffset, Selector, SelectorPart, Style, StyleRule, StyleSheet,
    Transform, TransformFunction, TransformList, TransformOrigin, ViewNode,
};

const MAX_EXTENT: f32 = f32::MAX / 4.0;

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

fn normalize_signed(value: f32) -> f32 {
    if !value.is_finite() || value == 0.0 {
        0.0
    } else {
        value.clamp(-MAX_EXTENT, MAX_EXTENT)
    }
}

fn resolve_length(value: Length, base: f32) -> f32 {
    match value {
        Length::Px(value) => normalize_signed(value),
        Length::Percent(percent) => {
            let resolved =
                f64::from(normalize_signed(base)) * f64::from(normalize_signed(percent)) / 100.0;
            if resolved.is_finite() {
                let clamped = resolved.clamp(-f64::from(MAX_EXTENT), f64::from(MAX_EXTENT)) as f32;
                if clamped == 0.0 {
                    0.0
                } else {
                    clamped
                }
            } else {
                0.0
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

fn expected_visual_affine(
    transform: Transform,
    origin: Point,
    width: f32,
    height: f32,
) -> Affine2D {
    let matrix = match transform {
        Transform::Translate { x, y } => {
            return Affine2D::translation(resolve_length(x, width), resolve_length(y, height));
        }
        Transform::Scale { x, y } => Affine2D::scaling(x, y),
        Transform::Rotate { degrees } => Affine2D::rotation_degrees(degrees),
        Transform::Skew {
            x_degrees,
            y_degrees,
        } => Affine2D::skew_degrees(x_degrees, y_degrees),
        Transform::Matrix { a, b, c, d, tx, ty } => Affine2D { a, b, c, d, tx, ty },
        Transform::List(list) => list_affine(list, width, height),
    };
    Affine2D::translation(origin.x, origin.y)
        .after(matrix)
        .after(Affine2D::translation(-origin.x, -origin.y))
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
            "{name}: expected {expected:?}, got {actual:?} in {expected:?} vs {actual:?}"
        );
    }
}

fn descendant_mask(tree: &LayoutTree, root: rgui_lang::LayoutNodeId) -> Vec<bool> {
    let mut marked = vec![false; tree.nodes().len()];
    let mut pending = vec![root];
    while let Some(id) = pending.pop() {
        let Some(node) = tree.node(id) else {
            continue;
        };
        let index = id.index();
        if index >= marked.len() || marked[index] {
            continue;
        }
        marked[index] = true;
        pending.extend(node.children.iter().copied());
    }
    marked
}

fn assert_same_layout_inputs(expected: &LayoutTree, actual: &LayoutTree) {
    assert_eq!(actual.nodes().len(), expected.nodes().len());
    for (before, after) in expected.nodes().iter().zip(actual.nodes()) {
        assert_eq!(after.id, before.id);
        assert_eq!(after.parent, before.parent);
        assert_eq!(after.children, before.children);
        assert_eq!(after.tag, before.tag);
        assert_eq!(after.source_id, before.source_id);
        assert_eq!(after.source_path, before.source_path);
        assert_eq!(after.position, before.position);
        assert_eq!(after.overflow, before.overflow);
        assert_eq!(after.overflow_x, before.overflow_x);
        assert_eq!(after.overflow_y, before.overflow_y);
        assert_eq!(after.overflow_clip_margin, before.overflow_clip_margin);
        assert_eq!(after.z_index, before.z_index);
        assert_eq!(after.relative_offset, before.relative_offset);
        assert_eq!(after.translate, before.translate);
        assert_eq!(after.scale, before.scale);
        assert_eq!(after.rotate, before.rotate);
        assert_eq!(after.skew_x_degrees, before.skew_x_degrees);
        assert_eq!(after.skew_y_degrees, before.skew_y_degrees);
        assert_eq!(after.local_border_box, before.local_border_box);
        assert_eq!(after.local_content_box, before.local_content_box);
        assert_eq!(
            actual.applied_scroll_offset(&after.source_path),
            expected.applied_scroll_offset(&before.source_path)
        );
        assert_eq!(
            actual.is_fixed_viewport_isolated(after.id),
            expected.is_fixed_viewport_isolated(before.id)
        );
    }
}

fn assert_transform_is_only_final_difference(
    baseline: &LayoutTree,
    transformed: &LayoutTree,
    frame_id: rgui_lang::LayoutNodeId,
) {
    let descendants = descendant_mask(baseline, frame_id);
    let baseline_frame = baseline.node(frame_id).unwrap().local_to_final;
    let transformed_frame = transformed.node(frame_id).unwrap().local_to_final;
    let inverse = baseline_frame.inverse().expect("invertible frame baseline");
    let own = inverse.after(transformed_frame);
    let frame_delta = baseline_frame.after(own).after(inverse);

    for (before, after) in baseline.nodes().iter().zip(transformed.nodes()) {
        if before.id == frame_id {
            assert_affine_close(after.local_to_final, transformed_frame);
        } else if descendants[before.id.index()] {
            assert_affine_close(
                after.local_to_final,
                frame_delta.after(before.local_to_final),
            );
        } else {
            assert_affine_close(after.local_to_final, before.local_to_final);
        }
    }
}

fn assert_geometry_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for value in [
            node.local_to_final.a,
            node.local_to_final.b,
            node.local_to_final.c,
            node.local_to_final.d,
            node.local_to_final.tx,
            node.local_to_final.ty,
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
            node.transform_origin.x,
            node.transform_origin.y,
        ] {
            assert!(value.is_finite());
            if value == 0.0 {
                assert_eq!(value.to_bits(), 0.0_f32.to_bits());
            }
        }
        assert!(node.border_box.width >= 0.0 && node.border_box.height >= 0.0);
        assert!(node.content_box.width >= 0.0 && node.content_box.height >= 0.0);
        assert!(node.clip_rect.width >= 0.0 && node.clip_rect.height >= 0.0);
    }
}

fn isolation_view() -> ViewNode<()> {
    view! {
        <Column class="root">
            <Column id="scroller" class="scroller">
                <Column id="frame" class="frame">
                    <Panel id="ordered_a" class="ordered_a" />
                    <Panel id="ordered_b" class="ordered_b" />
                    <Panel id="ordered_c" class="ordered_c" />
                    <Panel id="absolute" class="absolute" />
                    <Panel id="relative" class="relative" />
                    <Panel id="sticky" class="sticky" />
                    <Column id="hidden_panel" class="hidden_panel">
                        <Panel id="hidden_child" class="hidden_child" />
                    </Column>
                </Column>
                <Column id="auto_scroller" class="auto_scroller">
                    <Panel id="auto_tall" class="auto_tall" />
                </Column>
                <Panel id="outer_sticky" class="outer_sticky" />
                <Panel id="tall" class="tall" />
            </Column>
            <Panel id="fixed" class="fixed" />
        </Column>
    }
}

fn isolation_sheet() -> StyleSheet {
    style! { "
        .root { width: 360px; height: 260px; flex-direction: column; align-items: flex-start; }
        .scroller { width: 250px; height: 130px; padding: 8px; flex-shrink: 0; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .frame { width: 220px; height: 90px; margin: 6px; padding: 10px; flex-shrink: 0; position: relative; overflow: clip; flex-direction: row; align-items: flex-start; gap: 6px; }
        .ordered_a { order: 3; width: 50px; height: 30px; flex-shrink: 0; margin: 4px; background-color: #111111; }
        .ordered_b { order: 1; width: 40px; height: 35px; flex-shrink: 0; margin: 2px; background-color: #222222; }
        .ordered_c { order: 2; width: 45px; height: 25px; flex-shrink: 0; margin: 4px; background-color: #333333; }
        .absolute { position: absolute; left: 20%; top: 10%; width: 30%; height: 25%; background-color: #444444; }
        .relative { position: relative; left: 8px; top: -4px; width: 30px; height: 20px; flex-shrink: 0; background-color: #555555; }
        .sticky { position: sticky; top: 7px; width: 35px; height: 18px; flex-shrink: 0; background-color: #666666; }
        .hidden_panel { width: 70px; height: 50px; flex-shrink: 0; overflow: hidden; flex-direction: column; align-items: flex-start; }
        .hidden_child { width: 120px; height: 70px; flex-shrink: 0; }
        .auto_scroller { width: 110px; height: 55px; flex-shrink: 0; overflow: auto; flex-direction: column; align-items: flex-start; }
        .auto_tall { width: 20px; height: 160px; flex-shrink: 0; }
        .outer_sticky { position: sticky; top: 9px; width: 30px; height: 16px; flex-shrink: 0; background-color: #777777; }
        .tall { width: 20px; height: 260px; flex-shrink: 0; }
        .fixed { position: fixed; left: 260px; top: 150px; width: 60px; height: 35px; background-color: #888888; }
    " }
}

fn frame_sheet(transform: Option<Transform>, origin: Option<TransformOrigin>) -> StyleSheet {
    StyleSheet::merge([
        isolation_sheet(),
        StyleSheet::new(vec![class_rule(
            "frame",
            Style {
                transform,
                transform_origin: origin,
                ..Style::default()
            },
        )]),
    ])
}

fn assert_variants_isolated(
    view_node: &ViewNode<()>,
    sheet: &StyleSheet,
    baseline_sheet: &StyleSheet,
    requested: &std::collections::BTreeMap<Vec<usize>, ScrollOffset>,
) {
    let target = RenderTarget::new(360, 260);
    let baseline = compute_layout_with_scroll_offsets(view_node, baseline_sheet, target, requested);
    let transformed = compute_layout_with_scroll_offsets(view_node, sheet, target, requested);
    assert_same_layout_inputs(&baseline, &transformed);
    let frame_id = node_by_id(&baseline, "frame").id;
    assert_transform_is_only_final_difference(&baseline, &transformed, frame_id);
    assert_geometry_safe(&baseline);
    assert_geometry_safe(&transformed);
}

#[test]
fn percentages_and_pixels_apply_origin_once_with_single_translate_exception() {
    let sheet = style! { "
        .root { width: 420px; height: 360px; }
        .node { position: absolute; left: 0px; top: 0px; width: 80px; height: 40px; }
        .translate_zero { transform-origin: 0% 0%; transform: translate(25%, 10%); }
        .translate_br { transform-origin: 100% 100%; transform: translate(25%, 10%); }
        .translate_xy { transform-origin: 50% 50%; transform: translateX(25%) translateY(10%); }
        .scale { transform-origin: 25% 50%; transform: scale(2, 3); }
        .rotate { transform-origin: 10% 20px; transform: rotate(30deg); }
        .skew { transform-origin: -0.0% 150%; transform: skew(10deg, -4deg); }
        .matrix { transform-origin: 200% -10%; transform: matrix(1.2, 0.3, -0.2, 0.8, 10, -5); }
        .forward { transform-origin: 10% 20px; transform: translate(10%, -5%) rotate(20deg) scale(0.8, 1.25); }
        .reverse { transform-origin: 10% 20px; transform: scale(0.8, 1.25) rotate(20deg) translate(10%, -5%); }
        .percent_equiv { transform-origin: 25% 50%; transform: translate(20%, 10%) rotate(12deg); }
        .pixel_equiv { transform-origin: 20px 20px; transform: translate(16px, 4px) rotate(12deg); }
        .explicit_zero { transform-origin: 0px 0%; transform: rotate(18deg); }
        .pixel_zero { transform-origin: 0px 0px; transform: rotate(18deg); }
        .default_center { transform: rotate(18deg); }
        .explicit_center { transform-origin: 50% 50%; transform: rotate(18deg); }
        .only_origin { transform-origin: 10% 25%; }
    " };
    let root: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Panel id="translate_zero" class="node translate_zero" />
            <Panel id="translate_br" class="node translate_br" />
            <Panel id="translate_xy" class="node translate_xy" />
            <Panel id="scale" class="node scale" />
            <Panel id="rotate" class="node rotate" />
            <Panel id="skew" class="node skew" />
            <Panel id="matrix" class="node matrix" />
            <Panel id="forward" class="node forward" />
            <Panel id="reverse" class="node reverse" />
            <Panel id="percent_equiv" class="node percent_equiv" />
            <Panel id="pixel_equiv" class="node pixel_equiv" />
            <Panel id="explicit_zero" class="node explicit_zero" />
            <Panel id="pixel_zero" class="node pixel_zero" />
            <Panel id="default_center" class="node default_center" />
            <Panel id="explicit_center" class="node explicit_center" />
            <Panel id="only_origin" class="node only_origin" />
        </Row>
    };
    let target = RenderTarget::new(420, 360);
    let tree = compute_layout(&root, &sheet, target);
    let repeated = compute_layout(&root, &sheet, target);
    assert_eq!(tree, repeated);
    assert_geometry_safe(&tree);
    assert_eq!(node_by_id(&tree, "root").local_to_final, Affine2D::IDENTITY);

    let translate = Affine2D::translation(20.0, 4.0);
    for id in ["translate_zero", "translate_br", "translate_xy"] {
        assert_eq!(node_by_id(&tree, id).local_to_final, translate, "{id}");
    }
    assert_ne!(
        node_by_id(&tree, "translate_zero").transform_origin,
        node_by_id(&tree, "translate_br").transform_origin
    );
    assert_eq!(
        node_by_id(&tree, "translate_zero").transform_origin,
        Point::new(0.0, 0.0)
    );
    assert_eq!(
        node_by_id(&tree, "translate_br").transform_origin,
        Point::new(80.0, 40.0)
    );

    let cases = [
        ("scale", 20.0, 20.0, Transform::Scale { x: 2.0, y: 3.0 }),
        ("rotate", 8.0, 20.0, Transform::Rotate { degrees: 30.0 }),
        (
            "skew",
            0.0,
            60.0,
            Transform::Skew {
                x_degrees: 10.0,
                y_degrees: -4.0,
            },
        ),
        (
            "matrix",
            160.0,
            -4.0,
            Transform::Matrix {
                a: 1.2,
                b: 0.3,
                c: -0.2,
                d: 0.8,
                tx: 10.0,
                ty: -5.0,
            },
        ),
    ];
    for (id, x, y, transform) in cases {
        let node = node_by_id(&tree, id);
        assert_eq!(node.transform_origin, Point::new(x, y), "{id}");
        let expected = expected_visual_affine(transform, Point::new(x, y), 80.0, 40.0);
        assert_affine_close(node.local_to_final, expected);
    }

    let forward_list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Percent(10.0),
            y: Length::Percent(-5.0),
        },
        TransformFunction::Rotate { degrees: 20.0 },
        TransformFunction::Scale { x: 0.8, y: 1.25 },
    ])
    .unwrap();
    let reverse_list = TransformList::new(&[
        TransformFunction::Scale { x: 0.8, y: 1.25 },
        TransformFunction::Rotate { degrees: 20.0 },
        TransformFunction::Translate {
            x: Length::Percent(10.0),
            y: Length::Percent(-5.0),
        },
    ])
    .unwrap();
    let forward = node_by_id(&tree, "forward");
    let reverse = node_by_id(&tree, "reverse");
    assert_eq!(forward.transform_list, Some(forward_list));
    assert_eq!(reverse.transform_list, Some(reverse_list));
    assert_affine_close(
        forward.local_to_final,
        expected_visual_affine(
            Transform::List(forward_list),
            Point::new(8.0, 20.0),
            80.0,
            40.0,
        ),
    );
    assert_affine_close(
        reverse.local_to_final,
        expected_visual_affine(
            Transform::List(reverse_list),
            Point::new(8.0, 20.0),
            80.0,
            40.0,
        ),
    );
    assert_ne!(forward.local_to_final, reverse.local_to_final);

    let percent_equiv = node_by_id(&tree, "percent_equiv");
    let pixel_equiv = node_by_id(&tree, "pixel_equiv");
    assert_eq!(percent_equiv.transform_origin, Point::new(20.0, 20.0));
    assert_eq!(pixel_equiv.transform_origin, Point::new(20.0, 20.0));
    assert_eq!(percent_equiv.local_to_final, pixel_equiv.local_to_final);

    assert_eq!(
        node_by_id(&tree, "explicit_zero").local_to_final,
        node_by_id(&tree, "pixel_zero").local_to_final
    );
    assert_eq!(
        node_by_id(&tree, "default_center").local_to_final,
        node_by_id(&tree, "explicit_center").local_to_final
    );
    assert_eq!(
        node_by_id(&tree, "default_center").transform_origin,
        Point::new(40.0, 20.0)
    );
    assert_eq!(
        node_by_id(&tree, "explicit_center").transform_origin,
        Point::new(40.0, 20.0)
    );

    let only_origin = node_by_id(&tree, "only_origin");
    assert_eq!(only_origin.transform_list, None);
    assert_eq!(only_origin.transform_origin, Point::new(8.0, 10.0));
    assert_eq!(only_origin.local_to_final, Affine2D::IDENTITY);
    assert!(!only_origin.stacking_context);
}

#[test]
fn programmatic_single_element_list_applies_origin_once_like_scalar_transform() {
    let list = TransformList::new(&[TransformFunction::Rotate { degrees: 35.0 }]).unwrap();
    let origin = TransformOrigin {
        x: Length::Percent(25.0),
        y: Length::Px(7.0),
    };
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(300.0)),
                height: Some(Length::Px(200.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "single",
            Style {
                position: Some(Position::Absolute),
                width: Some(Length::Px(80.0)),
                height: Some(Length::Px(40.0)),
                transform: Some(Transform::Rotate { degrees: 35.0 }),
                transform_origin: Some(origin),
                ..Style::default()
            },
        ),
        class_rule(
            "list",
            Style {
                position: Some(Position::Absolute),
                width: Some(Length::Px(80.0)),
                height: Some(Length::Px(40.0)),
                transform: Some(Transform::List(list)),
                transform_origin: Some(origin),
                ..Style::default()
            },
        ),
    ]);
    let root: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="single" class="single" />
            <Panel id="list" class="list" />
        </Row>
    };
    let tree = compute_layout(&root, &sheet, RenderTarget::new(300, 200));
    let single = node_by_id(&tree, "single");
    let list_node = node_by_id(&tree, "list");
    assert_eq!(single.transform_list, Some(list));
    assert_eq!(list_node.transform_list, Some(list));
    assert_eq!(single.transform_origin, Point::new(20.0, 7.0));
    assert_eq!(list_node.transform_origin, Point::new(20.0, 7.0));
    assert_eq!(single.local_to_final, list_node.local_to_final);
    assert_eq!(
        single.local_to_final,
        expected_visual_affine(Transform::List(list), Point::new(20.0, 7.0), 80.0, 40.0,)
    );
}

#[test]
fn origin_variants_do_not_change_normal_flow_flex_positioning_or_scroll_inputs() {
    let root = isolation_view();
    let baseline = isolation_sheet();
    let target = RenderTarget::new(360, 260);
    let initial = compute_layout(&root, &baseline, target);
    let scroller_path = node_by_id(&initial, "scroller").source_path.clone();
    let auto_path = node_by_id(&initial, "auto_scroller").source_path.clone();
    let requested_plans = [
        std::collections::BTreeMap::new(),
        std::collections::BTreeMap::from([
            (scroller_path.clone(), ScrollOffset { x: 0.0, y: 40.0 }),
            (auto_path.clone(), ScrollOffset { x: 0.0, y: 28.0 }),
        ]),
        std::collections::BTreeMap::from([
            (scroller_path.clone(), ScrollOffset { x: 0.0, y: 999.0 }),
            (auto_path.clone(), ScrollOffset { x: 0.0, y: 999.0 }),
        ]),
    ];
    let list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Percent(8.0),
            y: Length::Px(-3.0),
        },
        TransformFunction::Scale { x: 1.15, y: 0.85 },
        TransformFunction::Rotate { degrees: 14.0 },
    ])
    .unwrap();
    let variants = [
        frame_sheet(Some(Transform::List(list)), None),
        frame_sheet(
            Some(Transform::List(list)),
            Some(TransformOrigin {
                x: Length::Percent(0.0),
                y: Length::Percent(0.0),
            }),
        ),
        frame_sheet(
            Some(Transform::List(list)),
            Some(TransformOrigin {
                x: Length::Percent(100.0),
                y: Length::Percent(100.0),
            }),
        ),
        frame_sheet(
            Some(Transform::List(list)),
            Some(TransformOrigin {
                x: Length::Percent(10.0),
                y: Length::Px(20.0),
            }),
        ),
        frame_sheet(
            Some(Transform::List(list)),
            Some(TransformOrigin {
                x: Length::Px(22.0),
                y: Length::Percent(-25.0),
            }),
        ),
    ];
    let no_transform_origin_only = frame_sheet(
        None,
        Some(TransformOrigin {
            x: Length::Percent(10.0),
            y: Length::Px(20.0),
        }),
    );

    for requested in &requested_plans {
        for variant in &variants {
            assert_variants_isolated(&root, variant, &variants[0], requested);
        }
        assert_variants_isolated(&root, &no_transform_origin_only, &baseline, requested);
    }

    let bare_tree = compute_layout(&root, &baseline, target);
    let origin_only_tree = compute_layout(&root, &no_transform_origin_only, target);
    let frame = node_by_id(&origin_only_tree, "frame");
    assert_eq!(frame.transform_list, None);
    assert_eq!(
        frame.stacking_context,
        node_by_id(&bare_tree, "frame").stacking_context
    );
    assert_eq!(frame.transform_origin, Point::new(22.0, 20.0));
    assert_eq!(
        frame.local_to_final,
        node_by_id(&bare_tree, "frame").local_to_final
    );
}
