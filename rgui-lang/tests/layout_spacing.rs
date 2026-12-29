use rgui_graphics_core::{Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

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

#[test]
fn row_uses_column_gap_between_items_and_row_gap_between_wrapped_lines() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; row-gap: 20px; column-gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 60px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
            <Panel id="c" class="item" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&tree, "a").border_box,
        Rect::new(0.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(70.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "c").border_box,
        Rect::new(0.0, 40.0, 60.0, 20.0),
    );
}

#[test]
fn column_uses_row_gap_between_items_and_column_gap_between_wrapped_lines() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; row-gap: 10px; column-gap: 20px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 60px; height: 40px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
            <Panel id="c" class="item" />
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&tree, "a").border_box,
        Rect::new(0.0, 0.0, 60.0, 40.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(0.0, 50.0, 60.0, 40.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "c").border_box,
        Rect::new(80.0, 0.0, 60.0, 40.0),
    );
}

#[test]
fn gap_percentages_resolve_against_physical_content_axes_in_both_directions() {
    let sheet = style! { "
        .row-root { width: 100px; height: 200px; row-gap: 10%; column-gap: 5%; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .column-root { width: 100px; height: 200px; row-gap: 10%; column-gap: 5%; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .row-item { width: 40px; height: 20px; }
        .column-item { width: 40px; height: 90px; }
    " };
    let row_view: ViewNode<()> = view! {
        <Row class="row-root">
            <Panel id="a" class="row-item" />
            <Panel id="b" class="row-item" />
            <Panel id="c" class="row-item" />
        </Row>
    };
    let row_tree = compute_layout(&row_view, &sheet, RenderTarget::new(100, 200));
    assert_rect_approx(
        node_by_id(&row_tree, "a").border_box,
        Rect::new(0.0, 0.0, 40.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&row_tree, "b").border_box,
        Rect::new(45.0, 0.0, 40.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&row_tree, "c").border_box,
        Rect::new(0.0, 40.0, 40.0, 20.0),
    );

    let column_view: ViewNode<()> = view! {
        <Column class="column-root">
            <Panel id="a" class="column-item" />
            <Panel id="b" class="column-item" />
            <Panel id="c" class="column-item" />
        </Column>
    };
    let column_tree = compute_layout(&column_view, &sheet, RenderTarget::new(100, 200));
    assert_rect_approx(
        node_by_id(&column_tree, "a").border_box,
        Rect::new(0.0, 0.0, 40.0, 90.0),
    );
    assert_rect_approx(
        node_by_id(&column_tree, "b").border_box,
        Rect::new(0.0, 110.0, 40.0, 90.0),
    );
    assert_rect_approx(
        node_by_id(&column_tree, "c").border_box,
        Rect::new(45.0, 0.0, 40.0, 90.0),
    );
}

#[test]
fn content_box_padding_offsets_and_percent_gaps_use_content_size() {
    let sheet = style! { "
        .root { width: 104px; height: 100px; padding: 2px; row-gap: 10%; column-gap: 10%; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 40px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
            <Panel id="c" class="item" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(104, 100));
    assert_rect_approx(
        node_by_id(&tree, "a").border_box,
        Rect::new(2.0, 2.0, 40.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(52.0, 2.0, 40.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "c").border_box,
        Rect::new(2.0, 31.6, 40.0, 20.0),
    );
}

#[test]
fn explicit_axis_gaps_override_gap_and_zero_values_are_valid() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; gap: 30px; row-gap: 20px; column-gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .zero-row { width: 180px; height: 100px; gap: 30px; row-gap: 0px; column-gap: 12px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 60px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
            <Panel id="c" class="item" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(70.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "c").border_box,
        Rect::new(0.0, 40.0, 60.0, 20.0),
    );

    let zero_view: ViewNode<()> = view! {
        <Row class="zero-row">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
            <Panel id="c" class="item" />
        </Row>
    };
    let zero_tree = compute_layout(&zero_view, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&zero_tree, "b").border_box,
        Rect::new(72.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&zero_tree, "c").border_box,
        Rect::new(0.0, 20.0, 60.0, 20.0),
    );
}

#[test]
fn axis_gap_precedence_is_independent_of_declaration_order_and_presence() {
    let gap_only = style! { "
        .root { width: 132px; height: 100px; gap: 12px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 60px; height: 20px; }
    " };
    let row_only = style! { "
        .root { width: 120px; height: 100px; row-gap: 8px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 60px; height: 20px; }
    " };
    let column_only = style! { "
        .root { width: 100px; height: 100px; column-gap: 8px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 20px; height: 40px; }
    " };
    let all_first = style! { "
        .root { width: 200px; height: 100px; gap: 30px; row-gap: 4px; column-gap: 6px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 80px; height: 20px; }
    " };
    let all_second = style! { "
        .root { width: 200px; height: 100px; column-gap: 6px; gap: 30px; row-gap: 4px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 80px; height: 20px; }
    " };

    let row_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
            <Panel id="c" class="item" />
        </Row>
    };
    let gap_tree = compute_layout(&row_view, &gap_only, RenderTarget::new(132, 100));
    assert_rect_approx(
        node_by_id(&gap_tree, "b").border_box,
        Rect::new(72.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&gap_tree, "c").border_box,
        Rect::new(0.0, 32.0, 60.0, 20.0),
    );

    let row_tree = compute_layout(&row_view, &row_only, RenderTarget::new(120, 100));
    assert_rect_approx(
        node_by_id(&row_tree, "b").border_box,
        Rect::new(60.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&row_tree, "c").border_box,
        Rect::new(0.0, 28.0, 60.0, 20.0),
    );

    let column_view: ViewNode<()> = view! {
        <Column class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
            <Panel id="c" class="item" />
        </Column>
    };
    let column_tree = compute_layout(&column_view, &column_only, RenderTarget::new(100, 100));
    assert_rect_approx(
        node_by_id(&column_tree, "b").border_box,
        Rect::new(0.0, 40.0, 20.0, 40.0),
    );
    assert_rect_approx(
        node_by_id(&column_tree, "c").border_box,
        Rect::new(28.0, 0.0, 20.0, 40.0),
    );

    let all_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
            <Panel id="c" class="item" />
        </Row>
    };
    let first_tree = compute_layout(&all_view, &all_first, RenderTarget::new(200, 100));
    let second_tree = compute_layout(&all_view, &all_second, RenderTarget::new(200, 100));
    for id in ["a", "b", "c"] {
        assert_eq!(
            node_by_id(&first_tree, id).border_box,
            node_by_id(&second_tree, id).border_box
        );
    }
    assert_rect_approx(
        node_by_id(&first_tree, "b").border_box,
        Rect::new(86.0, 0.0, 80.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&first_tree, "c").border_box,
        Rect::new(0.0, 24.0, 80.0, 20.0),
    );
}

#[test]
fn explicit_gap_applies_to_both_physical_axes() {
    let sheet = style! { "
        .row-root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .column-root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .row-item { width: 60px; height: 20px; }
        .column-item { width: 60px; height: 40px; }
    " };
    let row_view: ViewNode<()> = view! {
        <Row class="row-root">
            <Panel id="a" class="row-item" />
            <Panel id="b" class="row-item" />
            <Panel id="c" class="row-item" />
        </Row>
    };
    let row_tree = compute_layout(&row_view, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&row_tree, "b").border_box,
        Rect::new(70.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&row_tree, "c").border_box,
        Rect::new(0.0, 30.0, 60.0, 20.0),
    );

    let column_view: ViewNode<()> = view! {
        <Column class="column-root">
            <Panel id="a" class="column-item" />
            <Panel id="b" class="column-item" />
            <Panel id="c" class="column-item" />
        </Column>
    };
    let column_tree = compute_layout(&column_view, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&column_tree, "b").border_box,
        Rect::new(0.0, 50.0, 60.0, 40.0),
    );
    assert_rect_approx(
        node_by_id(&column_tree, "c").border_box,
        Rect::new(70.0, 0.0, 60.0, 40.0),
    );
}

#[test]
fn justify_space_between_and_space_evenly_include_main_gap() {
    let between = style! { "
        .root { width: 200px; height: 40px; column-gap: 20px; justify-content: space-between; align-items: flex-start; }
        .item { width: 30px; height: 20px; }
    " };
    let evenly = style! { "
        .root { width: 200px; height: 40px; column-gap: 20px; justify-content: space-evenly; align-items: flex-start; }
        .item { width: 30px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
            <Panel id="c" class="item" />
        </Row>
    };

    let between_tree = compute_layout(&view_node, &between, RenderTarget::new(200, 40));
    assert_rect_approx(
        node_by_id(&between_tree, "a").border_box,
        Rect::new(0.0, 0.0, 30.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&between_tree, "b").border_box,
        Rect::new(85.0, 0.0, 30.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&between_tree, "c").border_box,
        Rect::new(170.0, 0.0, 30.0, 20.0),
    );

    let evenly_tree = compute_layout(&view_node, &evenly, RenderTarget::new(200, 40));
    assert_rect_approx(
        node_by_id(&evenly_tree, "a").border_box,
        Rect::new(17.5, 0.0, 30.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&evenly_tree, "b").border_box,
        Rect::new(85.0, 0.0, 30.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&evenly_tree, "c").border_box,
        Rect::new(152.5, 0.0, 30.0, 20.0),
    );
}

#[test]
fn align_content_distribution_includes_cross_gap() {
    let between = style! { "
        .root { width: 100px; height: 300px; row-gap: 10px; flex-wrap: wrap; align-content: space-between; align-items: flex-start; }
        .item { width: 100px; height: 20px; }
    " };
    let around = style! { "
        .root { width: 100px; height: 300px; row-gap: 10px; flex-wrap: wrap; align-content: space-around; align-items: flex-start; }
        .item { width: 100px; height: 20px; }
    " };
    let evenly = style! { "
        .root { width: 100px; height: 300px; row-gap: 10px; flex-wrap: wrap; align-content: space-evenly; align-items: flex-start; }
        .item { width: 100px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
            <Panel id="c" class="item" />
        </Row>
    };

    let between_tree = compute_layout(&view_node, &between, RenderTarget::new(100, 300));
    assert_rect_approx(
        node_by_id(&between_tree, "a").border_box,
        Rect::new(0.0, 0.0, 100.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&between_tree, "b").border_box,
        Rect::new(0.0, 140.0, 100.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&between_tree, "c").border_box,
        Rect::new(0.0, 280.0, 100.0, 20.0),
    );

    let around_tree = compute_layout(&view_node, &around, RenderTarget::new(100, 300));
    assert_rect_approx(
        node_by_id(&around_tree, "a").border_box,
        Rect::new(0.0, 110.0 / 3.0, 100.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&around_tree, "b").border_box,
        Rect::new(0.0, 140.0, 100.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&around_tree, "c").border_box,
        Rect::new(0.0, 730.0 / 3.0, 100.0, 20.0),
    );

    let evenly_tree = compute_layout(&view_node, &evenly, RenderTarget::new(100, 300));
    assert_rect_approx(
        node_by_id(&evenly_tree, "a").border_box,
        Rect::new(0.0, 55.0, 100.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&evenly_tree, "b").border_box,
        Rect::new(0.0, 140.0, 100.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&evenly_tree, "c").border_box,
        Rect::new(0.0, 225.0, 100.0, 20.0),
    );
}

#[test]
fn flex_grow_free_space_deducts_main_gap() {
    let sheet = style! { "
        .root { width: 200px; height: 40px; column-gap: 20px; align-items: flex-start; }
        .item { width: 50px; height: 20px; flex-grow: 1; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 40));
    assert_rect_approx(
        node_by_id(&tree, "a").border_box,
        Rect::new(0.0, 0.0, 90.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(110.0, 0.0, 90.0, 20.0),
    );
}

#[test]
fn single_empty_zero_and_oversized_items_keep_gaps_stable() {
    let empty_sheet = style! { "
        .root { width: 100px; height: 100px; gap: 20px; }
    " };
    let empty_view: ViewNode<()> = view! { <Row class="root" /> };
    let empty_tree = compute_layout(&empty_view, &empty_sheet, RenderTarget::new(100, 100));
    assert!(empty_tree.children(empty_tree.root()).unwrap().is_empty());

    let sheet = style! { "
        .single { width: 100px; height: 50px; column-gap: 20px; align-items: flex-start; }
        .zero { width: 0px; height: 100px; row-gap: 15px; column-gap: 20px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .oversized { width: 100px; height: 50px; column-gap: 20px; align-items: flex-start; }
        .item { width: 20px; height: 10px; }
        .wide { width: 200px; height: 20px; }
    " };
    let single_view: ViewNode<()> = view! {
        <Row class="single">
            <Panel id="only" class="item" />
        </Row>
    };
    let single_tree = compute_layout(&single_view, &sheet, RenderTarget::new(100, 50));
    assert_rect_approx(
        node_by_id(&single_tree, "only").border_box,
        Rect::new(0.0, 0.0, 20.0, 10.0),
    );

    let zero_view: ViewNode<()> = view! {
        <Row class="zero">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
        </Row>
    };
    let zero_tree = compute_layout(&zero_view, &sheet, RenderTarget::new(0, 100));
    assert_rect_approx(
        node_by_id(&zero_tree, "a").border_box,
        Rect::new(0.0, 0.0, 20.0, 10.0),
    );
    assert_rect_approx(
        node_by_id(&zero_tree, "b").border_box,
        Rect::new(0.0, 25.0, 20.0, 10.0),
    );

    let oversized_view: ViewNode<()> = view! {
        <Row class="oversized">
            <Panel id="wide" class="wide" />
        </Row>
    };
    let oversized_tree = compute_layout(&oversized_view, &sheet, RenderTarget::new(100, 50));
    assert_rect_approx(
        node_by_id(&oversized_tree, "wide").border_box,
        Rect::new(0.0, 0.0, 200.0, 20.0),
    );
}

#[test]
fn wrap_reverse_preserves_cross_gap_and_line_offset() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; row-gap: 20px; column-gap: 10px; flex-wrap: wrap-reverse; align-content: flex-start; align-items: flex-start; }
        .item { width: 100px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="item" />
            <Panel id="b" class="item" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&tree, "a").border_box,
        Rect::new(0.0, 80.0, 100.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(0.0, 40.0, 100.0, 20.0),
    );
}

#[test]
fn align_items_stretch_and_align_self_use_final_line_cross_with_gaps() {
    let sheet = style! { "
        .root { width: 100px; height: 200px; row-gap: 20px; flex-wrap: wrap; align-content: stretch; align-items: stretch; }
        .item { width: 100px; }
        .end { align-self: flex-end; }
        .inner { width: 10px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="first" class="item">
                <Panel class="inner" />
            </Panel>
            <Panel id="second" class="item end">
                <Panel class="inner" />
            </Panel>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 200));
    assert_rect_approx(
        node_by_id(&tree, "first").border_box,
        Rect::new(0.0, 0.0, 100.0, 90.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "second").border_box,
        Rect::new(0.0, 180.0, 100.0, 20.0),
    );
}

#[test]
fn order_interacts_with_gaps_in_visual_positions() {
    let sheet = style! { "
        .root { width: 200px; height: 50px; column-gap: 10px; align-items: flex-start; }
        .a { width: 20px; height: 20px; order: 1; }
        .b { width: 30px; height: 20px; order: 0; }
        .c { width: 40px; height: 20px; order: 1; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 50));
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(0.0, 0.0, 30.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "a").border_box,
        Rect::new(40.0, 0.0, 20.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "c").border_box,
        Rect::new(70.0, 0.0, 40.0, 20.0),
    );
    assert_eq!(
        tree.children(tree.root())
            .unwrap()
            .iter()
            .map(|id| tree.node(*id).unwrap().source_id.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("a"), Some("b"), Some("c")]
    );
}
