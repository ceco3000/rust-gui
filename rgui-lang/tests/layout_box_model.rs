use rgui_graphics_core::{Clip, Color, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, AlignContent, AlignItems, BoxSizing, FlexWrap, LayoutNode,
    LayoutTree, Length, Selector, SelectorPart, Style, StyleRule, StyleSheet, Tag, ViewNode,
};

fn rule(parts: Vec<SelectorPart>, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![parts],
        },
        style,
    }
}

fn approx_eq(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() <= 1e-3
}

fn assert_rect_approx(actual: Rect, expected: Rect) {
    assert!(
        approx_eq(actual.x, expected.x)
            && approx_eq(actual.y, expected.y)
            && approx_eq(actual.width, expected.width)
            && approx_eq(actual.height, expected.height),
        "expected {expected:?}, got {actual:?}"
    );
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn assert_geometry_safe_and_content_contained(tree: &LayoutTree) {
    for node in tree.nodes() {
        for rect in [node.border_box, node.content_box, node.clip_rect] {
            assert!(rect.x.is_finite());
            assert!(rect.y.is_finite());
            assert!(rect.width.is_finite());
            assert!(rect.height.is_finite());
            assert!(rect.right().is_finite());
            assert!(rect.bottom().is_finite());
            assert!(rect.width >= 0.0);
            assert!(rect.height >= 0.0);
        }
        if node.content_polygon.area() > 0.0 {
            assert!(node.content_box.x >= node.border_box.x - 1e-3);
            assert!(node.content_box.y >= node.border_box.y - 1e-3);
            assert!(node.content_box.right() <= node.border_box.right() + 1e-3);
            assert!(node.content_box.bottom() <= node.border_box.bottom() + 1e-3);
        }
    }
}

#[test]
fn display_list_and_hit_test_share_content_box_percent_layout_geometry() {
    let sheet = style! { "
        .root { width: 240px; height: 120px; padding: 10px; column-gap: 10px; row-gap: 8px; align-items: flex-start; background-color: #0f172a; }
        .item { box-sizing: content-box; width: 50%; height: 40px; padding: 5px; background-color: #2563eb; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="item" class="item" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 120));
    let item = node_by_id(&tree, "item");
    assert_eq!(item.border_box, Rect::new(10.0, 10.0, 120.0, 50.0));
    assert_eq!(item.content_box, Rect::new(15.0, 15.0, 110.0, 40.0));
    let point = Point::new(item.border_box.x + 1.0, item.border_box.y + 1.0);
    assert_eq!(tree.hit_test(point), Some(item.id));
    let display_list = tree.display_list();
    let fill = display_list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == Color::rgb(37, 99, 235) => Some(fill),
            _ => None,
        })
        .unwrap();
    assert_eq!(fill.rect, item.local_border_box);
    assert_eq!(fill.affine, item.local_to_final);
    assert_eq!(
        fill.clip,
        Some(Clip::from_polygon(
            item.clip_rect,
            item.clip_polygon.clone()
        ))
    );
}

#[test]
fn invalid_percentages_non_finite_lengths_and_zero_containers_are_safe_and_deterministic() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Id("root".to_owned())],
            Style {
                width: Some(Length::Percent(f32::NAN)),
                height: Some(Length::Px(f32::INFINITY)),
                min_width: Some(Length::Percent(-25.0)),
                max_width: Some(Length::Percent(f32::MAX)),
                min_height: Some(Length::Px(-10.0)),
                max_height: Some(Length::Px(f32::MAX)),
                padding: Some(16.0),
                gap: Some(Length::Percent(f32::NAN)),
                row_gap: Some(Length::Px(f32::NEG_INFINITY)),
                column_gap: Some(Length::Percent(-25.0)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("child".to_owned())],
            Style {
                width: Some(Length::Px(f32::INFINITY)),
                height: Some(Length::Percent(f32::NAN)),
                min_width: Some(Length::Percent(-25.0)),
                max_width: Some(Length::Px(f32::NAN)),
                min_height: Some(Length::Px(f32::NEG_INFINITY)),
                max_height: Some(Length::Percent(f32::MAX)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row)
        .id("root")
        .extend_child(ViewNode::new(Tag::Panel).id("child"));
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(0, 0));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(0, 0));
    assert_eq!(first.nodes().len(), 2);
    assert_eq!(first, second);
    assert_geometry_safe_and_content_contained(&first);
    assert_eq!(
        node_by_id(&first, "root").border_box,
        Rect::new(0.0, 0.0, 0.0, 0.0)
    );
    assert_eq!(
        node_by_id(&first, "child").border_box,
        Rect::new(0.0, 0.0, 0.0, 0.0)
    );

    let empty_view: ViewNode<()> = ViewNode::new(Tag::Column).id("empty");
    let empty_sheet = StyleSheet::new(vec![rule(
        vec![SelectorPart::Id("empty".to_owned())],
        Style {
            width: Some(Length::Percent(f32::MAX)),
            height: Some(Length::Percent(f32::MAX)),
            row_gap: Some(Length::Percent(f32::MAX)),
            column_gap: Some(Length::Px(f32::INFINITY)),
            flex_wrap: Some(FlexWrap::Wrap),
            ..Style::default()
        },
    )]);
    let empty_first = compute_layout(&empty_view, &empty_sheet, RenderTarget::new(0, 0));
    let empty_second = compute_layout(&empty_view, &empty_sheet, RenderTarget::new(0, 0));
    assert_eq!(empty_first.nodes().len(), 1);
    assert_eq!(empty_first, empty_second);
    assert_geometry_safe_and_content_contained(&empty_first);
    assert!(empty_first.children(empty_first.root()).unwrap().is_empty());
}

#[test]
fn oversized_percentages_content_box_clamping_and_extreme_gaps_are_bounded_and_deterministic() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Id("root".to_owned())],
            Style {
                width: Some(Length::Percent(150.0)),
                height: Some(Length::Percent(150.0)),
                padding: Some(8.0),
                row_gap: Some(Length::Percent(f32::MAX)),
                column_gap: Some(Length::Percent(125.0)),
                flex_wrap: Some(FlexWrap::Wrap),
                align_items: Some(AlignItems::FlexStart),
                align_content: Some(AlignContent::FlexStart),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("wide".to_owned())],
            Style {
                width: Some(Length::Percent(200.0)),
                height: Some(Length::Px(20.0)),
                flex_shrink: Some(0.0),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("huge".to_owned())],
            Style {
                width: Some(Length::Percent(f32::MAX)),
                height: Some(Length::Px(20.0)),
                flex_shrink: Some(0.0),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("clamped".to_owned())],
            Style {
                width: Some(Length::Percent(50.0)),
                height: Some(Length::Percent(50.0)),
                min_width: Some(Length::Px(-1.0)),
                max_width: Some(Length::Percent(10.0)),
                box_sizing: Some(BoxSizing::ContentBox),
                padding: Some(6.0),
                flex_shrink: Some(0.0),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Panel).id("wide"),
        ViewNode::new(Tag::Panel).id("huge"),
        ViewNode::new(Tag::Panel).id("clamped"),
    ]);
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_eq!(first.nodes().len(), 4);
    assert_eq!(first, second);
    assert_geometry_safe_and_content_contained(&first);

    let root = node_by_id(&first, "root");
    assert_rect_approx(root.border_box, Rect::new(0.0, 0.0, 480.0, 300.0));
    assert_rect_approx(root.content_box, Rect::new(8.0, 8.0, 464.0, 284.0));

    let wide = node_by_id(&first, "wide");
    assert_rect_approx(wide.border_box, Rect::new(8.0, 8.0, 928.0, 20.0));

    let huge = node_by_id(&first, "huge");
    assert_eq!(huge.local_border_box.x, 0.0);
    assert_eq!(huge.local_border_box.y, 0.0);
    assert!(huge.local_border_box.width > 1.0e30);
    assert_eq!(huge.local_border_box.height, 20.0);
    assert!(huge.border_box.width.is_finite());
    assert_eq!(huge.border_box, huge.border_polygon.bounds());
    assert_eq!(huge.content_box, huge.content_polygon.bounds());
    assert_eq!(huge.local_to_final.tx, 8.0);
    assert!([
        huge.local_to_final.a,
        huge.local_to_final.b,
        huge.local_to_final.c,
        huge.local_to_final.d,
        huge.local_to_final.tx,
        huge.local_to_final.ty,
    ]
    .into_iter()
    .all(f32::is_finite));
    assert!(!huge.visible);

    let clamped = node_by_id(&first, "clamped");
    assert_rect_approx(clamped.local_border_box, Rect::new(0.0, 0.0, 46.4, 154.0));
    assert_rect_approx(clamped.local_content_box, Rect::new(6.0, 6.0, 34.4, 142.0));
    assert_eq!(clamped.local_to_final.tx, 8.0);
    assert!([
        clamped.local_to_final.a,
        clamped.local_to_final.b,
        clamped.local_to_final.c,
        clamped.local_to_final.d,
        clamped.local_to_final.tx,
        clamped.local_to_final.ty,
    ]
    .into_iter()
    .all(f32::is_finite));
    assert_eq!(clamped.border_box, clamped.border_polygon.bounds());
    assert_eq!(clamped.content_box, clamped.content_polygon.bounds());
    assert!(!clamped.visible);
}

#[test]
fn root_lengths_and_constraints_resolve_against_target_viewport_per_physical_axis() {
    let sheet = style! { "
        .root { width: 50%; height: 25%; min-width: 180px; max-width: 90%; }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root" /> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    assert_rect_approx(root.border_box, Rect::new(0.0, 0.0, 180.0, 50.0));
}

#[test]
fn child_percent_lengths_resolve_against_parent_content_box_without_swapping_axes() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; padding: 10px; align-items: flex-start; }
        .child { width: 50%; height: 50%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel id="child" class="child" />
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    assert_rect_approx(
        node_by_id(&tree, "child").border_box,
        Rect::new(10.0, 10.0, 90.0, 40.0),
    );
}

#[test]
fn row_parent_percent_lengths_keep_physical_axes() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; padding: 10px; align-items: flex-start; }
        .child { width: 50%; height: 50%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="child" class="child" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    assert_rect_approx(
        node_by_id(&tree, "child").border_box,
        Rect::new(10.0, 10.0, 90.0, 40.0),
    );
}

#[test]
fn content_box_explicit_size_adds_padding_before_border_box_constraints() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .box { box-sizing: content-box; width: 100px; height: 40px; padding: 10px; }
        .clamped { box-sizing: content-box; width: 100px; height: 40px; padding: 10px; max-width: 90px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="box" class="box" />
            <Panel id="clamped" class="clamped" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let box_node = node_by_id(&tree, "box");
    assert_rect_approx(box_node.border_box, Rect::new(0.0, 0.0, 120.0, 60.0));
    assert_rect_approx(box_node.content_box, Rect::new(10.0, 10.0, 100.0, 40.0));

    let clamped = node_by_id(&tree, "clamped");
    assert_rect_approx(clamped.border_box, Rect::new(120.0, 0.0, 90.0, 60.0));
    assert_rect_approx(clamped.content_box, Rect::new(130.0, 10.0, 70.0, 40.0));
}

#[test]
fn auto_sizes_are_identical_for_both_box_models_and_min_wins_over_max() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .border { padding: 10px; }
        .content { box-sizing: content-box; padding: 10px; }
        .conflict { min-width: 80px; max-width: 20px; padding: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="border" class="border" />
            <Panel id="content" class="content" />
            <Panel id="conflict" class="conflict" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    assert_eq!(node_by_id(&tree, "border").border_box.width, 20.0);
    assert_eq!(node_by_id(&tree, "content").border_box.width, 20.0);
    assert_eq!(node_by_id(&tree, "conflict").border_box.width, 80.0);
}

#[test]
fn content_box_percent_width_adds_padding_then_applies_percent_max_width() {
    let sheet = style! { "
        .root { width: 220px; height: 300px; padding: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .wide { box-sizing: content-box; width: 50%; height: 40px; padding: 10px; }
        .half { box-sizing: content-box; width: 50%; height: 40px; padding: 10px; max-width: 50%; }
        .narrow { box-sizing: content-box; width: 50%; height: 40px; padding: 10px; max-width: 30%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="wide" class="wide" />
            <Panel id="half" class="half" />
            <Panel id="narrow" class="narrow" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(220, 300));
    let wide = node_by_id(&tree, "wide");
    assert_rect_approx(wide.border_box, Rect::new(10.0, 10.0, 120.0, 60.0));
    assert_rect_approx(wide.content_box, Rect::new(20.0, 20.0, 100.0, 40.0));

    let half = node_by_id(&tree, "half");
    assert_rect_approx(half.border_box, Rect::new(10.0, 70.0, 100.0, 60.0));
    assert_rect_approx(half.content_box, Rect::new(20.0, 80.0, 80.0, 40.0));

    let narrow = node_by_id(&tree, "narrow");
    assert_rect_approx(narrow.border_box, Rect::new(110.0, 70.0, 60.0, 60.0));
    assert_rect_approx(narrow.content_box, Rect::new(120.0, 80.0, 40.0, 40.0));
}

#[test]
fn pixel_flex_basis_stays_border_based_while_auto_uses_content_box_size() {
    let sheet = style! { "
        .root { width: 300px; height: 100px; align-items: flex-start; }
        .basis { box-sizing: content-box; width: 100px; height: 40px; padding: 10px; flex-basis: 60px; }
        .auto { box-sizing: content-box; width: 100px; height: 40px; padding: 10px; flex-basis: auto; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="basis" class="basis" />
            <Panel id="auto" class="auto" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    assert_rect_approx(
        node_by_id(&tree, "basis").border_box,
        Rect::new(0.0, 0.0, 60.0, 60.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "auto").border_box,
        Rect::new(60.0, 0.0, 120.0, 60.0),
    );
}

#[test]
fn border_width_does_not_change_layout_geometry() {
    let plain = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .child { width: 80px; height: 30px; padding: 5px; }
    " };
    let bordered = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .child { width: 80px; height: 30px; padding: 5px; border-width: 7px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="child" class="child" />
        </Row>
    };
    let plain_tree = compute_layout(&view_node, &plain, RenderTarget::new(200, 100));
    let bordered_tree = compute_layout(&view_node, &bordered, RenderTarget::new(200, 100));
    let plain_child = node_by_id(&plain_tree, "child");
    let bordered_child = node_by_id(&bordered_tree, "child");
    assert_eq!(bordered_child.border_box, plain_child.border_box);
    assert_eq!(bordered_child.content_box, plain_child.content_box);
    assert_eq!(bordered_child.content_box.width, 70.0);
    assert_eq!(bordered_child.content_box.height, 20.0);
}

#[test]
fn excess_padding_and_max_constraints_keep_content_box_non_negative_and_inside() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .child { box-sizing: content-box; width: 100px; height: 30px; padding: 40px; max-width: 50px; max-height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="child" class="child" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let child = node_by_id(&tree, "child");
    assert_rect_approx(child.border_box, Rect::new(0.0, 0.0, 50.0, 20.0));
    assert!(child.content_box.width >= 0.0);
    assert!(child.content_box.height >= 0.0);
    assert!(child.content_box.x >= child.border_box.x);
    assert!(child.content_box.y >= child.border_box.y);
    assert!(child.content_box.right() <= child.border_box.right());
    assert!(child.content_box.bottom() <= child.border_box.bottom());
}

#[test]
fn root_content_box_sizes_and_percent_constraints_use_target_viewport() {
    let sheet = style! { "
        .root { box-sizing: content-box; width: 50%; height: 40%; padding: 10px; max-width: 50%; margin: 5px; }
    " };
    let view_node: ViewNode<()> = view! { <Column id="root" class="root" /> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let root = node_by_id(&tree, "root");
    assert_rect_approx(root.border_box, Rect::new(5.0, 5.0, 160.0, 100.0));
    assert_rect_approx(root.content_box, Rect::new(15.0, 15.0, 140.0, 80.0));
}

#[test]
fn auto_parent_intrinsic_measurement_treats_percentages_as_zero_then_resolves_once() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: stretch; padding: 10px; }
        .auto-parent { padding: 5px; }
        .percent-child { width: 50%; height: 50%; }
        .leaf { width: 80px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="auto-parent" class="auto-parent">
                <Panel id="percent-child" class="percent-child">
                    <Panel id="leaf" class="leaf" />
                </Panel>
            </Panel>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let parent = node_by_id(&tree, "auto-parent");
    let child = node_by_id(&tree, "percent-child");
    assert_rect_approx(parent.border_box, Rect::new(10.0, 10.0, 10.0, 80.0));
    assert_rect_approx(child.local_border_box, Rect::new(0.0, 0.0, 0.0, 35.0));
    assert_eq!(child.local_to_final.tx, 15.0);
    assert_eq!(child.local_to_final.ty, 15.0);
    assert_eq!(child.border_box, child.border_polygon.bounds());
    assert!(!child.visible);
}

#[test]
fn intrinsic_pixel_gaps_use_physical_axes_and_percent_gaps_contribute_zero() {
    let sheet = style! { "
        .root { width: 400px; height: 300px; }
        .column { width: 200px; height: 200px; align-items: flex-start; }
        .row-parent { width: 200px; height: 200px; align-items: flex-start; }
        .auto-row { column-gap: 5px; row-gap: 50px; }
        .percent-row { column-gap: 50%; row-gap: 50%; }
        .auto-column { row-gap: 7px; column-gap: 40px; }
        .item { width: 20px; height: 20px; }
    " };
    let row_view: ViewNode<()> = view! {
        <Column class="root">
            <Column class="column">
                <Row id="auto-row" class="auto-row">
                    <Panel class="item" />
                    <Panel class="item" />
                    <Panel class="item" />
                </Row>
                <Row id="percent-row" class="percent-row">
                    <Panel class="item" />
                    <Panel class="item" />
                    <Panel class="item" />
                </Row>
            </Column>
        </Column>
    };
    let row_tree = compute_layout(&row_view, &sheet, RenderTarget::new(400, 300));
    assert_eq!(node_by_id(&row_tree, "auto-row").border_box.width, 70.0);
    assert_eq!(node_by_id(&row_tree, "percent-row").border_box.width, 60.0);

    let column_view: ViewNode<()> = view! {
        <Row class="root">
            <Row class="row-parent">
                <Column id="auto-column" class="auto-column">
                    <Panel class="item" />
                    <Panel class="item" />
                    <Panel class="item" />
                </Column>
            </Row>
        </Row>
    };
    let column_tree = compute_layout(&column_view, &sheet, RenderTarget::new(400, 300));
    let auto_column = node_by_id(&column_tree, "auto-column");
    assert_eq!(auto_column.border_box.width, 20.0);
    assert_eq!(auto_column.border_box.height, 74.0);
}

#[test]
fn percent_constraints_do_not_distort_intrinsic_measurement_before_containing_block_exists() {
    let sheet = style! { "
        .root { width: 400px; height: 100px; padding: 10px; align-items: flex-start; }
        .max-only { padding: 5px; column-gap: 25%; max-width: 10%; }
        .min-only { padding: 5px; column-gap: 25%; min-width: 30%; }
        .item { width: 20px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="max-only" class="max-only">
                <Panel class="item" />
                <Panel class="item" />
            </Row>
            <Row id="min-only" class="min-only">
                <Panel class="item" />
                <Panel class="item" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(400, 100));
    assert_eq!(node_by_id(&tree, "max-only").border_box.width, 38.0);
    assert_eq!(node_by_id(&tree, "min-only").border_box.width, 114.0);
}
