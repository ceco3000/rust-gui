use std::collections::BTreeMap;

use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    Length, ScrollOffset, StyleSheet, Tag, TransformFunction, TransformList, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn resolve_length(value: Length, base: f32) -> f32 {
    match value {
        Length::Px(value) => value,
        Length::Percent(percent) => base * percent / 100.0,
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

fn own_affine(list: TransformList, origin: Point, width: f32, height: f32) -> Affine2D {
    Affine2D::translation(origin.x, origin.y)
        .after(list_affine(list, width, height))
        .after(Affine2D::translation(-origin.x, -origin.y))
}

fn assert_close(actual: f32, expected: f32, context: &str) {
    let scale = actual.abs().max(expected.abs()).max(1.0);
    assert!(
        (actual - expected).abs() <= 1e-3 * scale,
        "{context}: expected {expected:?}, got {actual:?}"
    );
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
        assert_close(actual, expected, &format!("{context} {name}"));
    }
}

fn assert_rect_close(actual: Rect, expected: Rect, context: &str) {
    for (name, actual, expected) in [
        ("x", actual.x, expected.x),
        ("y", actual.y, expected.y),
        ("width", actual.width, expected.width),
        ("height", actual.height, expected.height),
    ] {
        assert_close(actual, expected, &format!("{context} {name}"));
    }
}

fn assert_polygon_close(actual: &ConvexPolygon, expected: &ConvexPolygon, context: &str) {
    assert_eq!(
        actual.vertices().len(),
        expected.vertices().len(),
        "{context}"
    );
    for (index, (actual, expected)) in actual
        .vertices()
        .iter()
        .zip(expected.vertices())
        .enumerate()
    {
        assert_close(actual.x, expected.x, &format!("{context} vertex {index} x"));
        assert_close(actual.y, expected.y, &format!("{context} vertex {index} y"));
    }
}

fn assert_positive_zero(value: f32) {
    assert!(value.is_finite(), "expected finite value, got {value:?}");
    if value == 0.0 {
        assert_eq!(value.to_bits(), 0.0_f32.to_bits());
    }
}

fn assert_node_safe(node: &LayoutNode) {
    for rect in [
        node.local_border_box,
        node.local_content_box,
        node.border_box,
        node.content_box,
        node.clip_rect,
    ] {
        for value in [
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            rect.right(),
            rect.bottom(),
        ] {
            assert_positive_zero(value);
        }
        assert!(rect.width >= 0.0 && rect.height >= 0.0);
    }
    for value in [
        node.local_to_final.a,
        node.local_to_final.b,
        node.local_to_final.c,
        node.local_to_final.d,
        node.local_to_final.tx,
        node.local_to_final.ty,
        node.transform_origin.x,
        node.transform_origin.y,
        node.relative_offset.x,
        node.relative_offset.y,
    ] {
        assert_positive_zero(value);
    }
    for polygon in [
        &node.border_polygon,
        &node.content_polygon,
        &node.clip_polygon,
    ] {
        for vertex in polygon.vertices() {
            assert_positive_zero(vertex.x);
            assert_positive_zero(vertex.y);
        }
    }
}

fn assert_same_solver_inputs(
    expected: &LayoutTree,
    actual: &LayoutTree,
    include_transform_fields: bool,
) {
    assert_eq!(actual.nodes().len(), expected.nodes().len());
    for (before, after) in expected.nodes().iter().zip(actual.nodes()) {
        let context = before.source_id.as_deref().unwrap_or("anonymous");
        assert_eq!(after.id, before.id, "{context} id");
        assert_eq!(after.parent, before.parent, "{context} parent");
        assert_eq!(after.children, before.children, "{context} children");
        assert_eq!(after.tag, before.tag, "{context} tag");
        assert_eq!(after.source_id, before.source_id, "{context} source_id");
        assert_eq!(
            after.source_path, before.source_path,
            "{context} source_path"
        );
        assert_eq!(after.position, before.position, "{context} position");
        assert_eq!(after.overflow, before.overflow, "{context} overflow");
        assert_eq!(after.overflow_x, before.overflow_x, "{context} overflow_x");
        assert_eq!(after.overflow_y, before.overflow_y, "{context} overflow_y");
        assert_eq!(
            after.overflow_clip_margin, before.overflow_clip_margin,
            "{context} clip margin"
        );
        assert_eq!(after.z_index, before.z_index, "{context} z_index");
        assert_eq!(
            after.local_border_box, before.local_border_box,
            "{context} local border"
        );
        assert_eq!(
            after.local_content_box, before.local_content_box,
            "{context} local content"
        );
        assert_eq!(
            after.relative_offset, before.relative_offset,
            "{context} relative offset"
        );
        assert_eq!(
            actual.applied_scroll_offset(&after.source_path),
            expected.applied_scroll_offset(&before.source_path),
            "{context} applied scroll"
        );
        if include_transform_fields {
            assert_eq!(after.translate, before.translate, "{context} translate");
            assert_eq!(after.scale, before.scale, "{context} scale");
            assert_eq!(after.rotate, before.rotate, "{context} rotate");
            assert_eq!(
                after.skew_x_degrees, before.skew_x_degrees,
                "{context} skew x"
            );
            assert_eq!(
                after.skew_y_degrees, before.skew_y_degrees,
                "{context} skew y"
            );
            assert_eq!(
                after.transform_list, before.transform_list,
                "{context} transform list"
            );
            assert_eq!(
                after.transform_origin, before.transform_origin,
                "{context} origin"
            );
        }
    }
}

fn assert_equivalent_geometry(expected: &LayoutTree, actual: &LayoutTree) {
    assert_eq!(actual.nodes().len(), expected.nodes().len());
    for (before, after) in expected.nodes().iter().zip(actual.nodes()) {
        let context = before.source_id.as_deref().unwrap_or("anonymous");
        assert_eq!(after.id, before.id, "{context} id");
        assert_eq!(
            after.source_path, before.source_path,
            "{context} source_path"
        );
        assert_eq!(after.position, before.position, "{context} position");
        assert_eq!(after.overflow_x, before.overflow_x, "{context} overflow_x");
        assert_eq!(after.overflow_y, before.overflow_y, "{context} overflow_y");
        assert_eq!(after.z_index, before.z_index, "{context} z_index");
        assert_eq!(
            after.transform_list, before.transform_list,
            "{context} transform_list"
        );
        assert_eq!(
            after.transform_origin, before.transform_origin,
            "{context} transform_origin"
        );
        assert_eq!(
            after.stacking_order, before.stacking_order,
            "{context} stacking_order"
        );
        assert_eq!(
            after.stacking_context, before.stacking_context,
            "{context} stacking_context"
        );
        assert_eq!(after.visible, before.visible, "{context} visible");
        assert_eq!(
            actual.is_fixed_viewport_isolated(after.id),
            expected.is_fixed_viewport_isolated(before.id),
            "{context} fixed isolation"
        );
        assert_eq!(
            actual.applied_scroll_offset(&after.source_path),
            expected.applied_scroll_offset(&before.source_path),
            "{context} applied scroll"
        );
        assert_rect_close(
            after.local_border_box,
            before.local_border_box,
            &format!("{context} local border"),
        );
        assert_rect_close(
            after.local_content_box,
            before.local_content_box,
            &format!("{context} local content"),
        );
        assert_rect_close(
            after.border_box,
            before.border_box,
            &format!("{context} border AABB"),
        );
        assert_rect_close(
            after.content_box,
            before.content_box,
            &format!("{context} content AABB"),
        );
        assert_rect_close(
            after.clip_rect,
            before.clip_rect,
            &format!("{context} clip AABB"),
        );
        assert_affine_close(
            after.local_to_final,
            before.local_to_final,
            &format!("{context} affine"),
        );
        assert_polygon_close(
            &after.border_polygon,
            &before.border_polygon,
            &format!("{context} border polygon"),
        );
        assert_polygon_close(
            &after.content_polygon,
            &before.content_polygon,
            &format!("{context} content polygon"),
        );
        assert_polygon_close(
            &after.clip_polygon,
            &before.clip_polygon,
            &format!("{context} clip polygon"),
        );
        assert_node_safe(after);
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

#[test]
fn equivalent_unit_and_degree_sheets_preserve_solver_scroll_sticky_and_stacking_layout() {
    let view_node = isolation_view();
    let baseline_sheet = isolation_sheet();
    let unit_sheet = StyleSheet::merge([
        baseline_sheet.clone(),
        style! { "
            .frame { transform-origin: 10% 20px; transform: translate(8%, -3%) rotate(100grad) skew(50grad, -0.25turn); }
        " },
    ]);
    let deg_sheet = StyleSheet::merge([
        baseline_sheet.clone(),
        style! { "
            .frame { transform-origin: 10% 20px; transform: translate(8%, -3%) rotate(90deg) skew(45deg, -90deg); }
        " },
    ]);
    let target = RenderTarget::new(360, 260);
    let initial = compute_layout(&view_node, &baseline_sheet, target);
    let scroller_path = node_by_id(&initial, "scroller").source_path.clone();
    let auto_path = node_by_id(&initial, "auto_scroller").source_path.clone();
    let requested_plans = [
        BTreeMap::new(),
        BTreeMap::from([
            (scroller_path.clone(), ScrollOffset { x: 0.0, y: 40.0 }),
            (auto_path.clone(), ScrollOffset { x: 0.0, y: 28.0 }),
        ]),
        BTreeMap::from([
            (scroller_path, ScrollOffset { x: 0.0, y: 999.0 }),
            (auto_path, ScrollOffset { x: 0.0, y: 999.0 }),
        ]),
    ];

    for requested in &requested_plans {
        let baseline =
            compute_layout_with_scroll_offsets(&view_node, &baseline_sheet, target, requested);
        let unit = compute_layout_with_scroll_offsets(&view_node, &unit_sheet, target, requested);
        let deg = compute_layout_with_scroll_offsets(&view_node, &deg_sheet, target, requested);
        let unit_repeat =
            compute_layout_with_scroll_offsets(&view_node, &unit_sheet, target, requested);
        assert_eq!(unit, unit_repeat);
        assert_same_solver_inputs(&baseline, &unit, false);
        assert_same_solver_inputs(&unit, &deg, true);
        assert_equivalent_geometry(&deg, &unit);
        assert_eq!(unit.display_list(), deg.display_list());
        for point in [
            Point::new(0.0, 0.0),
            Point::new(180.0, 120.0),
            Point::new(f32::NAN, 1.0),
        ] {
            assert_eq!(unit.hit_test(point), deg.hit_test(point));
        }
        assert_rect_close(
            node_by_id(&unit, "auto_tall").border_box,
            node_by_id(&deg, "auto_tall").border_box,
            "scroll extent",
        );
        assert_rect_close(
            node_by_id(&unit, "tall").border_box,
            node_by_id(&deg, "tall").border_box,
            "tall scroll extent",
        );
        assert_eq!(
            node_by_id(&unit, "ordered_a").local_to_final,
            node_by_id(&unit, "ordered_a").local_to_final
        );
        for id in [
            "sticky",
            "outer_sticky",
            "absolute",
            "hidden_child",
            "auto_tall",
            "tall",
        ] {
            assert_eq!(
                node_by_id(&unit, id).relative_offset,
                node_by_id(&deg, id).relative_offset,
                "{id} sticky/relative input"
            );
        }
        assert!(node_by_id(&unit, "frame").stacking_context);
        assert!(unit.is_fixed_viewport_isolated(node_by_id(&unit, "fixed").id));
        assert!(!unit.is_fixed_viewport_isolated(node_by_id(&unit, "frame").id));
        assert_eq!(
            node_by_id(&unit, "absolute").local_border_box,
            node_by_id(&deg, "absolute").local_border_box
        );
        let source_paths = unit
            .nodes()
            .iter()
            .map(|node| node.source_path.clone())
            .collect::<Vec<_>>();
        let deg_paths = deg
            .nodes()
            .iter()
            .map(|node| node.source_path.clone())
            .collect::<Vec<_>>();
        assert_eq!(source_paths, deg_paths);
        assert_eq!(
            node_by_id(&unit, "scroller").children,
            node_by_id(&deg, "scroller").children
        );
        assert_eq!(
            unit.applied_scroll_offset(&node_by_id(&unit, "scroller").source_path),
            deg.applied_scroll_offset(&node_by_id(&deg, "scroller").source_path)
        );
    }
}

#[test]
fn unit_switch_recovers_baseline_and_parent_own_ancestor_affine_is_exact() {
    let view_node: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Column id="parent" class="parent">
                <Panel id="child" class="child" />
            </Column>
        </Row>
    };
    let baseline = style! { "
        .root { width: 300px; height: 220px; }
        .parent { position: absolute; left: 20px; top: 15px; width: 120px; height: 70px; transform-origin: 15px 10px; }
        .child { position: absolute; left: 9px; top: 6px; width: 40px; height: 24px; transform-origin: 25% 50%; }
    " };
    let units = StyleSheet::merge([
        baseline.clone(),
        style! { "
            .parent { transform: rotate(0.25turn) skew(50grad, -50grad); }
            .child { transform: rotate(-0.25turn) skewY(0.5turn); }
        " },
    ]);
    let degrees = StyleSheet::merge([
        baseline.clone(),
        style! { "
            .parent { transform: rotate(90deg) skew(45deg, -45deg); }
            .child { transform: rotate(-90deg) skew(0deg, 180deg); }
        " },
    ]);
    let target = RenderTarget::new(300, 220);
    let initial = compute_layout(&view_node, &baseline, target);
    let unit = compute_layout(&view_node, &units, target);
    let deg = compute_layout(&view_node, &degrees, target);
    let restored = compute_layout(&view_node, &baseline, target);
    assert_eq!(initial, restored);
    assert_same_solver_inputs(&initial, &unit, false);
    assert_same_solver_inputs(&unit, &deg, true);
    assert_equivalent_geometry(&deg, &unit);
    assert_eq!(
        initial
            .nodes()
            .iter()
            .map(|node| node.id)
            .collect::<Vec<_>>(),
        unit.nodes().iter().map(|node| node.id).collect::<Vec<_>>()
    );
    assert_eq!(
        initial
            .nodes()
            .iter()
            .map(|node| node.source_path.clone())
            .collect::<Vec<_>>(),
        deg.nodes()
            .iter()
            .map(|node| node.source_path.clone())
            .collect::<Vec<_>>()
    );

    let parent = node_by_id(&unit, "parent");
    let child = node_by_id(&unit, "child");
    let parent_list = parent.transform_list.expect("parent list");
    let child_list = child.transform_list.expect("child list");
    let expected_parent = Affine2D::translation(20.0, 15.0).after(own_affine(
        parent_list,
        parent.transform_origin,
        parent.local_border_box.width,
        parent.local_border_box.height,
    ));
    let expected_child = expected_parent
        .after(Affine2D::translation(9.0, 6.0))
        .after(own_affine(child_list, child.transform_origin, 40.0, 24.0));
    assert_affine_close(
        parent.local_to_final,
        expected_parent,
        "parent local_to_final",
    );
    assert_affine_close(
        child.local_to_final,
        expected_child,
        "parent after own child",
    );
    assert_eq!(parent.transform_origin, Point::new(15.0, 10.0));
    assert_eq!(child.transform_origin, Point::new(10.0, 12.0));
    assert!(parent.stacking_context);
    assert!(child.stacking_context);
    assert!(!node_by_id(&initial, "parent").stacking_context);
    assert_eq!(
        node_by_id(&unit, "parent").transform_list,
        node_by_id(&deg, "parent").transform_list
    );
    assert_eq!(
        node_by_id(&unit, "child").transform_list,
        node_by_id(&deg, "child").transform_list
    );
}

fn deep_rotated_view() -> ViewNode<()> {
    let chain = (0..16).fold(
        ViewNode::new(Tag::Panel).id("leaf").class_str("leaf"),
        |child, _| {
            ViewNode::new(Tag::Column)
                .class_str("layer")
                .extend_child(child)
        },
    );
    view! {
        <Row id="root" class="root">{chain}</Row>
    }
}

#[test]
fn sixteen_rotated_ancestor_layers_match_and_zero_viewport_emits_nothing() {
    let view_node = deep_rotated_view();
    let unit_sheet = style! { "
        .root { width: 320px; height: 260px; }
        .layer { width: 180px; height: 120px; padding: 1px; transform-origin: 30% 40%; transform: rotate(20grad) skewX(50grad); }
        .leaf { width: 24px; height: 14px; transform-origin: 50% 50%; transform: rotate(1rad) skewY(-0.25turn); }
    " };
    let deg_sheet = style! { "
        .root { width: 320px; height: 260px; }
        .layer { width: 180px; height: 120px; padding: 1px; transform-origin: 30% 40%; transform: rotate(18deg) skewX(45deg); }
        .leaf { width: 24px; height: 14px; transform-origin: 50% 50%; transform: rotate(57.29577951308232deg) skewY(-90deg); }
    " };
    let normal_target = RenderTarget::new(320, 260);
    let unit = compute_layout(&view_node, &unit_sheet, normal_target);
    let unit_repeat = compute_layout(&view_node, &unit_sheet, normal_target);
    let deg = compute_layout(&view_node, &deg_sheet, normal_target);
    assert_eq!(unit, unit_repeat);
    assert_eq!(unit.nodes().len(), 18);
    assert_eq!(deg.nodes().len(), 18);
    assert_equivalent_geometry(&deg, &unit);
    for node in unit.nodes() {
        assert_node_safe(node);
    }

    let zero_unit = compute_layout(&view_node, &unit_sheet, RenderTarget::new(0, 0));
    let zero_deg = compute_layout(&view_node, &deg_sheet, RenderTarget::new(0, 0));
    assert_eq!(
        zero_unit,
        compute_layout(&view_node, &unit_sheet, RenderTarget::new(0, 0))
    );
    assert_eq!(zero_unit.nodes().len(), 18);
    assert_equivalent_geometry(&zero_deg, &zero_unit);
    assert!(zero_unit.nodes().iter().all(|node| !node.visible));
    assert!(zero_unit.display_list().commands.is_empty());
    for point in [
        Point::new(0.0, 0.0),
        Point::new(1.0, 1.0),
        Point::new(f32::NAN, 0.0),
    ] {
        assert_eq!(zero_unit.hit_test(point), None);
    }
}
