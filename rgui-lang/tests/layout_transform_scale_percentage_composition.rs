use std::collections::BTreeMap;

use rgui_graphics_core::{Affine2D, Point, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutNodeId,
    LayoutTree, Length, ScrollOffset, Selector, SelectorPart, Style, StyleRule, StyleSheet, Tag,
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

fn single_target_layout(sheet: &StyleSheet, class: &str) -> LayoutTree {
    let root: ViewNode<()> = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(ViewNode::new(Tag::Panel).id("target").class_str(class));
    compute_layout(&root, sheet, RenderTarget::new(420, 360))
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

fn assert_affine_close(actual: Affine2D, expected: Affine2D, context: &str) {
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
            "{context} {name}: expected {expected:?}, got {actual:?} in {expected:?} vs {actual:?}"
        );
    }
}

fn descendant_mask(tree: &LayoutTree, root: LayoutNodeId) -> Vec<bool> {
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

fn assert_same_layout_inputs(expected: &LayoutTree, actual: &LayoutTree, include_scale: bool) {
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
        if include_scale {
            assert_eq!(after.scale, before.scale);
        }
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
    frame_id: LayoutNodeId,
) {
    let descendants = descendant_mask(baseline, frame_id);
    let baseline_frame = baseline.node(frame_id).unwrap().local_to_final;
    let transformed_frame = transformed.node(frame_id).unwrap().local_to_final;
    let inverse = baseline_frame.inverse().expect("invertible frame baseline");
    let own = inverse.after(transformed_frame);
    let frame_delta = baseline_frame.after(own).after(inverse);

    for (before, after) in baseline.nodes().iter().zip(transformed.nodes()) {
        if before.id == frame_id {
            assert_affine_close(after.local_to_final, transformed_frame, "transformed frame");
        } else if descendants[before.id.index()] {
            assert_affine_close(
                after.local_to_final,
                frame_delta.after(before.local_to_final),
                "transformed descendant",
            );
        } else {
            assert_affine_close(
                after.local_to_final,
                before.local_to_final,
                "outside transformed subtree",
            );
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

#[test]
fn percentage_scales_and_lists_match_unitless_equivalents_at_origins() {
    let sheet = style! { "
        .root { width: 420px; height: 360px; }
        .node { position: absolute; left: 0px; top: 0px; width: 80px; height: 40px; padding: 4px; border-width: 2px; background-color: #336699; }
        .p_half { transform-origin: 25% 50%; transform: scale(50%); }
        .u_half { transform-origin: 25% 50%; transform: scale(0.5); }
        .p_axis_x { transform-origin: 10px 20px; transform: scaleX(50%); }
        .u_axis_x { transform-origin: 10px 20px; transform: scaleX(0.5); }
        .p_axis_y { transform-origin: 10% 20px; transform: scaleY(-100%); }
        .u_axis_y { transform-origin: 10% 20px; transform: scaleY(-1); }
        .p_both { transform-origin: 100% 100%; transform: scale(150%, -100%); }
        .u_both { transform-origin: 100% 100%; transform: scale(1.5, -1); }
        .p_mixed_a { transform-origin: -25% 150%; transform: scale(50%, 2); }
        .u_mixed_a { transform-origin: -25% 150%; transform: scale(0.5, 2); }
        .p_mixed_b { transform-origin: 100% 0%; transform: scale(2, -25%); }
        .u_mixed_b { transform-origin: 100% 0%; transform: scale(2, -0.25); }
        .p_list { transform-origin: 10% 20px; transform: translate(10%, -5%) scale(75%, 125%) rotate(20deg) skew(8deg, -4deg) matrix(1.25, 0.25, -0.2, 0.75, 3, -2); }
        .u_list { transform-origin: 10% 20px; transform: translate(10%, -5%) scale(0.75, 1.25) rotate(20deg) skew(8deg, -4deg) matrix(1.25, 0.25, -0.2, 0.75, 3, -2); }
        .list_ab { transform-origin: 10% 20px; transform: translate(10%, -5%) scale(150%) rotate(20deg); }
        .list_ba { transform-origin: 10% 20px; transform: rotate(20deg) scale(150%) translate(10%, -5%); }
        .translate_direct { transform-origin: 100% 100%; transform: translate(25%, 10%); }
    " };
    let root: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Panel id="p_half" class="node p_half" />
            <Panel id="u_half" class="node u_half" />
            <Panel id="p_axis_x" class="node p_axis_x" />
            <Panel id="u_axis_x" class="node u_axis_x" />
            <Panel id="p_axis_y" class="node p_axis_y" />
            <Panel id="u_axis_y" class="node u_axis_y" />
            <Panel id="p_both" class="node p_both" />
            <Panel id="u_both" class="node u_both" />
            <Panel id="p_mixed_a" class="node p_mixed_a" />
            <Panel id="u_mixed_a" class="node u_mixed_a" />
            <Panel id="p_mixed_b" class="node p_mixed_b" />
            <Panel id="u_mixed_b" class="node u_mixed_b" />
            <Panel id="p_list" class="node p_list" />
            <Panel id="u_list" class="node u_list" />
            <Panel id="list_ab" class="node list_ab" />
            <Panel id="list_ba" class="node list_ba" />
            <Panel id="translate_direct" class="node translate_direct" />
        </Row>
    };
    let target = RenderTarget::new(420, 360);
    let tree = compute_layout(&root, &sheet, target);
    assert_eq!(tree, compute_layout(&root, &sheet, target));
    assert_geometry_safe(&tree);
    assert_eq!(node_by_id(&tree, "root").local_to_final, Affine2D::IDENTITY);

    for (percent_id, plain_id) in [
        ("p_half", "u_half"),
        ("p_axis_x", "u_axis_x"),
        ("p_axis_y", "u_axis_y"),
        ("p_both", "u_both"),
        ("p_mixed_a", "u_mixed_a"),
        ("p_mixed_b", "u_mixed_b"),
        ("p_list", "u_list"),
    ] {
        let percent = node_by_id(&tree, percent_id);
        let plain = node_by_id(&tree, plain_id);
        assert_eq!(
            percent.transform_origin, plain.transform_origin,
            "{percent_id}"
        );
        assert_eq!(percent.transform_list, plain.transform_list, "{percent_id}");
        assert_eq!(percent.local_to_final, plain.local_to_final, "{percent_id}");
        assert_eq!(percent.border_polygon, plain.border_polygon, "{percent_id}");
        assert_eq!(
            percent.content_polygon, plain.content_polygon,
            "{percent_id}"
        );
        assert_eq!(percent.visible, plain.visible, "{percent_id}");
        assert_ne!(percent.transform_list, None, "{percent_id}");

        for class in [percent_id, plain_id] {
            let isolated = single_target_layout(&sheet, &format!("node {class}"));
            let target_node = node_by_id(&isolated, "target");
            let local_center = Point::new(
                target_node.local_border_box.width * 0.5,
                target_node.local_border_box.height * 0.5,
            );
            let center = target_node
                .local_to_final
                .map_point(local_center)
                .expect("finite scale maps center");
            let expected_hit = target_node
                .clip_polygon
                .contains(center)
                .then_some(target_node.id);
            assert_eq!(isolated.hit_test(center), expected_hit, "{class}");
        }

        let Some(list) = percent.transform_list else {
            continue;
        };
        let expected = expected_visual_affine(
            Transform::List(list),
            percent.transform_origin,
            percent.local_border_box.width,
            percent.local_border_box.height,
        );
        assert_affine_close(
            percent.local_to_final,
            expected,
            &format!("{percent_id} origin applied once"),
        );
    }

    let translate = node_by_id(&tree, "translate_direct");
    assert_eq!(translate.transform_origin, Point::new(80.0, 40.0));
    assert_eq!(translate.local_to_final, Affine2D::translation(20.0, 4.0));
    assert_ne!(
        node_by_id(&tree, "list_ab").local_to_final,
        node_by_id(&tree, "list_ba").local_to_final
    );
    assert_ne!(
        node_by_id(&tree, "list_ab").border_polygon,
        node_by_id(&tree, "list_ba").border_polygon
    );
}

#[test]
fn single_scale_and_nested_descendants_apply_origin_once_and_compose_parent_before_child() {
    let sheet = style! { "
        .root { width: 320px; height: 220px; }
        .parent { position: absolute; left: 20px; top: 10px; width: 120px; height: 80px; transform-origin: 25% 50%; transform: scale(150%); background-color: #224466; }
        .child { position: absolute; left: 10px; top: 5px; width: 40px; height: 20px; transform-origin: 100% 100%; transform: scaleX(50%); background-color: #cc3300; }
    " };
    let root: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tree = compute_layout(&root, &sheet, RenderTarget::new(320, 220));
    let parent = node_by_id(&tree, "parent");
    let child = node_by_id(&tree, "child");
    let parent_origin = Point::new(30.0, 40.0);
    let child_origin = Point::new(40.0, 20.0);
    assert_eq!(parent.transform_origin, parent_origin);
    assert_eq!(child.transform_origin, child_origin);

    let parent_own = Affine2D::translation(parent_origin.x, parent_origin.y)
        .after(Affine2D::scaling(1.5, 1.5))
        .after(Affine2D::translation(-parent_origin.x, -parent_origin.y));
    let expected_parent = Affine2D::translation(20.0, 10.0).after(parent_own);
    assert_affine_close(parent.local_to_final, expected_parent, "parent");
    let child_own = Affine2D::translation(child_origin.x, child_origin.y)
        .after(Affine2D::scaling(0.5, 1.0))
        .after(Affine2D::translation(-child_origin.x, -child_origin.y));
    let expected_child = expected_parent
        .after(Affine2D::translation(10.0, 5.0))
        .after(child_own);
    assert_affine_close(child.local_to_final, expected_child, "child");
    assert_eq!(
        child.border_polygon,
        rgui_graphics_core::ConvexPolygon::from_rect(child.local_border_box)
            .transformed(child.local_to_final)
    );
    assert_eq!(
        child.content_polygon,
        rgui_graphics_core::ConvexPolygon::from_rect(child.local_content_box)
            .transformed(child.local_to_final)
    );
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

#[test]
fn percent_unitless_and_removed_scales_keep_solver_positioning_scroll_and_sticky_inputs_isolated() {
    let root = isolation_view();
    let baseline_sheet = isolation_sheet();
    let percent_sheet = StyleSheet::merge([
        baseline_sheet.clone(),
        style! { "
            .frame { transform-origin: 10% 20px; transform: translate(8%, -3%) scale(150%) rotate(14deg); }
        " },
    ]);
    let unitless_sheet = StyleSheet::merge([
        baseline_sheet.clone(),
        style! { "
            .frame { transform-origin: 10% 20px; transform: translate(8%, -3%) scale(1.5) rotate(14deg); }
        " },
    ]);
    let explicit_list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Percent(8.0),
            y: Length::Percent(-3.0),
        },
        TransformFunction::Scale { x: 1.5, y: 1.5 },
        TransformFunction::Rotate { degrees: 14.0 },
    ])
    .unwrap();
    let explicit_sheet = frame_sheet(
        Some(Transform::List(explicit_list)),
        Some(TransformOrigin {
            x: Length::Percent(10.0),
            y: Length::Px(20.0),
        }),
    );
    let target = RenderTarget::new(360, 260);
    let initial = compute_layout(&root, &baseline_sheet, target);
    let scroller_path = node_by_id(&initial, "scroller").source_path.clone();
    let auto_path = node_by_id(&initial, "auto_scroller").source_path.clone();
    let requested_plans = [
        BTreeMap::new(),
        BTreeMap::from([
            (scroller_path.clone(), ScrollOffset { x: 0.0, y: 40.0 }),
            (auto_path.clone(), ScrollOffset { x: 0.0, y: 28.0 }),
        ]),
        BTreeMap::from([
            (scroller_path.clone(), ScrollOffset { x: 0.0, y: 999.0 }),
            (auto_path.clone(), ScrollOffset { x: 0.0, y: 999.0 }),
        ]),
    ];

    for requested in &requested_plans {
        let baseline =
            compute_layout_with_scroll_offsets(&root, &baseline_sheet, target, requested);
        let percent = compute_layout_with_scroll_offsets(&root, &percent_sheet, target, requested);
        let unitless =
            compute_layout_with_scroll_offsets(&root, &unitless_sheet, target, requested);
        let explicit =
            compute_layout_with_scroll_offsets(&root, &explicit_sheet, target, requested);
        assert_same_layout_inputs(&baseline, &percent, false);
        assert_same_layout_inputs(&percent, &unitless, true);
        assert_same_layout_inputs(&unitless, &explicit, true);
        let frame_id = node_by_id(&baseline, "frame").id;
        assert_transform_is_only_final_difference(&baseline, &percent, frame_id);
        assert_geometry_safe(&baseline);
        assert_geometry_safe(&percent);
        assert_geometry_safe(&unitless);
        assert_geometry_safe(&explicit);
        assert_eq!(
            node_by_id(&percent, "frame").transform_origin,
            Point::new(22.0, 20.0)
        );
        assert_eq!(
            node_by_id(&percent, "frame").transform_list,
            node_by_id(&unitless, "frame").transform_list
        );
        assert_eq!(
            node_by_id(&percent, "frame").local_to_final,
            node_by_id(&unitless, "frame").local_to_final
        );
    }
}
