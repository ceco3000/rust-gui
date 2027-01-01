use std::collections::BTreeMap;

use rgui_graphics_core::{Affine2D, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    Length, ScrollOffset, Selector, SelectorPart, Style, StyleRule, StyleSheet, Transform,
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

#[test]
fn metadata_projection_explicit_zero_and_origin_only_follow_existing_rules() {
    let sheet = style! { "
        .root { width: 320px; height: 160px; align-items: flex-start; }
        .x { position: absolute; left: 10px; top: 10px; width: 40px; height: 20px; transform: skewX(12deg); }
        .y { position: absolute; left: 60px; top: 10px; width: 40px; height: 20px; transform: skewY(-7.5deg); }
        .zero_x { position: absolute; left: 110px; top: 10px; width: 40px; height: 20px; transform: skewX(0deg); }
        .zero_y { position: absolute; left: 160px; top: 10px; width: 40px; height: 20px; transform: skewY(0deg); }
        .mixed { position: absolute; left: 10px; top: 60px; width: 80px; height: 20px; transform: translate(10px, 0px) skewX(20deg) skewY(-10deg); }
        .origin { position: absolute; left: 120px; top: 60px; width: 40px; height: 20px; transform-origin: 7px 9px; }
        .plain { position: absolute; left: 180px; top: 60px; width: 40px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="x" class="x" /><Panel id="y" class="y" /><Panel id="zero_x" class="zero_x" /><Panel id="zero_y" class="zero_y" />
        <Panel id="mixed" class="mixed" /><Panel id="origin" class="origin" /><Panel id="plain" class="plain" />
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 160));
    let x = node_by_id(&tree, "x");
    let y = node_by_id(&tree, "y");
    assert_eq!((x.skew_x_degrees, x.skew_y_degrees), (12.0, 0.0));
    assert_eq!((y.skew_x_degrees, y.skew_y_degrees), (0.0, -7.5));
    assert_eq!(x.transform_list.expect("single skewX list").len(), 1);
    assert_eq!(y.transform_list.expect("single skewY list").len(), 1);
    let zero_x = node_by_id(&tree, "zero_x");
    let zero_y = node_by_id(&tree, "zero_y");
    assert!(zero_x.transform_list.is_some() && zero_y.transform_list.is_some());
    assert!(zero_x.stacking_context && zero_y.stacking_context);
    let mixed = node_by_id(&tree, "mixed");
    assert_eq!((mixed.skew_x_degrees, mixed.skew_y_degrees), (0.0, 0.0));
    assert_eq!(mixed.transform_list.expect("mixed list").len(), 3);
    let origin = node_by_id(&tree, "origin");
    assert_eq!(origin.transform_list, None);
    assert_eq!(origin.transform_origin, Point::new(7.0, 9.0));
    assert_eq!(
        (origin.local_border_box, origin.local_content_box),
        (
            Rect::new(0.0, 0.0, 40.0, 20.0),
            Rect::new(0.0, 0.0, 40.0, 20.0)
        )
    );
    assert_eq!(origin.local_to_final, Affine2D::translation(120.0, 60.0));
    assert_eq!(origin.border_box, Rect::new(120.0, 60.0, 40.0, 20.0));
    assert!(!origin.stacking_context);
    let plain = node_by_id(&tree, "plain");
    assert_eq!(plain.transform_list, None);
    assert_eq!(
        (plain.local_border_box, plain.local_content_box),
        (
            Rect::new(0.0, 0.0, 40.0, 20.0),
            Rect::new(0.0, 0.0, 40.0, 20.0)
        )
    );
    assert_eq!(plain.local_to_final, Affine2D::translation(180.0, 60.0));
    assert_eq!(plain.border_box, Rect::new(180.0, 60.0, 40.0, 20.0));
    assert_eq!(
        compute_layout(&view_node, &sheet, RenderTarget::new(320, 160)),
        tree
    );
}

#[test]
fn programmatic_single_skew_and_singleton_lists_follow_projection_rules() {
    let singleton_x = TransformList::new(&[TransformFunction::Skew {
        x_degrees: 18.0,
        y_degrees: 0.0,
    }])
    .expect("singleton skewX");
    let singleton_y = TransformList::new(&[TransformFunction::Skew {
        x_degrees: 0.0,
        y_degrees: -9.5,
    }])
    .expect("singleton skewY");
    let mixed_two = TransformList::new(&[
        TransformFunction::Skew {
            x_degrees: 10.0,
            y_degrees: 0.0,
        },
        TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: 20.0,
        },
    ])
    .expect("two skew functions");
    let sheet = StyleSheet::merge([
        style! { "
            .root { width: 320px; height: 180px; align-items: flex-start; }
            .slot { position: absolute; left: 10px; top: 10px; width: 40px; height: 20px; }
        " },
        StyleSheet::new(vec![
            class_rule(
                "direct_x",
                Style {
                    transform: Some(Transform::Skew {
                        x_degrees: 12.0,
                        y_degrees: 0.0,
                    }),
                    transform_origin: Some(TransformOrigin {
                        x: Length::Px(4.0),
                        y: Length::Px(3.0),
                    }),
                    ..Style::default()
                },
            ),
            class_rule(
                "direct_y",
                Style {
                    transform: Some(Transform::Skew {
                        x_degrees: 0.0,
                        y_degrees: -7.5,
                    }),
                    ..Style::default()
                },
            ),
            class_rule(
                "singleton_x",
                Style {
                    transform: Some(Transform::List(singleton_x)),
                    transform_origin: Some(TransformOrigin {
                        x: Length::Px(4.0),
                        y: Length::Px(3.0),
                    }),
                    ..Style::default()
                },
            ),
            class_rule(
                "singleton_y",
                Style {
                    transform: Some(Transform::List(singleton_y)),
                    ..Style::default()
                },
            ),
            class_rule(
                "zero_direct",
                Style {
                    transform: Some(Transform::Skew {
                        x_degrees: 0.0,
                        y_degrees: 0.0,
                    }),
                    ..Style::default()
                },
            ),
            class_rule(
                "mixed_two",
                Style {
                    transform: Some(Transform::List(mixed_two)),
                    ..Style::default()
                },
            ),
            class_rule(
                "normalized",
                Style {
                    transform: Some(Transform::Skew {
                        x_degrees: f32::INFINITY,
                        y_degrees: -0.0,
                    }),
                    ..Style::default()
                },
            ),
        ]),
    ]);
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="direct_x" class="slot direct_x" /><Panel id="direct_y" class="slot direct_y" />
        <Panel id="singleton_x" class="slot singleton_x" /><Panel id="singleton_y" class="slot singleton_y" />
        <Panel id="zero_direct" class="slot zero_direct" /><Panel id="mixed_two" class="slot mixed_two" />
        <Panel id="normalized" class="slot normalized" />
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 180));

    let direct_x = node_by_id(&tree, "direct_x");
    assert_eq!(
        direct_x.transform_list,
        Some(
            TransformList::new(&[TransformFunction::Skew {
                x_degrees: 12.0,
                y_degrees: 0.0,
            }])
            .expect("direct skewX")
        )
    );
    assert_eq!(
        (direct_x.skew_x_degrees, direct_x.skew_y_degrees),
        (12.0, 0.0)
    );
    assert_eq!(direct_x.translate, Point::new(0.0, 0.0));
    assert_eq!(direct_x.scale, Point::new(1.0, 1.0));
    assert_eq!(direct_x.rotate, 0.0);
    assert_eq!(
        direct_x.local_to_final,
        Affine2D::translation(10.0, 10.0)
            .after(Affine2D::translation(4.0, 3.0))
            .after(Affine2D::skew_degrees(12.0, 0.0))
            .after(Affine2D::translation(-4.0, -3.0))
    );

    let direct_y = node_by_id(&tree, "direct_y");
    assert_eq!(
        direct_y.transform_list,
        Some(
            TransformList::new(&[TransformFunction::Skew {
                x_degrees: 0.0,
                y_degrees: -7.5,
            }])
            .expect("direct skewY")
        )
    );
    assert_eq!(
        (direct_y.skew_x_degrees, direct_y.skew_y_degrees),
        (0.0, -7.5)
    );

    let singleton_x_node = node_by_id(&tree, "singleton_x");
    assert_eq!(singleton_x_node.transform_list, Some(singleton_x));
    assert_legacy_defaults(singleton_x_node);
    assert_eq!(
        singleton_x_node.local_to_final,
        Affine2D::translation(10.0, 10.0)
            .after(Affine2D::translation(4.0, 3.0))
            .after(Affine2D::skew_degrees(18.0, 0.0))
            .after(Affine2D::translation(-4.0, -3.0))
    );

    let singleton_y_node = node_by_id(&tree, "singleton_y");
    assert_eq!(singleton_y_node.transform_list, Some(singleton_y));
    assert_legacy_defaults(singleton_y_node);
    assert!(singleton_y_node.stacking_context);

    let zero_direct = node_by_id(&tree, "zero_direct");
    assert_eq!(
        zero_direct.transform_list,
        Some(
            TransformList::new(&[TransformFunction::Skew {
                x_degrees: 0.0,
                y_degrees: 0.0,
            }])
            .expect("explicit zero skew")
        )
    );
    assert!(zero_direct.stacking_context);
    assert!(zero_direct.visible);
    assert!(zero_direct.local_to_final.inverse().is_some());
    assert_eq!(
        zero_direct.local_to_final,
        Affine2D::translation(10.0, 10.0)
    );
    assert_legacy_defaults(zero_direct);

    let mixed = node_by_id(&tree, "mixed_two");
    assert_eq!(mixed.transform_list, Some(mixed_two));
    assert_eq!(mixed.transform_list.expect("mixed list").len(), 2);
    assert_legacy_defaults(mixed);

    let normalized = node_by_id(&tree, "normalized");
    assert_eq!(
        normalized.transform_list,
        Some(
            TransformList::new(&[TransformFunction::Skew {
                x_degrees: 0.0,
                y_degrees: 0.0,
            }])
            .expect("normalized skew")
        )
    );
    assert_eq!(normalized.skew_x_degrees.to_bits(), 0.0_f32.to_bits());
    assert_eq!(normalized.skew_y_degrees.to_bits(), 0.0_f32.to_bits());
    assert!(normalized.transform_list.is_some());
    assert!(normalized.stacking_context);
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

fn frame_transform_sheet(transform: Transform) -> StyleSheet {
    StyleSheet::merge([
        isolation_base_sheet(),
        StyleSheet::new(vec![class_rule(
            "frame",
            Style {
                transform: Some(transform),
                ..Style::default()
            },
        )]),
    ])
}

#[test]
fn axis_skew_leaves_scroll_sticky_relative_absolute_fixed_inputs_unchanged_and_repeats() {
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

    let axis_sheets = [
        frame_transform_sheet(Transform::Skew {
            x_degrees: 18.0,
            y_degrees: 0.0,
        }),
        frame_transform_sheet(Transform::Skew {
            x_degrees: 0.0,
            y_degrees: -12.0,
        }),
        frame_transform_sheet(Transform::List(
            TransformList::new(&[
                TransformFunction::Skew {
                    x_degrees: 18.0,
                    y_degrees: 0.0,
                },
                TransformFunction::Skew {
                    x_degrees: 0.0,
                    y_degrees: -12.0,
                },
            ])
            .expect("mixed axis list"),
        )),
    ];
    for sheet in &axis_sheets {
        let transformed = compute_layout_with_scroll_offsets(&view_node, sheet, target, &requested);
        assert_eq!(
            transformed,
            compute_layout_with_scroll_offsets(&view_node, sheet, target, &requested)
        );
        assert_same_layout_inputs(&baseline, &transformed);
        let frame = node_by_id(&transformed, "frame");
        assert!(frame.transform_list.is_some());
        assert!(frame.local_to_final.inverse().is_some());
        for node in transformed.nodes() {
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
            ] {
                assert!(value.is_finite());
            }
        }
    }
}
