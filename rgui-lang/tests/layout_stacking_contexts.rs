use rgui_graphics_core::{Clip, DrawCommand, Point, RenderTarget};
use rgui_lang::Length;
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Overflow, Position, Selector,
    SelectorPart, Style, StyleRule, StyleSheet, Tag, Transform, ViewNode, ZIndex,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn ordered_ids(tree: &LayoutTree) -> Vec<&str> {
    let mut ordered: Vec<&LayoutNode> = tree.nodes().iter().collect();
    ordered.sort_by_key(|node| node.stacking_order);
    ordered
        .into_iter()
        .map(|node| {
            if node.parent.is_none() {
                "<root>"
            } else {
                node.source_id.as_deref().unwrap_or("<unnamed>")
            }
        })
        .collect()
}

fn style_with_z_index(z_index: ZIndex) -> Style {
    Style {
        z_index: Some(z_index),
        ..Style::default()
    }
}

fn sheet_for(pairs: &[(&str, Option<ZIndex>)]) -> StyleSheet {
    StyleSheet::new(
        pairs
            .iter()
            .map(|(id, z_index)| StyleRule {
                selector: Selector {
                    segments: vec![vec![SelectorPart::Id((*id).to_owned())]],
                },
                style: Style {
                    z_index: *z_index,
                    ..Style::default()
                },
            })
            .collect(),
    )
}

fn root_and_children_view() -> ViewNode<()> {
    ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Panel).id("first"),
        ViewNode::new(Tag::Panel).id("second"),
        ViewNode::new(Tag::Panel).id("third"),
    ])
}

fn assert_same_non_stacking_fields(baseline: &LayoutTree, changed: &LayoutTree) {
    assert_eq!(baseline.nodes().len(), changed.nodes().len());
    for (left, right) in baseline.nodes().iter().zip(changed.nodes()) {
        assert_eq!(left.id, right.id);
        assert_eq!(left.parent, right.parent);
        assert_eq!(left.children, right.children);
        assert_eq!(left.tag, right.tag);
        assert_eq!(left.source_id, right.source_id);
        assert_eq!(left.source_path, right.source_path);
        assert_eq!(left.border_box, right.border_box);
        assert_eq!(left.content_box, right.content_box);
        assert_eq!(left.clip_rect, right.clip_rect);
        assert_eq!(left.visible, right.visible);
    }
}

fn assert_dense_stacking_order(tree: &LayoutTree) {
    let mut orders: Vec<u32> = tree
        .nodes()
        .iter()
        .map(|node| node.stacking_order)
        .collect();
    orders.sort_unstable();
    let expected: Vec<u32> = (0..u32::try_from(tree.nodes().len()).unwrap()).collect();
    assert_eq!(orders, expected);
    assert_eq!(
        tree.node(tree.root()).map(|node| node.stacking_order),
        Some(0)
    );
}

#[test]
fn root_is_always_stacking_context_and_its_z_index_does_not_reorder_children() {
    let view_node = root_and_children_view();
    let baseline_sheet = StyleSheet::new(vec![StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Id("root".to_owned())]],
        },
        style: Style::default(),
    }]);
    let baseline_tree = compute_layout(&view_node, &baseline_sheet, RenderTarget::new(320, 200));
    let baseline_root = baseline_tree.node(baseline_tree.root()).unwrap();
    assert!(baseline_root.stacking_context);
    assert_eq!(baseline_root.z_index, ZIndex::Auto);
    let baseline_order = ordered_ids(&baseline_tree);

    let cases = [
        (None, ZIndex::Auto),
        (Some(ZIndex::Auto), ZIndex::Auto),
        (Some(ZIndex::Integer(-10)), ZIndex::Integer(-10)),
        (Some(ZIndex::Integer(10)), ZIndex::Integer(10)),
    ];
    for (declared, normalized) in cases {
        let sheet = sheet_for(&[("root", declared)]);
        let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
        let root = tree.node(tree.root()).unwrap();
        assert!(root.stacking_context);
        assert_eq!(root.z_index, normalized);
        assert_eq!(ordered_ids(&tree), baseline_order);
        for child in ["first", "second", "third"] {
            let node = node_by_id(&tree, child);
            assert!(!node.stacking_context);
            assert_eq!(node.z_index, ZIndex::Auto);
        }
    }
}

#[test]
fn non_root_auto_does_not_create_context_while_integers_do() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Panel).id("first"),
        ViewNode::new(Tag::Panel).id("second"),
        ViewNode::new(Tag::Panel).id("third"),
        ViewNode::new(Tag::Panel).id("zero"),
        ViewNode::new(Tag::Panel).id("positive"),
    ]);
    let sheet = sheet_for(&[
        ("first", None),
        ("second", Some(ZIndex::Auto)),
        ("third", Some(ZIndex::Integer(-1))),
        ("zero", Some(ZIndex::Integer(0))),
        ("positive", Some(ZIndex::Integer(1))),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));

    let first = node_by_id(&tree, "first");
    assert!(!first.stacking_context);
    assert_eq!(first.z_index, ZIndex::Auto);

    let second = node_by_id(&tree, "second");
    assert!(!second.stacking_context);
    assert_eq!(second.z_index, ZIndex::Auto);

    let third = node_by_id(&tree, "third");
    assert!(third.stacking_context);
    assert_eq!(third.z_index, ZIndex::Integer(-1));

    let zero = node_by_id(&tree, "zero");
    assert!(zero.stacking_context);
    assert_eq!(zero.z_index, ZIndex::Integer(0));

    let positive = node_by_id(&tree, "positive");
    assert!(positive.stacking_context);
    assert_eq!(positive.z_index, ZIndex::Integer(1));
}

#[test]
fn explicit_zero_translate_creates_auto_stacking_context_while_none_does_not() {
    let view_node: ViewNode<()> = view! {
        <Row id="root">
            <Panel id="node" />
        </Row>
    };
    let make_sheet = |transform: Option<Transform>| {
        StyleSheet::new(vec![
            StyleRule {
                selector: Selector {
                    segments: vec![vec![SelectorPart::Id("root".to_owned())]],
                },
                style: Style {
                    width: Some(rgui_lang::Length::Px(160.0)),
                    height: Some(rgui_lang::Length::Px(80.0)),
                    ..Style::default()
                },
            },
            StyleRule {
                selector: Selector {
                    segments: vec![vec![SelectorPart::Id("node".to_owned())]],
                },
                style: Style {
                    width: Some(rgui_lang::Length::Px(60.0)),
                    height: Some(rgui_lang::Length::Px(30.0)),
                    z_index: Some(ZIndex::Auto),
                    transform,
                    ..Style::default()
                },
            },
        ])
    };

    let without_transform =
        compute_layout(&view_node, &make_sheet(None), RenderTarget::new(160, 80));
    let explicit_zero = compute_layout(
        &view_node,
        &make_sheet(Some(Transform::Translate {
            x: Length::Px(0.0),
            y: Length::Px(0.0),
        })),
        RenderTarget::new(160, 80),
    );
    let baseline = node_by_id(&without_transform, "node");
    let transformed = node_by_id(&explicit_zero, "node");

    assert_eq!(baseline.translate, Point::new(0.0, 0.0));
    assert_eq!(transformed.translate, Point::new(0.0, 0.0));
    assert_eq!(baseline.z_index, ZIndex::Auto);
    assert_eq!(transformed.z_index, ZIndex::Auto);
    assert_eq!(baseline.border_box, transformed.border_box);
    assert_eq!(baseline.content_box, transformed.content_box);
    assert!(!baseline.stacking_context);
    assert!(transformed.stacking_context);
}

#[test]
fn auto_transform_context_is_atomic_and_keeps_descendants_contiguous() {
    let view_node: ViewNode<()> = view! {
        <Row id="root">
            <Panel id="outside_neg" />
            <Column id="ctx">
                <Panel id="ctx_neg" />
                <Panel id="ctx_normal" />
                <Panel id="ctx_pos" />
            </Column>
            <Panel id="outside_pos" />
        </Row>
    };
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("outside_neg".to_owned())]],
            },
            style: style_with_z_index(ZIndex::Integer(-1)),
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("ctx".to_owned())]],
            },
            style: Style {
                z_index: Some(ZIndex::Auto),
                transform: Some(Transform::Translate {
                    x: Length::Px(0.0),
                    y: Length::Px(0.0),
                }),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("ctx_neg".to_owned())]],
            },
            style: style_with_z_index(ZIndex::Integer(-2)),
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("ctx_pos".to_owned())]],
            },
            style: style_with_z_index(ZIndex::Integer(2)),
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("outside_pos".to_owned())]],
            },
            style: style_with_z_index(ZIndex::Integer(3)),
        },
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 120));
    let ctx = node_by_id(&tree, "ctx");
    let ctx_neg = node_by_id(&tree, "ctx_neg");
    let ctx_normal = node_by_id(&tree, "ctx_normal");
    let ctx_pos = node_by_id(&tree, "ctx_pos");
    let outside_neg = node_by_id(&tree, "outside_neg");
    let outside_pos = node_by_id(&tree, "outside_pos");

    assert!(ctx.stacking_context);
    assert_eq!(
        ordered_ids(&tree),
        vec![
            "<root>",
            "outside_neg",
            "ctx",
            "ctx_neg",
            "ctx_normal",
            "ctx_pos",
            "outside_pos",
        ]
    );
    assert!(ctx_neg.stacking_order < ctx_normal.stacking_order);
    assert!(ctx_normal.stacking_order < ctx_pos.stacking_order);
    assert!(outside_neg.stacking_order < ctx.stacking_order);
    assert!(ctx_pos.stacking_order < outside_pos.stacking_order);
    let subtree_min = [ctx, ctx_neg, ctx_normal, ctx_pos]
        .into_iter()
        .map(|node| node.stacking_order)
        .min()
        .unwrap();
    let subtree_max = [ctx, ctx_neg, ctx_normal, ctx_pos]
        .into_iter()
        .map(|node| node.stacking_order)
        .max()
        .unwrap();
    for node in [outside_neg, outside_pos] {
        assert!(!(subtree_min..=subtree_max).contains(&node.stacking_order));
    }
    assert_dense_stacking_order(&tree);
}

#[test]
fn valid_transform_and_integer_z_index_preserve_integer_group_order() {
    let view_node: ViewNode<()> = view! {
        <Row id="root">
            <Panel id="positive_a" />
            <Panel id="normal" />
            <Panel id="negative" />
            <Panel id="positive_transform" />
            <Panel id="positive_larger" />
        </Row>
    };
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("positive_a".to_owned())]],
            },
            style: style_with_z_index(ZIndex::Integer(2)),
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("negative".to_owned())]],
            },
            style: style_with_z_index(ZIndex::Integer(-1)),
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("positive_transform".to_owned())]],
            },
            style: Style {
                z_index: Some(ZIndex::Integer(2)),
                transform: Some(Transform::Translate {
                    x: Length::Px(0.0),
                    y: Length::Px(0.0),
                }),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("positive_larger".to_owned())]],
            },
            style: style_with_z_index(ZIndex::Integer(3)),
        },
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 120));
    assert!(node_by_id(&tree, "positive_a").stacking_context);
    assert!(node_by_id(&tree, "positive_transform").stacking_context);
    assert_eq!(
        ordered_ids(&tree),
        vec![
            "<root>",
            "negative",
            "normal",
            "positive_a",
            "positive_transform",
            "positive_larger",
        ]
    );
}

#[test]
fn fixed_sticky_relative_and_overflow_without_transform_do_not_create_context() {
    let view_node: ViewNode<()> = view! {
        <Row id="root">
            <Panel id="fixed" />
            <Panel id="sticky" />
            <Panel id="relative" />
            <Panel id="hidden" />
            <Panel id="clip" />
        </Row>
    };
    let sheet = style! { "
        .root { width: 240px; height: 120px; }
        .fixed { position: fixed; width: 20px; height: 20px; }
        .sticky { position: sticky; width: 20px; height: 20px; }
        .relative { position: relative; width: 20px; height: 20px; }
        .hidden { overflow: hidden; width: 20px; height: 20px; }
        .clip { overflow: clip; width: 20px; height: 20px; }
    " };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 120));

    for id in ["fixed", "sticky", "relative", "hidden", "clip"] {
        let node = node_by_id(&tree, id);
        assert!(
            !node.stacking_context,
            "{id} unexpectedly created a context"
        );
        assert_eq!(node.z_index, ZIndex::Auto);
    }
}

#[test]
fn extreme_z_index_and_clipped_invisible_nodes_keep_deterministic_metadata() {
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("root".to_owned())]],
            },
            style: Style {
                align_items: Some(rgui_lang::AlignItems::FlexStart),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("clip".to_owned())]],
            },
            style: Style {
                width: Some(rgui_lang::Length::Px(100.0)),
                height: Some(rgui_lang::Length::Px(100.0)),
                overflow: Some(Overflow::Hidden),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("spacer".to_owned())]],
            },
            style: Style {
                width: Some(rgui_lang::Length::Px(120.0)),
                height: Some(rgui_lang::Length::Px(20.0)),
                flex_shrink: Some(0.0),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("min".to_owned())]],
            },
            style: style_with_z_index(ZIndex::Integer(i32::MIN)),
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Id("max".to_owned())]],
            },
            style: style_with_z_index(ZIndex::Integer(i32::MAX)),
        },
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(
        ViewNode::new(Tag::Row).id("clip").extend_child(vec![
            ViewNode::new(Tag::Panel).id("spacer"),
            ViewNode::new(Tag::Panel).id("min"),
            ViewNode::new(Tag::Panel).id("max"),
        ]),
    );
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let min = node_by_id(&tree, "min");
    let max = node_by_id(&tree, "max");

    assert_eq!(min.z_index, ZIndex::Integer(i32::MIN));
    assert!(min.stacking_context);
    assert!(!min.visible);
    assert_eq!(max.z_index, ZIndex::Integer(i32::MAX));
    assert!(max.stacking_context);
    assert!(!max.visible);
    assert_ne!(min.stacking_order, max.stacking_order);
    assert_eq!(
        ordered_ids(&tree),
        ordered_ids(&compute_layout(
            &view_node,
            &sheet,
            RenderTarget::new(320, 200)
        ))
    );

    let display_list = tree.display_list();
    for target in [min, max] {
        assert!(!display_list.commands.iter().any(|command| match command {
            DrawCommand::FillRect(fill) => fill.rect == target.border_box,
            DrawCommand::StrokeRect(stroke) => stroke.rect == target.border_box,
        }));
        assert_ne!(
            tree.hit_test(Point::new(
                target.border_box.x + 1.0,
                target.border_box.y + 1.0
            )),
            Some(target.id)
        );
    }
}

#[test]
fn groups_negative_normal_positive_inside_root_context() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Panel).id("normal_first"),
        ViewNode::new(Tag::Panel).id("positive_ten"),
        ViewNode::new(Tag::Panel).id("negative_one"),
        ViewNode::new(Tag::Panel).id("zero"),
        ViewNode::new(Tag::Panel).id("negative_ten"),
        ViewNode::new(Tag::Panel).id("normal_second"),
        ViewNode::new(Tag::Panel).id("positive_one"),
        ViewNode::new(Tag::Panel).id("negative_tie"),
    ]);
    let sheet = sheet_for(&[
        ("normal_first", None),
        ("positive_ten", Some(ZIndex::Integer(10))),
        ("negative_one", Some(ZIndex::Integer(-1))),
        ("zero", Some(ZIndex::Integer(0))),
        ("negative_ten", Some(ZIndex::Integer(-10))),
        ("normal_second", Some(ZIndex::Auto)),
        ("positive_one", Some(ZIndex::Integer(1))),
        ("negative_tie", Some(ZIndex::Integer(-1))),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_eq!(
        ordered_ids(&tree),
        vec![
            "<root>",
            "negative_ten",
            "negative_one",
            "negative_tie",
            "normal_first",
            "zero",
            "normal_second",
            "positive_one",
            "positive_ten",
        ]
    );
}

#[test]
fn same_z_index_and_normal_flow_use_source_preorder() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Panel).id("auto_a"),
        ViewNode::new(Tag::Panel).id("zero_a"),
        ViewNode::new(Tag::Panel).id("auto_b"),
        ViewNode::new(Tag::Panel).id("zero_b"),
        ViewNode::new(Tag::Panel).id("pos_two_a"),
        ViewNode::new(Tag::Panel).id("pos_two_b"),
        ViewNode::new(Tag::Panel).id("neg_two_a"),
        ViewNode::new(Tag::Panel).id("neg_two_b"),
        ViewNode::new(Tag::Panel).id("neg_three"),
        ViewNode::new(Tag::Panel).id("pos_small"),
    ]);
    let sheet = sheet_for(&[
        ("auto_a", Some(ZIndex::Auto)),
        ("zero_a", Some(ZIndex::Integer(0))),
        ("auto_b", None),
        ("zero_b", Some(ZIndex::Integer(0))),
        ("pos_two_a", Some(ZIndex::Integer(2))),
        ("pos_two_b", Some(ZIndex::Integer(2))),
        ("neg_two_a", Some(ZIndex::Integer(-2))),
        ("neg_two_b", Some(ZIndex::Integer(-2))),
        ("neg_three", Some(ZIndex::Integer(-3))),
        ("pos_small", Some(ZIndex::Integer(1))),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_eq!(
        ordered_ids(&tree),
        vec![
            "<root>",
            "neg_three",
            "neg_two_a",
            "neg_two_b",
            "auto_a",
            "zero_a",
            "auto_b",
            "zero_b",
            "pos_small",
            "pos_two_a",
            "pos_two_b",
        ]
    );
}

#[test]
fn explicit_context_self_precedes_negative_descendants_and_stays_atomic() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Panel).id("outer_normal_a"),
        ViewNode::new(Tag::Row).id("ctx").extend_child(vec![
            ViewNode::new(Tag::Panel).id("inner_neg"),
            ViewNode::new(Tag::Panel).id("inner_normal"),
            ViewNode::new(Tag::Panel).id("inner_pos"),
        ]),
        ViewNode::new(Tag::Panel).id("outer_pos3"),
        ViewNode::new(Tag::Panel).id("outer_neg5"),
        ViewNode::new(Tag::Panel).id("outer_normal_b"),
        ViewNode::new(Tag::Panel).id("outer_pos20"),
    ]);
    let sheet = sheet_for(&[
        ("outer_normal_a", Some(ZIndex::Auto)),
        ("ctx", Some(ZIndex::Integer(10))),
        ("inner_neg", Some(ZIndex::Integer(-100))),
        ("inner_normal", None),
        ("inner_pos", Some(ZIndex::Integer(100))),
        ("outer_pos3", Some(ZIndex::Integer(3))),
        ("outer_neg5", Some(ZIndex::Integer(-5))),
        ("outer_normal_b", None),
        ("outer_pos20", Some(ZIndex::Integer(20))),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_eq!(
        ordered_ids(&tree),
        vec![
            "<root>",
            "outer_neg5",
            "outer_normal_a",
            "outer_normal_b",
            "outer_pos3",
            "ctx",
            "inner_neg",
            "inner_normal",
            "inner_pos",
            "outer_pos20",
        ]
    );
}

#[test]
fn integer_zero_context_is_atomic_in_normal_flow() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Row).id("a_zero").extend_child(vec![
            ViewNode::new(Tag::Panel).id("a_pos5"),
            ViewNode::new(Tag::Panel).id("a_auto"),
        ]),
        ViewNode::new(Tag::Panel).id("b_auto"),
        ViewNode::new(Tag::Panel).id("c_pos1"),
    ]);
    let sheet = sheet_for(&[
        ("a_zero", Some(ZIndex::Integer(0))),
        ("a_pos5", Some(ZIndex::Integer(5))),
        ("a_auto", Some(ZIndex::Auto)),
        ("b_auto", None),
        ("c_pos1", Some(ZIndex::Integer(1))),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_eq!(
        ordered_ids(&tree),
        vec!["<root>", "a_zero", "a_auto", "a_pos5", "b_auto", "c_pos1"]
    );
}

#[test]
fn auto_ancestor_does_not_block_descendants_in_nearest_context() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Row).id("auto_parent").extend_child(vec![
            ViewNode::new(Tag::Panel).id("pos5"),
            ViewNode::new(Tag::Panel).id("neg5"),
            ViewNode::new(Tag::Panel).id("auto_inside"),
        ]),
        ViewNode::new(Tag::Panel).id("auto_sibling_b"),
    ]);
    let sheet = sheet_for(&[
        ("auto_parent", Some(ZIndex::Auto)),
        ("pos5", Some(ZIndex::Integer(5))),
        ("neg5", Some(ZIndex::Integer(-5))),
        ("auto_inside", None),
        ("auto_sibling_b", Some(ZIndex::Auto)),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_eq!(
        ordered_ids(&tree),
        vec![
            "<root>",
            "neg5",
            "auto_parent",
            "auto_inside",
            "auto_sibling_b",
            "pos5",
        ]
    );
}

#[test]
fn negative_descendant_cannot_escape_nearest_explicit_context() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Panel).id("neg_root"),
        ViewNode::new(Tag::Row).id("outer_ctx").extend_child(
            ViewNode::new(Tag::Row)
                .id("auto_mid")
                .extend_child(ViewNode::new(Tag::Panel).id("neg_deep")),
        ),
        ViewNode::new(Tag::Panel).id("pos_root10"),
    ]);
    let sheet = sheet_for(&[
        ("neg_root", Some(ZIndex::Integer(-1))),
        ("outer_ctx", Some(ZIndex::Integer(2))),
        ("auto_mid", Some(ZIndex::Auto)),
        ("neg_deep", Some(ZIndex::Integer(-50))),
        ("pos_root10", Some(ZIndex::Integer(10))),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_eq!(
        ordered_ids(&tree),
        vec![
            "<root>",
            "neg_root",
            "outer_ctx",
            "neg_deep",
            "auto_mid",
            "pos_root10",
        ]
    );
}

#[test]
fn root_extreme_z_index_only_changes_root_metadata() {
    let view_node = root_and_children_view();
    let baseline_sheet = sheet_for(&[("root", None)]);
    let baseline_tree = compute_layout(&view_node, &baseline_sheet, RenderTarget::new(320, 200));
    let baseline_order = ordered_ids(&baseline_tree);
    let baseline_child_orders: Vec<u32> = ["first", "second", "third"]
        .iter()
        .map(|id| node_by_id(&baseline_tree, id).stacking_order)
        .collect();

    for extreme in [i32::MIN, i32::MAX] {
        let sheet = sheet_for(&[("root", Some(ZIndex::Integer(extreme)))]);
        let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
        let root = tree.node(tree.root()).unwrap();
        assert!(root.stacking_context);
        assert_eq!(root.z_index, ZIndex::Integer(extreme));
        assert_eq!(ordered_ids(&tree), baseline_order);
        let child_orders: Vec<u32> = ["first", "second", "third"]
            .iter()
            .map(|id| node_by_id(&tree, id).stacking_order)
            .collect();
        assert_eq!(child_orders, baseline_child_orders);
    }
}

#[test]
fn all_auto_matches_original_preorder_and_repeat_computation_is_deterministic() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Row).id("branch").extend_child(vec![
            ViewNode::new(Tag::Panel).id("leaf_a"),
            ViewNode::new(Tag::Panel).id("leaf_b"),
        ]),
        ViewNode::new(Tag::Panel).id("sibling").class_str("ordered"),
    ]);
    let default_sheet = sheet_for(&[("ordered", None)]);
    let default_tree = compute_layout(&view_node, &default_sheet, RenderTarget::new(320, 200));
    assert_eq!(
        ordered_ids(&default_tree),
        vec!["<root>", "branch", "leaf_a", "leaf_b", "sibling"]
    );
    for node in default_tree.nodes() {
        assert_eq!(node.stacking_order, node.id.index() as u32);
    }

    let explicit_auto_sheet = sheet_for(&[
        ("root", Some(ZIndex::Auto)),
        ("branch", Some(ZIndex::Auto)),
        ("leaf_a", Some(ZIndex::Auto)),
        ("leaf_b", Some(ZIndex::Auto)),
        ("sibling", Some(ZIndex::Auto)),
    ]);
    let explicit_auto_tree = compute_layout(
        &view_node,
        &explicit_auto_sheet,
        RenderTarget::new(320, 200),
    );
    assert_eq!(default_tree, explicit_auto_tree);
    assert_eq!(
        default_tree.display_list(),
        explicit_auto_tree.display_list()
    );
    for point in [
        Point::new(0.0, 0.0),
        Point::new(10.0, 10.0),
        Point::new(160.0, 10.0),
        Point::new(260.0, 10.0),
        Point::new(319.0, 199.0),
        Point::new(320.0, 0.0),
        Point::new(-1.0, 0.0),
        Point::new(f32::NAN, 1.0),
    ] {
        assert_eq!(
            default_tree.hit_test(point),
            explicit_auto_tree.hit_test(point)
        );
    }

    let nested_sheet = StyleSheet::merge([
        sheet_for(&[
            ("root", Some(ZIndex::Auto)),
            ("branch", Some(ZIndex::Integer(2))),
            ("leaf_a", Some(ZIndex::Integer(3))),
            ("leaf_b", Some(ZIndex::Integer(3))),
            ("sibling", Some(ZIndex::Integer(1))),
        ]),
        StyleSheet::new(vec![StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Class("ordered".to_owned())]],
            },
            style: Style {
                order: Some(1),
                ..Style::default()
            },
        }]),
    ]);
    let first = compute_layout(&view_node, &nested_sheet, RenderTarget::new(320, 200));
    let second = compute_layout(&view_node, &nested_sheet, RenderTarget::new(320, 200));
    assert_eq!(first, second);
    assert_eq!(
        ordered_ids(&first),
        vec!["<root>", "sibling", "branch", "leaf_a", "leaf_b"]
    );
}

#[test]
fn flex_order_changes_coordinates_without_changing_same_z_index_tie_order() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Panel).id("first"),
        ViewNode::new(Tag::Panel).id("second"),
    ]);

    for shared_z in [None, Some(ZIndex::Integer(2))] {
        let sheet_with_order = |second_order: Option<i32>| {
            StyleSheet::new(vec![
                StyleRule {
                    selector: Selector {
                        segments: vec![vec![SelectorPart::Id("root".to_owned())]],
                    },
                    style: Style {
                        width: Some(rgui_lang::Length::Px(200.0)),
                        height: Some(rgui_lang::Length::Px(100.0)),
                        ..Style::default()
                    },
                },
                StyleRule {
                    selector: Selector {
                        segments: vec![vec![SelectorPart::Id("first".to_owned())]],
                    },
                    style: Style {
                        width: Some(rgui_lang::Length::Px(40.0)),
                        height: Some(rgui_lang::Length::Px(20.0)),
                        flex_shrink: Some(0.0),
                        z_index: shared_z,
                        ..Style::default()
                    },
                },
                StyleRule {
                    selector: Selector {
                        segments: vec![vec![SelectorPart::Id("second".to_owned())]],
                    },
                    style: Style {
                        width: Some(rgui_lang::Length::Px(40.0)),
                        height: Some(rgui_lang::Length::Px(20.0)),
                        flex_shrink: Some(0.0),
                        order: second_order,
                        z_index: shared_z,
                        ..Style::default()
                    },
                },
            ])
        };

        let baseline = compute_layout(
            &view_node,
            &sheet_with_order(None),
            RenderTarget::new(320, 200),
        );
        let reordered = compute_layout(
            &view_node,
            &sheet_with_order(Some(-1)),
            RenderTarget::new(320, 200),
        );
        let base_first = node_by_id(&baseline, "first");
        let base_second = node_by_id(&baseline, "second");
        let moved_first = node_by_id(&reordered, "first");
        let moved_second = node_by_id(&reordered, "second");

        assert!(base_first.border_box.x < base_second.border_box.x);
        assert!(moved_second.border_box.x < moved_first.border_box.x);
        assert_eq!(base_first.border_box.x, moved_second.border_box.x);
        assert_eq!(base_second.border_box.x, moved_first.border_box.x);
        assert!(moved_first.stacking_order < moved_second.stacking_order);
    }
}

#[test]
fn z_index_changes_preserve_geometry_structure_clipping_and_flex_order() {
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="first" class="item first" />
            <Panel id="second" class="item second" />
            <Row id="clip" class="clip">
                <Panel id="clipped" class="clipped" />
            </Row>
        </Row>
    };
    let baseline_sheet = style! { "
        .root { width: 240px; height: 100px; align-items: flex-start; }
        .item { width: 50px; height: 40px; flex-shrink: 0; }
        .first { order: 2; }
        .second { order: 0; }
        .clip { width: 30px; height: 30px; overflow: hidden; flex-shrink: 0; }
        .clipped { width: 70px; height: 20px; flex-shrink: 0; }
    " };
    let baseline = compute_layout(&view_node, &baseline_sheet, RenderTarget::new(240, 100));

    let base_first = node_by_id(&baseline, "first");
    let base_second = node_by_id(&baseline, "second");
    let base_clip = node_by_id(&baseline, "clip");
    let base_clipped = node_by_id(&baseline, "clipped");
    assert!(base_second.border_box.x < base_clip.border_box.x);
    assert!(base_clip.border_box.x < base_first.border_box.x);
    assert_eq!(
        base_clipped.border_box,
        rgui_graphics_core::Rect::new(50.0, 0.0, 70.0, 20.0)
    );
    assert_eq!(
        base_clipped.clip_rect,
        rgui_graphics_core::Rect::new(50.0, 0.0, 30.0, 30.0)
    );
    assert!(base_clipped.visible);

    let reordered_sheet = StyleSheet::merge([
        baseline_sheet.clone(),
        sheet_for(&[
            ("root", Some(ZIndex::Integer(-5))),
            ("first", Some(ZIndex::Integer(3))),
            ("second", Some(ZIndex::Integer(-2))),
            ("clip", Some(ZIndex::Integer(2))),
            ("clipped", Some(ZIndex::Integer(999))),
        ]),
    ]);
    let changed = compute_layout(&view_node, &reordered_sheet, RenderTarget::new(240, 100));
    assert_same_non_stacking_fields(&baseline, &changed);

    let changed_first = node_by_id(&changed, "first");
    let changed_second = node_by_id(&changed, "second");
    let changed_clip = node_by_id(&changed, "clip");
    let changed_clipped = node_by_id(&changed, "clipped");
    assert_eq!(changed_first.border_box, base_first.border_box);
    assert_eq!(changed_second.border_box, base_second.border_box);
    assert_eq!(changed_clip.border_box, base_clip.border_box);
    assert_eq!(changed_clipped.border_box, base_clipped.border_box);
    assert_eq!(changed_first.z_index, ZIndex::Integer(3));
    assert_eq!(changed_second.z_index, ZIndex::Integer(-2));
    assert_eq!(changed_clip.z_index, ZIndex::Integer(2));
    assert_eq!(changed_clipped.z_index, ZIndex::Integer(999));
    assert!(changed_first.stacking_context);
    assert!(changed_second.stacking_context);
    assert!(changed_clip.stacking_context);
    assert!(changed_clipped.stacking_context);
}

#[test]
fn stacking_order_is_unique_and_contiguous_across_nested_contexts() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Panel).id("neg_min"),
        ViewNode::new(Tag::Row).id("ctx").extend_child(vec![
            ViewNode::new(Tag::Panel).id("inner_neg"),
            ViewNode::new(Tag::Panel).id("inner_pos"),
            ViewNode::new(Tag::Panel).id("inner_auto"),
        ]),
        ViewNode::new(Tag::Row)
            .id("zero")
            .extend_child(ViewNode::new(Tag::Panel).id("zero_high")),
        ViewNode::new(Tag::Panel).id("pos_max"),
        ViewNode::new(Tag::Panel).id("auto_tail"),
    ]);
    let sheet = sheet_for(&[
        ("neg_min", Some(ZIndex::Integer(i32::MIN))),
        ("ctx", Some(ZIndex::Integer(5))),
        ("inner_neg", Some(ZIndex::Integer(i32::MIN))),
        ("inner_pos", Some(ZIndex::Integer(i32::MAX))),
        ("inner_auto", Some(ZIndex::Auto)),
        ("zero", Some(ZIndex::Integer(0))),
        ("zero_high", Some(ZIndex::Integer(100))),
        ("pos_max", Some(ZIndex::Integer(i32::MAX))),
        ("auto_tail", None),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_eq!(tree.nodes().len(), 10);
    assert_dense_stacking_order(&tree);
    assert_eq!(
        ordered_ids(&tree),
        vec![
            "<root>",
            "neg_min",
            "zero",
            "zero_high",
            "auto_tail",
            "ctx",
            "inner_neg",
            "inner_auto",
            "inner_pos",
            "pos_max",
        ]
    );
}

#[test]
fn high_z_index_clipping_keeps_uncovered_low_layers_drawable_and_hittable() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .wrap { width: 0px; height: 0px; flex-shrink: 0; }
        .low { width: 80px; height: 80px; flex-shrink: 0; background-color: #00ff00; }
        .clip { width: 40px; height: 40px; overflow: hidden; flex-shrink: 0; }
        .high { width: 60px; height: 60px; flex-shrink: 0; background-color: #ffff00; z-index: 10; }
        .spacer { width: 60px; height: 20px; flex-shrink: 0; }
        .hidden-high { width: 40px; height: 40px; flex-shrink: 0; background-color: #ff0000; z-index: 20; }
        .offscreen-spacer { width: 200px; height: 20px; flex-shrink: 0; }
        .offscreen-high { width: 40px; height: 40px; flex-shrink: 0; background-color: #0000ff; z-index: 30; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="wrap"><Panel id="low" class="low" /></Row>
            <Row class="wrap">
                <Row id="clip" class="clip">
                    <Panel id="high" class="high" />
                    <Panel class="spacer" />
                    <Panel id="hidden_high" class="hidden-high" />
                </Row>
            </Row>
            <Panel class="offscreen-spacer" />
            <Panel id="offscreen_high" class="offscreen-high" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let low = node_by_id(&tree, "low");
    let high = node_by_id(&tree, "high");
    let hidden_high = node_by_id(&tree, "hidden_high");
    let offscreen_high = node_by_id(&tree, "offscreen_high");

    assert!(low.visible);
    assert!(high.visible);
    assert_eq!(
        high.clip_rect,
        rgui_graphics_core::Rect::new(0.0, 0.0, 40.0, 40.0)
    );
    assert!(!hidden_high.visible);
    assert!(!offscreen_high.visible);

    let list = tree.display_list();
    let low_command = list.commands.iter().find_map(|command| match command {
        DrawCommand::FillRect(fill) if fill.rect == low.border_box => Some(fill),
        _ => None,
    });
    let high_command = list.commands.iter().find_map(|command| match command {
        DrawCommand::FillRect(fill) if fill.rect == high.border_box => Some(fill),
        _ => None,
    });
    assert!(low_command.is_some());
    assert_eq!(
        high_command.and_then(|fill| fill.clip.clone()),
        Some(Clip::new(high.clip_rect))
    );
    for target in [hidden_high, offscreen_high] {
        assert!(!list.commands.iter().any(|command| match command {
            DrawCommand::FillRect(fill) => fill.rect == target.border_box,
            DrawCommand::StrokeRect(stroke) => stroke.rect == target.border_box,
        }));
    }

    assert_eq!(tree.hit_test(Point::new(20.0, 20.0)), Some(high.id));
    assert_eq!(tree.hit_test(Point::new(50.0, 50.0)), Some(low.id));
    assert_eq!(tree.hit_test(Point::new(70.0, 30.0)), Some(low.id));
    assert_eq!(tree.hit_test(Point::new(10.0, 60.0)), Some(low.id));
    assert_eq!(tree.hit_test(Point::new(150.0, 30.0)), Some(tree.root()));
    assert_eq!(tree.hit_test(Point::new(205.0, 10.0)), None);
}

#[test]
fn relative_positioning_preserves_stacking_metadata_and_order() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Row)
            .class_str("slot")
            .extend_child(ViewNode::new(Tag::Panel).id("neg").class_str("box neg")),
        ViewNode::new(Tag::Row).class_str("slot").extend_child(
            ViewNode::new(Tag::Row)
                .id("ctx")
                .class_str("box ctx")
                .extend_child(vec![
                    ViewNode::new(Tag::Panel)
                        .id("inner_low")
                        .class_str("inner inner_low"),
                    ViewNode::new(Tag::Panel)
                        .id("inner_high")
                        .class_str("inner inner_high"),
                ]),
        ),
        ViewNode::new(Tag::Row)
            .class_str("slot")
            .extend_child(ViewNode::new(Tag::Panel).id("pos").class_str("box pos")),
        ViewNode::new(Tag::Row)
            .class_str("slot")
            .extend_child(ViewNode::new(Tag::Panel).id("auto").class_str("box auto")),
    ]);
    let baseline_sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .slot { width: 0px; height: 80px; flex-shrink: 0; }
        .box { width: 60px; height: 60px; flex-shrink: 0; }
        .inner { width: 20px; height: 20px; flex-shrink: 0; }
        .neg { z-index: -2; background-color: #0000ff; }
        .ctx { z-index: 1; }
        .inner_low { z-index: -1; }
        .inner_high { z-index: 2; }
        .pos { z-index: 3; background-color: #ff0000; }
        .auto { background-color: #00ff00; }
    " };
    let positioned_sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .slot { width: 0px; height: 80px; flex-shrink: 0; }
        .box { width: 60px; height: 60px; flex-shrink: 0; }
        .inner { width: 20px; height: 20px; flex-shrink: 0; }
        .neg { z-index: -2; position: relative; left: 15px; top: 5px; background-color: #0000ff; }
        .ctx { z-index: 1; position: relative; left: 25px; top: 10px; }
        .inner_low { z-index: -1; position: relative; left: 5px; top: 5px; }
        .inner_high { z-index: 2; position: relative; left: 8px; top: 8px; }
        .pos { z-index: 3; position: relative; left: 30px; top: 15px; background-color: #ff0000; }
        .auto { position: relative; left: 10px; top: 12px; background-color: #00ff00; }
    " };
    let baseline = compute_layout(&view_node, &baseline_sheet, RenderTarget::new(200, 120));
    let positioned = compute_layout(&view_node, &positioned_sheet, RenderTarget::new(200, 120));

    assert_eq!(baseline.nodes().len(), positioned.nodes().len());
    for (left, right) in baseline.nodes().iter().zip(positioned.nodes()) {
        assert_eq!(left.id, right.id);
        assert_eq!(left.parent, right.parent);
        assert_eq!(left.children, right.children);
        assert_eq!(left.tag, right.tag);
        assert_eq!(left.source_id, right.source_id);
        assert_eq!(left.source_path, right.source_path);
        assert_eq!(left.z_index, right.z_index);
        assert_eq!(left.stacking_context, right.stacking_context);
        assert_eq!(left.stacking_order, right.stacking_order);
    }
    assert_eq!(ordered_ids(&baseline), ordered_ids(&positioned));
    assert_eq!(ordered_ids(&positioned).first(), Some(&"<root>"));

    let neg = node_by_id(&positioned, "neg");
    let pos = node_by_id(&positioned, "pos");
    let auto = node_by_id(&positioned, "auto");
    assert_eq!(node_by_id(&baseline, "neg").border_box.x, 0.0);
    assert_eq!(neg.border_box.x, 15.0);
    assert_eq!(pos.border_box.x, 30.0);
    assert_eq!(auto.border_box.x, 10.0);
    assert_eq!(neg.z_index, ZIndex::Integer(-2));
    assert_eq!(pos.z_index, ZIndex::Integer(3));
    assert_eq!(auto.z_index, ZIndex::Auto);
    assert_eq!(auto.position, Position::Relative);
    assert!(!auto.stacking_context);
    assert!(neg.stacking_context);
    assert!(pos.stacking_context);
    assert!(neg.stacking_order < pos.stacking_order);
}
