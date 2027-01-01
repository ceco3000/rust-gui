use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Length, Selector, SelectorPart, Style,
    StyleRule, StyleSheet, Transform, ViewNode, ZIndex,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn assert_rect(actual: rgui_graphics_core::Rect, expected: rgui_graphics_core::Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3
            && (actual.y - expected.y).abs() <= 1e-3
            && (actual.width - expected.width).abs() <= 1e-3
            && (actual.height - expected.height).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn translated_sheet(x: f32, y: f32) -> StyleSheet {
    StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(120.0)),
                height: Some(Length::Px(80.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "child",
            Style {
                width: Some(Length::Px(30.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::Translate {
                    x: Length::Px(x),
                    y: Length::Px(y),
                }),
                ..Style::default()
            },
        ),
    ])
}

fn assert_geometry_safe(tree: &rgui_lang::LayoutTree) {
    for node in tree.nodes() {
        assert!(node.translate.x.is_finite() && node.translate.y.is_finite());
        assert!(node.border_box.x.is_finite() && node.border_box.y.is_finite());
        assert!(node.content_box.x.is_finite() && node.content_box.y.is_finite());
        assert!(node.clip_rect.x.is_finite() && node.clip_rect.y.is_finite());
        assert!(node.border_box.width.is_finite() && node.border_box.height.is_finite());
        assert!(node.border_box.width >= 0.0 && node.border_box.height >= 0.0);
        assert!(node.content_box.width >= 0.0 && node.content_box.height >= 0.0);
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
        for coordinate in [
            node.translate.x,
            node.translate.y,
            node.border_box.x,
            node.border_box.y,
            node.clip_rect.x,
            node.clip_rect.y,
        ] {
            assert!(!coordinate.is_sign_negative() || coordinate != 0.0);
        }
    }
}

#[test]
fn non_finite_negative_zero_and_extreme_values_are_normalized_and_repeatable() {
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="child" class="child" /></Row>
    };
    let cases = [
        (f32::NAN, f32::INFINITY),
        (f32::NEG_INFINITY, -0.0),
        (-0.0, 0.0),
        (f32::MAX, -f32::MAX),
        (f32::MIN, f32::MAX / 2.0),
    ];
    for (x, y) in cases {
        let sheet = translated_sheet(x, y);
        let first = compute_layout(&view_node, &sheet, RenderTarget::new(120, 80));
        let second = compute_layout(&view_node, &sheet, RenderTarget::new(120, 80));
        assert_eq!(first, second);
        assert_geometry_safe(&first);
        let child = first
            .nodes()
            .iter()
            .find(|node| node.source_id.as_deref() == Some("child"))
            .unwrap();
        assert!(child.translate.x.abs() <= f32::MAX / 4.0);
        assert!(child.translate.y.abs() <= f32::MAX / 4.0);
        if x == 0.0 || x == -0.0 {
            assert_eq!(child.translate.x.to_bits(), 0.0_f32.to_bits());
        }
        if y == 0.0 || y == -0.0 {
            assert_eq!(child.translate.y.to_bits(), 0.0_f32.to_bits());
        }
    }
}

#[test]
fn zero_viewport_and_extreme_nested_tree_do_not_panic_and_are_deterministic() {
    let sheet = style! { "
        .root { width: 120px; height: 80px; flex-direction: column; align-items: flex-start; }
        .n1 { width: 110px; height: 70px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(10px, -4px); }
        .n2 { width: 100px; height: 60px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(-8px, 12px); }
        .n3 { width: 90px; height: 50px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(6px, 5px); }
        .n4 { width: 80px; height: 40px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(-3px, -7px); }
        .n5 { width: 70px; height: 30px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(4px, 2px); }
        .n6 { width: 60px; height: 20px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(-2px, 9px); }
        .n7 { width: 50px; height: 15px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(1px, -1px); }
        .n8 { width: 30px; height: 10px; flex-shrink: 0; transform: translate(100px, 100px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="n1" class="n1">
                <Column id="n2" class="n2">
                    <Column id="n3" class="n3">
                        <Column id="n4" class="n4">
                            <Column id="n5" class="n5">
                                <Column id="n6" class="n6">
                                    <Column id="n7" class="n7">
                                        <Panel id="n8" class="n8" />
                                    </Column>
                                </Column>
                            </Column>
                        </Column>
                    </Column>
                </Column>
            </Column>
        </Column>
    };
    let nested = compute_layout(&view_node, &sheet, RenderTarget::new(120, 80));
    let expected_own_translates = [
        ("n1", 10.0, -4.0),
        ("n2", -8.0, 12.0),
        ("n3", 6.0, 5.0),
        ("n4", -3.0, -7.0),
        ("n5", 4.0, 2.0),
        ("n6", -2.0, 9.0),
        ("n7", 1.0, -1.0),
        ("n8", 100.0, 100.0),
    ];
    for (id, x, y) in expected_own_translates {
        let node = nested
            .nodes()
            .iter()
            .find(|node| node.source_id.as_deref() == Some(id))
            .unwrap();
        assert_eq!((node.translate.x, node.translate.y), (x, y));
    }
    assert_geometry_safe(&nested);
    for target in [RenderTarget::new(0, 0), RenderTarget::new(120, 80)] {
        let first = compute_layout(&view_node, &sheet, target);
        let second = compute_layout(&view_node, &sheet, target);
        assert_eq!(first, second);
        assert_geometry_safe(&first);
    }
}

#[test]
fn non_finite_translate_still_counts_as_effective_transform_and_is_finite_repeatable() {
    let base = style! { "
        .root { width: 200px; height: 120px; padding: 10px; align-items: flex-start; }
        .anchor { width: 120px; height: 70px; padding: 5px; flex-shrink: 0; align-items: flex-start; }
        .absolute { position: absolute; left: 0px; top: 0px; width: 50%; height: 50%; }
        .fixed { position: fixed; left: 0px; top: 0px; width: 25%; height: 50%; }
    " };
    let invalid_transform = StyleSheet::new(vec![class_rule(
        "anchor",
        Style {
            transform: Some(Transform::Translate {
                x: Length::Px(f32::NAN),
                y: Length::Px(f32::INFINITY),
            }),
            ..Style::default()
        },
    )]);
    let sheet = StyleSheet::merge([base.clone(), invalid_transform]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="anchor" class="anchor">
                <Panel id="absolute" class="absolute" />
                <Panel id="fixed" class="fixed" />
            </Row>
        </Row>
    };
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    assert_eq!(first, second);
    assert_geometry_safe(&first);

    let anchor = node_by_id(&first, "anchor");
    assert_eq!(anchor.translate, rgui_graphics_core::Point::new(0.0, 0.0));
    assert_eq!(anchor.z_index, ZIndex::Auto);
    assert!(anchor.stacking_context);
    assert_rect(
        node_by_id(&first, "absolute").border_box,
        rgui_graphics_core::Rect::new(15.0, 15.0, 55.0, 30.0),
    );
    assert_rect(
        node_by_id(&first, "fixed").border_box,
        rgui_graphics_core::Rect::new(15.0, 15.0, 27.5, 30.0),
    );
    assert!(!first.is_fixed_viewport_isolated(node_by_id(&first, "fixed").id));

    let baseline = compute_layout(&view_node, &base, RenderTarget::new(200, 120));
    let baseline_anchor = node_by_id(&baseline, "anchor");
    assert_eq!(baseline_anchor.z_index, ZIndex::Auto);
    assert!(!baseline_anchor.stacking_context);
    assert_rect(
        node_by_id(&baseline, "absolute").border_box,
        rgui_graphics_core::Rect::new(0.0, 0.0, 100.0, 60.0),
    );
    assert_rect(
        node_by_id(&baseline, "fixed").border_box,
        rgui_graphics_core::Rect::new(0.0, 0.0, 50.0, 60.0),
    );
    assert!(baseline.is_fixed_viewport_isolated(node_by_id(&baseline, "fixed").id));
}

#[test]
fn zero_viewport_and_extreme_transform_containment_are_deterministic() {
    let base = style! { "
        .root { width: 160px; height: 100px; padding: 5px; align-items: flex-start; }
        .outer { width: 100px; height: 60px; padding: 10px; flex-shrink: 0; overflow: clip; align-items: flex-start; }
        .zero { width: 0px; height: 0px; flex-shrink: 0; align-items: flex-start; }
        .absolute { position: absolute; left: 50%; top: 50%; width: 50%; height: 50%; }
        .fixed { position: fixed; left: 0px; top: 0px; width: 40px; height: 20px; align-items: flex-start; }
        .nested_fixed { position: fixed; left: 50%; top: 50%; width: 50%; height: 50%; }
    " };
    let overrides = StyleSheet::new(vec![
        class_rule(
            "outer",
            Style {
                transform: Some(Transform::Translate {
                    x: Length::Px(f32::MAX),
                    y: Length::Px(f32::MIN),
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "zero",
            Style {
                transform: Some(Transform::Translate {
                    x: Length::Px(-0.0),
                    y: Length::Px(0.0),
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "fixed",
            Style {
                transform: Some(Transform::Translate {
                    x: Length::Px(-0.0),
                    y: Length::Px(-0.0),
                }),
                ..Style::default()
            },
        ),
    ]);
    let sheet = StyleSheet::merge([base, overrides]);
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="outer" class="outer">
                <Column id="zero" class="zero">
                    <Panel id="absolute" class="absolute" />
                    <Column id="fixed" class="fixed">
                        <Panel id="nested_fixed" class="nested_fixed" />
                    </Column>
                </Column>
            </Column>
        </Column>
    };

    for target in [RenderTarget::new(0, 0), RenderTarget::new(160, 100)] {
        let first = compute_layout(&view_node, &sheet, target);
        let second = compute_layout(&view_node, &sheet, target);
        assert_eq!(first, second);
        assert_geometry_safe(&first);

        for id in ["outer", "zero", "fixed"] {
            assert!(
                node_by_id(&first, id).stacking_context,
                "{id} must be atomic"
            );
        }
        assert!(!node_by_id(&first, "nested_fixed").stacking_context);
        let zero = node_by_id(&first, "zero");
        let fixed = node_by_id(&first, "fixed");
        assert_eq!(zero.translate.x.to_bits(), 0.0_f32.to_bits());
        assert_eq!(fixed.translate.x.to_bits(), 0.0_f32.to_bits());
        assert_eq!(fixed.translate.y.to_bits(), 0.0_f32.to_bits());
        assert!(!first.is_fixed_viewport_isolated(fixed.id));
        assert!(!first.is_fixed_viewport_isolated(node_by_id(&first, "nested_fixed").id));
    }
}
