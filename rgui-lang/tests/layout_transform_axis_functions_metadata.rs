use rgui_lang::Length;
use std::collections::BTreeMap;

use rgui_graphics_core::{Affine2D, Point, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    ScrollOffset, Selector, SelectorPart, Style, StyleRule, StyleSheet, Transform,
    TransformFunction, TransformList, TransformOrigin, ViewNode,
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

fn assert_legacy_defaults(node: &LayoutNode) {
    assert_eq!(node.translate, Point::new(0.0, 0.0));
    assert_eq!(node.scale, Point::new(1.0, 1.0));
    assert_eq!(node.rotate, 0.0);
    assert_eq!(node.skew_x_degrees, 0.0);
    assert_eq!(node.skew_y_degrees, 0.0);
}

fn assert_single_axis(
    node: &LayoutNode,
    expected: TransformFunction,
    legacy_translate: Point,
    legacy_scale: Point,
) {
    assert_eq!(
        node.transform_list,
        Some(TransformList::new(&[expected]).expect("single axis list"))
    );
    assert_eq!(node.translate, legacy_translate);
    assert_eq!(node.scale, legacy_scale);
    assert_eq!(node.rotate, 0.0);
    assert_eq!(node.skew_x_degrees, 0.0);
    assert_eq!(node.skew_y_degrees, 0.0);
    assert!(node.stacking_context);
}

#[test]
fn metadata_projection_explicit_identity_and_containing_block_follow_axis_values() {
    let sheet = style! { "
        .root { width: 360px; height: 220px; align-items: flex-start; }
        .slot { position: absolute; left: 10px; top: 10px; width: 40px; height: 20px; }
        .tx { transform: translateX(12px); }
        .ty { transform: translateY(-7.5px); }
        .sx { transform: scaleX(2); }
        .sy { transform: scaleY(-0.5); }
        .tx_zero { transform: translateX(0px); }
        .ty_zero { transform: translateY(0px); }
        .sx_zero { transform: scaleX(0); }
        .sy_zero { transform: scaleY(0); }
        .sx_one { transform: scaleX(1); }
        .sy_one { transform: scaleY(1); }
        .mixed { transform: translateX(2px) scaleY(3); }
        .origin { transform-origin: 7px 9px; }
        .frame { width: 100px; height: 60px; padding: 10px; flex-shrink: 0; }
        .frame_tx_zero { transform: translateX(0px); }
        .frame_sx_one { transform: scaleX(1); }
        .frame_sy_zero { transform: scaleY(0); }
        .abs_child { position: absolute; left: 50%; top: 25%; width: 50%; height: 50%; }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="tx" class="slot tx" /><Panel id="ty" class="slot ty" />
        <Panel id="sx" class="slot sx" /><Panel id="sy" class="slot sy" />
        <Panel id="tx_zero" class="slot tx_zero" /><Panel id="ty_zero" class="slot ty_zero" />
        <Panel id="sx_zero" class="slot sx_zero" /><Panel id="sy_zero" class="slot sy_zero" />
        <Panel id="sx_one" class="slot sx_one" /><Panel id="sy_one" class="slot sy_one" />
        <Panel id="mixed" class="slot mixed" /><Panel id="origin" class="slot origin" />
        <Panel id="plain" class="slot" />
        <Column id="frame_tx_zero" class="frame frame_tx_zero"><Panel id="child_tx_zero" class="abs_child" /></Column>
        <Column id="frame_sx_one" class="frame frame_sx_one"><Panel id="child_sx_one" class="abs_child" /></Column>
        <Column id="frame_sy_zero" class="frame frame_sy_zero"><Panel id="child_sy_zero" class="abs_child" /></Column>
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(360, 220));

    assert_single_axis(
        node_by_id(&tree, "tx"),
        TransformFunction::Translate {
            x: Length::Px(12.0),
            y: Length::Px(0.0),
        },
        Point::new(12.0, 0.0),
        Point::new(1.0, 1.0),
    );
    assert_single_axis(
        node_by_id(&tree, "ty"),
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(-7.5),
        },
        Point::new(0.0, -7.5),
        Point::new(1.0, 1.0),
    );
    assert_single_axis(
        node_by_id(&tree, "sx"),
        TransformFunction::Scale { x: 2.0, y: 1.0 },
        Point::new(0.0, 0.0),
        Point::new(2.0, 1.0),
    );
    assert_single_axis(
        node_by_id(&tree, "sy"),
        TransformFunction::Scale { x: 1.0, y: -0.5 },
        Point::new(0.0, 0.0),
        Point::new(1.0, -0.5),
    );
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
        assert!(node.stacking_context, "{id}");
    }
    for id in ["tx_zero", "ty_zero", "sx_one", "sy_one"] {
        let node = node_by_id(&tree, id);
        assert!(node.visible, "{id}");
        assert!(node.local_to_final.inverse().is_some(), "{id}");
        assert_eq!(node.local_to_final.a, 1.0, "{id}");
        assert_eq!(node.local_to_final.d, 1.0, "{id}");
    }
    for id in ["sx_zero", "sy_zero"] {
        let node = node_by_id(&tree, id);
        assert!(!node.visible, "{id}");
        assert!(node.local_to_final.inverse().is_none(), "{id}");
    }
    for (frame_id, child_id) in [
        ("frame_tx_zero", "child_tx_zero"),
        ("frame_sx_one", "child_sx_one"),
        ("frame_sy_zero", "child_sy_zero"),
    ] {
        let frame = node_by_id(&tree, frame_id);
        let child = node_by_id(&tree, child_id);
        assert!(frame.transform_list.is_some(), "{frame_id}");
        assert!(frame.stacking_context, "{frame_id}");
        assert_eq!(child.local_border_box.width, 40.0, "{frame_id}");
        assert_eq!(child.local_border_box.height, 20.0, "{frame_id}");
    }
    let child_identity = node_by_id(&tree, "child_sx_one");
    assert_eq!(child_identity.border_box.width, 40.0);
    assert_eq!(child_identity.border_box.height, 20.0);

    let mixed = node_by_id(&tree, "mixed");
    assert_eq!(mixed.transform_list.expect("mixed list").len(), 2);
    assert_eq!(
        mixed.transform_list.expect("mixed list").as_slice(),
        &[
            TransformFunction::Translate {
                x: Length::Px(2.0),
                y: Length::Px(0.0)
            },
            TransformFunction::Scale { x: 1.0, y: 3.0 },
        ]
    );
    assert_legacy_defaults(mixed);

    let origin = node_by_id(&tree, "origin");
    assert_eq!(origin.transform_list, None);
    assert_eq!(origin.transform_origin, Point::new(7.0, 9.0));
    assert!(!origin.stacking_context);
    assert_eq!(origin.local_to_final, Affine2D::translation(10.0, 10.0));
    let plain = node_by_id(&tree, "plain");
    assert_eq!(plain.transform_list, None);
    assert!(!plain.stacking_context);
    assert_eq!(
        compute_layout(&view_node, &sheet, RenderTarget::new(360, 220)),
        tree
    );
}

#[test]
fn programmatic_axis_transforms_and_repeated_declarations_publish_last_declaration() {
    let singleton_translate = TransformList::new(&[TransformFunction::Translate {
        x: Length::Px(0.0),
        y: Length::Px(5.0),
    }])
    .expect("singleton translate");
    let singleton_scale = TransformList::new(&[TransformFunction::Scale { x: 2.0, y: 1.0 }])
        .expect("singleton scale");
    let sheet = StyleSheet::merge([
        style! { "
            .root { width: 300px; height: 160px; align-items: flex-start; }
            .slot { position: absolute; left: 10px; top: 10px; width: 40px; height: 20px; }
            .repeat_single { transform: translateX(10px) scaleY(2); transform: scaleX(3); }
            .repeat_list { transform: rotate(10deg); transform: translateY(5px) scaleX(2); }
        " },
        StyleSheet::new(vec![
            class_rule(
                "direct_translate",
                Style {
                    transform: Some(Transform::Translate {
                        x: Length::Px(0.0),
                        y: Length::Px(6.0),
                    }),
                    ..Style::default()
                },
            ),
            class_rule(
                "direct_scale",
                Style {
                    transform: Some(Transform::Scale { x: 2.0, y: 1.0 }),
                    ..Style::default()
                },
            ),
            class_rule(
                "list_translate",
                Style {
                    transform: Some(Transform::List(singleton_translate)),
                    ..Style::default()
                },
            ),
            class_rule(
                "list_scale",
                Style {
                    transform: Some(Transform::List(singleton_scale)),
                    ..Style::default()
                },
            ),
        ]),
    ]);
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="repeat_single" class="slot repeat_single" />
        <Panel id="repeat_list" class="slot repeat_list" />
        <Panel id="direct_translate" class="slot direct_translate" />
        <Panel id="direct_scale" class="slot direct_scale" />
        <Panel id="list_translate" class="slot list_translate" />
        <Panel id="list_scale" class="slot list_scale" />
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 160));
    let repeat_single = node_by_id(&tree, "repeat_single");
    assert_eq!(
        repeat_single
            .transform_list
            .expect("last single declaration")
            .as_slice(),
        &[TransformFunction::Scale { x: 3.0, y: 1.0 }]
    );
    assert_eq!(repeat_single.scale, Point::new(3.0, 1.0));
    assert_eq!(repeat_single.translate, Point::new(0.0, 0.0));
    let repeat_list = node_by_id(&tree, "repeat_list");
    assert_eq!(
        repeat_list
            .transform_list
            .expect("last list declaration")
            .len(),
        2
    );
    assert_eq!(
        repeat_list
            .transform_list
            .expect("last list declaration")
            .as_slice(),
        &[
            TransformFunction::Translate {
                x: Length::Px(0.0),
                y: Length::Px(5.0)
            },
            TransformFunction::Scale { x: 2.0, y: 1.0 },
        ]
    );
    assert_legacy_defaults(repeat_list);
    assert_single_axis(
        node_by_id(&tree, "direct_translate"),
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(6.0),
        },
        Point::new(0.0, 6.0),
        Point::new(1.0, 1.0),
    );
    assert_single_axis(
        node_by_id(&tree, "direct_scale"),
        TransformFunction::Scale { x: 2.0, y: 1.0 },
        Point::new(0.0, 0.0),
        Point::new(2.0, 1.0),
    );
    for id in ["list_translate", "list_scale"] {
        let node = node_by_id(&tree, id);
        assert!(node.transform_list.is_some());
        assert_eq!(
            node.transform_list.expect("present singleton list").len(),
            1
        );
        assert_legacy_defaults(node);
    }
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

fn isolation_view() -> ViewNode<()> {
    view! {
        <Column class="root">
            <Column id="scroller" class="scroller">
                <Column id="frame" class="frame">
                    <Panel id="relative" class="relative" />
                    <Panel id="absolute" class="absolute" />
                    <Panel id="sticky" class="sticky" />
                </Column>
                <Panel id="tall" class="tall" />
            </Column>
            <Panel id="fixed" class="fixed" />
        </Column>
    }
}

fn isolation_base_sheet() -> StyleSheet {
    style! { "
        .root { width: 360px; height: 260px; flex-direction: column; align-items: flex-start; }
        .scroller { width: 250px; height: 130px; padding: 8px; flex-shrink: 0; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .frame { width: 220px; height: 90px; margin: 6px; padding: 10px; flex-shrink: 0; position: relative; overflow: clip; flex-direction: column; align-items: flex-start; }
        .relative { position: relative; left: 8px; top: -4px; width: 30px; height: 20px; flex-shrink: 0; background-color: #555555; }
        .absolute { position: absolute; left: 20%; top: 10%; width: 30%; height: 25%; background-color: #444444; }
        .sticky { position: sticky; top: 7px; width: 35px; height: 18px; flex-shrink: 0; background-color: #666666; }
        .fixed { position: fixed; left: 260px; top: 150px; width: 60px; height: 35px; background-color: #888888; }
        .tall { width: 20px; height: 260px; flex-shrink: 0; }
    " }
}

fn frame_transform_sheet(
    transform: Option<Transform>,
    origin: Option<TransformOrigin>,
) -> StyleSheet {
    StyleSheet::merge([
        isolation_base_sheet(),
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
fn axis_functions_leave_layout_inputs_unchanged_and_repeat_deterministically() {
    let view_node = isolation_view();
    let target = RenderTarget::new(360, 260);
    let baseline_sheet = isolation_base_sheet();
    let initial = compute_layout(&view_node, &baseline_sheet, target);
    let scroller_path = node_by_id(&initial, "scroller").source_path.clone();
    let requested = BTreeMap::from([(scroller_path.clone(), ScrollOffset { x: 0.0, y: 30.0 })]);
    let baseline =
        compute_layout_with_scroll_offsets(&view_node, &baseline_sheet, target, &requested);
    assert_eq!(
        baseline,
        compute_layout_with_scroll_offsets(&view_node, &baseline_sheet, target, &requested)
    );
    assert_eq!(
        baseline.applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 30.0 })
    );

    let list = Transform::List(
        TransformList::new(&[
            TransformFunction::Scale { x: 1.0, y: 0.5 },
            TransformFunction::Translate {
                x: Length::Px(0.0),
                y: Length::Px(5.0),
            },
            TransformFunction::Scale { x: 2.0, y: 1.0 },
        ])
        .expect("mixed axis list"),
    );
    let variants = [
        frame_transform_sheet(
            Some(Transform::Translate {
                x: Length::Px(12.0),
                y: Length::Px(0.0),
            }),
            None,
        ),
        frame_transform_sheet(
            Some(Transform::Translate {
                x: Length::Px(0.0),
                y: Length::Px(-8.0),
            }),
            Some(TransformOrigin {
                x: Length::Px(5.0),
                y: Length::Px(7.0),
            }),
        ),
        frame_transform_sheet(
            Some(Transform::Scale { x: 2.0, y: 1.0 }),
            Some(TransformOrigin {
                x: Length::Px(5.0),
                y: Length::Px(7.0),
            }),
        ),
        frame_transform_sheet(
            Some(Transform::Scale { x: 1.0, y: 0.5 }),
            Some(TransformOrigin {
                x: Length::Px(3.0),
                y: Length::Px(4.0),
            }),
        ),
        frame_transform_sheet(
            Some(list),
            Some(TransformOrigin {
                x: Length::Px(8.0),
                y: Length::Px(6.0),
            }),
        ),
        frame_transform_sheet(
            Some(Transform::Scale { x: 0.0, y: 1.0 }),
            Some(TransformOrigin {
                x: Length::Px(8.0),
                y: Length::Px(6.0),
            }),
        ),
        frame_transform_sheet(
            None,
            Some(TransformOrigin {
                x: Length::Px(12.0),
                y: Length::Px(13.0),
            }),
        ),
    ];
    for sheet in &variants {
        let transformed = compute_layout_with_scroll_offsets(&view_node, sheet, target, &requested);
        assert_eq!(
            transformed,
            compute_layout_with_scroll_offsets(&view_node, sheet, target, &requested)
        );
        assert_same_layout_inputs(&baseline, &transformed);
        let frame = node_by_id(&transformed, "frame");
        for value in [
            frame.local_to_final.a,
            frame.local_to_final.b,
            frame.local_to_final.c,
            frame.local_to_final.d,
            frame.local_to_final.tx,
            frame.local_to_final.ty,
            frame.border_box.x,
            frame.border_box.y,
            frame.border_box.width,
            frame.border_box.height,
        ] {
            assert!(value.is_finite());
        }
    }
    let origin_only =
        compute_layout_with_scroll_offsets(&view_node, &variants[6], target, &requested);
    assert_eq!(node_by_id(&origin_only, "frame").transform_list, None);
    assert!(!node_by_id(&origin_only, "frame").stacking_context);
}
