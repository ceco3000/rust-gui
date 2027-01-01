use rgui_lang::Length;
use std::collections::BTreeMap;

use rgui_graphics_core::{Affine2D, Point, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutNodeId,
    LayoutTree, ScrollOffset, Selector, SelectorPart, Style, StyleRule, StyleSheet, Transform,
    TransformFunction, TransformList, TransformOrigin, ViewNode,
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
            (actual - expected).abs() <= 1e-2,
            "{name}: expected {expected:?}, got {actual:?} in {expected:?} vs {actual:?}"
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

fn assert_same_layout_inputs(expected: &LayoutTree, actual: &LayoutTree) {
    assert_eq!(actual.root(), expected.root());
    assert_eq!(actual.target(), expected.target());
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
            node.relative_offset.x,
            node.relative_offset.y,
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
        ] {
            assert!(value.is_finite());
        }
        assert!(node.border_box.width >= 0.0 && node.border_box.height >= 0.0);
        assert!(node.content_box.width >= 0.0 && node.content_box.height >= 0.0);
        assert!(node.clip_rect.width >= 0.0 && node.clip_rect.height >= 0.0);
    }
}

fn view_node() -> ViewNode<()> {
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

fn base_sheet() -> StyleSheet {
    style! { "
        .root { width: 360px; height: 260px; flex-direction: column; align-items: flex-start; }
        .scroller { width: 250px; height: 130px; padding: 8px; flex-shrink: 0; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .frame { width: 220px; height: 90px; margin: 6px; padding: 10px; flex-shrink: 0; position: relative; overflow: clip; flex-direction: row; align-items: flex-start; gap: 6px; }
        .ordered_a { order: 3; width: 50px; height: 30px; flex-shrink: 0; margin: 4px; background-color: #111111; }
        .ordered_b { order: 1; width: 40px; height: 35px; flex-shrink: 0; margin: 2px; background-color: #222222; }
        .ordered_c { order: 2; width: 45px; height: 25px; flex-shrink: 0; background-color: #333333; }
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
        base_sheet(),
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

fn scroll_plans(
    view_node: &ViewNode<()>,
    baseline: &StyleSheet,
) -> Vec<BTreeMap<Vec<usize>, ScrollOffset>> {
    let initial = compute_layout(view_node, baseline, RenderTarget::new(360, 260));
    let scroller_path = node_by_id(&initial, "scroller").source_path.clone();
    let auto_path = node_by_id(&initial, "auto_scroller").source_path.clone();
    vec![
        BTreeMap::new(),
        BTreeMap::from([
            (scroller_path.clone(), ScrollOffset { x: 0.0, y: 40.0 }),
            (auto_path.clone(), ScrollOffset { x: 0.0, y: 28.0 }),
        ]),
        BTreeMap::from([
            (scroller_path, ScrollOffset { x: 0.0, y: 999.0 }),
            (auto_path, ScrollOffset { x: 0.0, y: 999.0 }),
        ]),
    ]
}

fn assert_variants_isolated(
    sheet: &StyleSheet,
    baseline_sheet: &StyleSheet,
    requested: &BTreeMap<Vec<usize>, ScrollOffset>,
) {
    let view_node = view_node();
    let target = RenderTarget::new(360, 260);
    let baseline =
        compute_layout_with_scroll_offsets(&view_node, baseline_sheet, target, requested);
    let transformed = compute_layout_with_scroll_offsets(&view_node, sheet, target, requested);
    assert_same_layout_inputs(&baseline, &transformed);
    let frame_id = node_by_id(&baseline, "frame").id;
    assert_transform_is_only_final_difference(&baseline, &transformed, frame_id);
    assert_geometry_safe(&baseline);
    assert_geometry_safe(&transformed);
}

fn transform_function_matrix(
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    tx: f32,
    ty: f32,
) -> TransformFunction {
    TransformFunction::Matrix { a, b, c, d, tx, ty }
}

#[test]
fn matrix_variants_order_unit_and_origin_only_change_final_visual_affine() {
    let identity = Transform::Matrix {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };
    let moved = Transform::Matrix {
        a: 1.2,
        b: 0.2,
        c: -0.15,
        d: 0.9,
        tx: 12.0,
        ty: -7.0,
    };
    let list_a = Transform::List(
        TransformList::new(&[
            TransformFunction::Translate {
                x: Length::Px(12.0),
                y: Length::Px(-7.0),
            },
            transform_function_matrix(1.25, 0.1, -0.2, 0.8, 3.0, 4.0),
            TransformFunction::Rotate { degrees: 25.0 },
        ])
        .unwrap(),
    );
    let list_b = Transform::List(
        TransformList::new(&[
            TransformFunction::Rotate { degrees: 25.0 },
            transform_function_matrix(1.25, 0.1, -0.2, 0.8, 3.0, 4.0),
            TransformFunction::Translate {
                x: Length::Px(12.0),
                y: Length::Px(-7.0),
            },
        ])
        .unwrap(),
    );
    let baseline = base_sheet();
    let identity_sheet = frame_sheet(Some(identity), None);
    let moved_sheet = frame_sheet(Some(moved), None);
    let list_a_sheet = frame_sheet(Some(list_a), None);
    let list_b_sheet = frame_sheet(Some(list_b), None);
    let reorigin_sheet = frame_sheet(
        Some(moved),
        Some(TransformOrigin {
            x: Length::Px(17.0),
            y: Length::Px(9.0),
        }),
    );
    let relist_origin_sheet = frame_sheet(
        Some(list_a),
        Some(TransformOrigin {
            x: Length::Px(23.0),
            y: Length::Px(11.0),
        }),
    );

    let view_node = view_node();
    let plans = scroll_plans(&view_node, &baseline);
    for requested in &plans {
        for sheet in [
            &identity_sheet,
            &moved_sheet,
            &list_a_sheet,
            &list_b_sheet,
            &reorigin_sheet,
            &relist_origin_sheet,
        ] {
            assert_variants_isolated(sheet, &baseline, requested);
        }
    }

    let target = RenderTarget::new(360, 260);
    let base_tree = compute_layout(&view_node, &baseline, target);
    let identity_tree = compute_layout(&view_node, &identity_sheet, target);
    let moved_tree = compute_layout(&view_node, &moved_sheet, target);
    let list_a_tree = compute_layout(&view_node, &list_a_sheet, target);
    let list_b_tree = compute_layout(&view_node, &list_b_sheet, target);
    let reorigin_tree = compute_layout(&view_node, &reorigin_sheet, target);
    let relist_origin_tree = compute_layout(&view_node, &relist_origin_sheet, target);

    assert_eq!(node_by_id(&base_tree, "frame").transform_list, None);
    assert_eq!(
        node_by_id(&identity_tree, "frame").transform_list,
        Some(
            TransformList::new(&[transform_function_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0)]).unwrap()
        )
    );
    assert_eq!(
        node_by_id(&moved_tree, "frame").transform_list,
        Some(
            TransformList::new(&[transform_function_matrix(1.2, 0.2, -0.15, 0.9, 12.0, -7.0)])
                .unwrap()
        )
    );
    assert_eq!(
        node_by_id(&list_a_tree, "frame").transform_list,
        match list_a {
            Transform::List(list) => Some(list),
            _ => None,
        }
    );
    assert_eq!(
        node_by_id(&list_b_tree, "frame").transform_list,
        match list_b {
            Transform::List(list) => Some(list),
            _ => None,
        }
    );
    assert_eq!(
        node_by_id(&reorigin_tree, "frame").transform_origin,
        Point::new(17.0, 9.0)
    );
    assert_eq!(
        node_by_id(&relist_origin_tree, "frame").transform_origin,
        Point::new(23.0, 11.0)
    );

    let base_frame = node_by_id(&base_tree, "frame").local_to_final;
    assert_eq!(
        node_by_id(&identity_tree, "frame").local_to_final,
        base_frame
    );
    assert_ne!(node_by_id(&moved_tree, "frame").local_to_final, base_frame);
    assert_ne!(
        node_by_id(&list_a_tree, "frame").local_to_final,
        node_by_id(&list_b_tree, "frame").local_to_final
    );
    assert_ne!(
        node_by_id(&moved_tree, "frame").local_to_final,
        node_by_id(&reorigin_tree, "frame").local_to_final
    );
    assert_ne!(
        node_by_id(&list_a_tree, "frame").local_to_final,
        node_by_id(&relist_origin_tree, "frame").local_to_final
    );
}

#[test]
fn singular_matrix_variants_change_only_final_visuals_and_make_subtree_invisible() {
    let singular = Transform::Matrix {
        a: 1.0,
        b: 2.0,
        c: 2.0,
        d: 4.0,
        tx: 0.0,
        ty: 0.0,
    };
    let zero_list = Transform::List(
        TransformList::new(&[
            TransformFunction::Scale { x: 2.0, y: 1.0 },
            transform_function_matrix(0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
            TransformFunction::Translate {
                x: Length::Px(3.0),
                y: Length::Px(4.0),
            },
        ])
        .unwrap(),
    );
    let baseline = base_sheet();
    let singular_sheet = frame_sheet(Some(singular), None);
    let zero_list_sheet = frame_sheet(
        Some(zero_list),
        Some(TransformOrigin {
            x: Length::Px(13.0),
            y: Length::Px(7.0),
        }),
    );
    let view_node = view_node();
    let plans = scroll_plans(&view_node, &baseline);
    for requested in &plans {
        assert_variants_isolated(&singular_sheet, &baseline, requested);
        assert_variants_isolated(&zero_list_sheet, &baseline, requested);
    }

    let target = RenderTarget::new(360, 260);
    for (sheet, origin) in [
        (&singular_sheet, None),
        (&zero_list_sheet, Some(Point::new(13.0, 7.0))),
    ] {
        let tree = compute_layout(&view_node, sheet, target);
        let frame = node_by_id(&tree, "frame");
        assert!(frame.local_to_final.inverse().is_none());
        assert!(!frame.visible);
        assert_eq!(
            frame.transform_origin,
            origin.unwrap_or(Point::new(110.0, 45.0))
        );
        let frame_id = frame.id;
        let descendants = descendant_mask(&tree, frame_id);
        for node in tree.nodes() {
            if descendants[node.id.index()] {
                assert!(!node.visible);
                assert!(node.local_to_final.inverse().is_none());
            }
        }
        assert_geometry_safe(&tree);
    }
}
