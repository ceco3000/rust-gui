use rgui_graphics_core::{ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn mapped(node: &LayoutNode, local: Point) -> Point {
    node.local_to_final
        .map_point(local)
        .unwrap_or_else(|| panic!("local point {local:?} must map"))
}

fn hit_source(tree: &LayoutTree, point: Point) -> Option<&str> {
    tree.hit_test(point)
        .and_then(|id| tree.node(id))
        .and_then(|node| node.source_id.as_deref())
}

fn hit_order(tree: &LayoutTree, point: Point) -> Vec<&str> {
    let mut ordered: Vec<&LayoutNode> = tree.nodes().iter().filter(|node| node.visible).collect();
    ordered.sort_by_key(|node| std::cmp::Reverse(node.stacking_order));
    ordered
        .into_iter()
        .filter(|node| {
            node.clip_polygon.contains(point)
                && node
                    .local_to_final
                    .inverse()
                    .and_then(|inverse| inverse.map_point(point))
                    .is_some_and(|local| node.local_border_box.contains(local))
        })
        .map(|node| node.source_id.as_deref().unwrap_or("<root>"))
        .collect()
}

fn assert_hit_contract(tree: &LayoutTree, point: Point) {
    let mut ordered: Vec<&LayoutNode> = tree.nodes().iter().filter(|node| node.visible).collect();
    ordered.sort_by_key(|node| std::cmp::Reverse(node.stacking_order));
    let expected = ordered
        .into_iter()
        .find(|node| {
            node.clip_polygon.contains(point)
                && node
                    .local_to_final
                    .inverse()
                    .and_then(|inverse| inverse.map_point(point))
                    .is_some_and(|local| node.local_border_box.contains(local))
        })
        .map(|node| node.id);
    assert_eq!(tree.hit_test(point), expected, "point {point:?}");
}

fn assert_tree_equal(units: &LayoutTree, degs: &LayoutTree) {
    assert_eq!(units.nodes().len(), degs.nodes().len());
    for (unit, deg) in units.nodes().iter().zip(degs.nodes()) {
        let label = unit.source_id.as_deref().unwrap_or("<root>");
        assert_eq!(unit.source_id, deg.source_id, "{label}");
        assert_eq!(unit.local_border_box, deg.local_border_box, "{label}");
        assert_eq!(unit.local_content_box, deg.local_content_box, "{label}");
        assert_eq!(unit.local_to_final, deg.local_to_final, "{label}");
        assert_eq!(unit.border_polygon, deg.border_polygon, "{label}");
        assert_eq!(unit.content_polygon, deg.content_polygon, "{label}");
        assert_eq!(unit.clip_polygon, deg.clip_polygon, "{label}");
        assert_eq!(unit.border_box, deg.border_box, "{label}");
        assert_eq!(unit.content_box, deg.content_box, "{label}");
        assert_eq!(unit.clip_rect, deg.clip_rect, "{label}");
        assert_eq!(unit.visible, deg.visible, "{label}");
        assert_eq!(unit.stacking_order, deg.stacking_order, "{label}");
        assert_eq!(unit.transform_origin, deg.transform_origin, "{label}");
        assert_eq!(
            unit.overflow_clip_margin, deg.overflow_clip_margin,
            "{label}"
        );
    }
}

fn grid_points(rect: Rect, columns: u32, rows: u32) -> Vec<Point> {
    assert!(rect.width > 0.0 && rect.height > 0.0);
    (0..rows)
        .flat_map(|row| {
            (0..columns).map(move |column| {
                Point::new(
                    rect.x + rect.width * (column as f32 + 0.5) / columns as f32,
                    rect.y + rect.height * (row as f32 + 0.5) / rows as f32,
                )
            })
        })
        .collect()
}

fn edge_probes(polygon: &ConvexPolygon, offset: f32) -> Vec<Point> {
    let vertices = polygon.vertices();
    vertices
        .iter()
        .zip(vertices.iter().cycle().skip(1))
        .take(vertices.len())
        .flat_map(|(&start, &end)| {
            let mid = Point::new((start.x + end.x) * 0.5, (start.y + end.y) * 0.5);
            let dx = end.x - start.x;
            let dy = end.y - start.y;
            let length = (dx * dx + dy * dy).sqrt();
            if length > 0.0 {
                let nx = dy / length;
                let ny = -dx / length;
                vec![
                    mid,
                    Point::new(mid.x - nx * offset, mid.y - ny * offset),
                    Point::new(mid.x + nx * offset, mid.y + ny * offset),
                ]
            } else {
                vec![mid]
            }
        })
        .collect()
}

fn collect_probes(tree: &LayoutTree, viewport: Rect) -> Vec<Point> {
    let grid = grid_points(viewport, 64, 48);
    let local = tree.nodes().iter().flat_map(|node| {
        let box_ = node.local_border_box;
        let corners = [
            Point::new(box_.x, box_.y),
            Point::new(box_.right(), box_.y),
            Point::new(box_.right(), box_.bottom()),
            Point::new(box_.x, box_.bottom()),
        ];
        let center = Point::new(box_.x + box_.width * 0.5, box_.y + box_.height * 0.5);
        let outside = [
            Point::new(box_.x - 0.5, box_.y + box_.height * 0.5),
            Point::new(box_.right() + 0.5, box_.y + box_.height * 0.5),
            Point::new(box_.x + box_.width * 0.5, box_.y - 0.5),
            Point::new(box_.x + box_.width * 0.5, box_.bottom() + 0.5),
        ];
        corners
            .into_iter()
            .chain([center])
            .chain(outside)
            .filter_map(|point| node.local_to_final.map_point(point))
    });
    let final_points = tree.nodes().iter().flat_map(|node| {
        let box_ = node.border_box;
        let corners = [
            Point::new(box_.x + 0.5, box_.y + 0.5),
            Point::new(box_.right() - 0.5, box_.y + 0.5),
            Point::new(box_.right() - 0.5, box_.bottom() - 0.5),
            Point::new(box_.x + 0.5, box_.bottom() - 0.5),
        ];
        corners
            .into_iter()
            .chain(edge_probes(&node.clip_polygon, 0.05))
    });
    grid.into_iter()
        .chain(local)
        .chain(final_points)
        .chain([
            Point::new(f32::NAN, 10.0),
            Point::new(10.0, f32::INFINITY),
            Point::new(f32::NEG_INFINITY, 10.0),
        ])
        .collect()
}

fn assert_polygon_close(actual: &ConvexPolygon, expected: &ConvexPolygon, label: &str) {
    let scale = actual.area().abs().max(expected.area().abs()).max(1.0);
    assert!(
        (actual.area() - expected.area()).abs() <= 1e-4 * scale,
        "{label}: expected area {}, got {}",
        expected.area(),
        actual.area()
    );
    assert_eq!(
        actual.vertices().len(),
        expected.vertices().len(),
        "{label}: vertex count"
    );
    for vertex in actual.vertices() {
        assert!(
            expected.vertices().iter().any(|candidate| {
                (candidate.x - vertex.x).abs() <= 1e-3 && (candidate.y - vertex.y).abs() <= 1e-3
            }),
            "{label}: vertex {vertex:?} missing from {expected:?}"
        );
    }
}

fn find_grid_point(
    rect: Rect,
    columns: u32,
    rows: u32,
    predicate: impl Fn(Point) -> bool,
) -> Point {
    grid_points(rect, columns, rows)
        .into_iter()
        .find(|point| predicate(*point))
        .expect("fixture must expose a matching point")
}

#[test]
fn four_units_and_mixed_lists_match_deg_geometry_order_and_grid_hits() {
    let unit_sheet = style! { "
        .root { width: 640px; height: 500px; }
        .slot { position: absolute; width: 80px; height: 36px; transform-origin: 12px 8px; background-color: #336699; }
        .r_turn { left: 18px; top: 16px; transform: rotate(0.5turn); }
        .r_grad { left: 150px; top: 16px; transform: rotate(50grad); }
        .r_rad { left: 282px; top: 16px; transform: rotate(0.5235987755982988rad); }
        .r_deg { left: 414px; top: 16px; transform: rotate(15deg); }
        .r_neg { left: 18px; top: 84px; transform: rotate(-0.25turn); }
        .r_odd { left: 150px; top: 84px; transform: rotate(200grad); }
        .skew_turn { left: 282px; top: 84px; transform: skew(0.125turn, -0.125turn); }
        .skew_grad { left: 414px; top: 84px; transform: skew(50grad, -50grad); }
        .skew_rad { left: 18px; top: 152px; transform: skew(0.5235987755982988rad, -0.2617993877991494rad); }
        .skew_deg { left: 150px; top: 152px; transform: skew(20deg, -10deg); }
        .skew_mixed { left: 282px; top: 152px; transform: skew(1rad, 0.5turn); }
        .skew_axis_x { left: 414px; top: 152px; transform: skewX(50grad); }
        .skew_axis_y { left: 18px; top: 220px; transform: skewY(0.125turn); }
        .skew_axis_x_rad { left: 150px; top: 220px; transform: skewX(0.5235987755982988rad); }
        .skew_axis_y_deg { left: 282px; top: 220px; transform: skewY(15deg); }
        .list_two { left: 414px; top: 220px; transform: rotate(0.5turn) skewY(50grad); }
        .plane { width: 104px; height: 46px; }
        .list_mix { left: 30px; top: 320px; transform-origin: 20% 60%; transform: translate(14px, -8px) rotate(0.5turn) skew(50grad, -0.125turn) scale(1.25, 0.8) rotate(0.25turn) skewX(50grad) skewY(-50grad); }
        .overlap_low { left: 280px; top: 310px; transform-origin: 30% 40%; transform: rotate(0.125turn); z-index: 2; }
        .overlap_high { left: 305px; top: 320px; transform-origin: 50% 50%; transform: skew(50grad, -50grad); z-index: 7; }
    " };
    let deg_sheet = style! { "
        .root { width: 640px; height: 500px; }
        .slot { position: absolute; width: 80px; height: 36px; transform-origin: 12px 8px; background-color: #336699; }
        .r_turn { left: 18px; top: 16px; transform: rotate(180deg); }
        .r_grad { left: 150px; top: 16px; transform: rotate(45deg); }
        .r_rad { left: 282px; top: 16px; transform: rotate(30deg); }
        .r_deg { left: 414px; top: 16px; transform: rotate(15deg); }
        .r_neg { left: 18px; top: 84px; transform: rotate(-90deg); }
        .r_odd { left: 150px; top: 84px; transform: rotate(180deg); }
        .skew_turn { left: 282px; top: 84px; transform: skew(45deg, -45deg); }
        .skew_grad { left: 414px; top: 84px; transform: skew(45deg, -45deg); }
        .skew_rad { left: 18px; top: 152px; transform: skew(30deg, -15deg); }
        .skew_deg { left: 150px; top: 152px; transform: skew(20deg, -10deg); }
        .skew_mixed { left: 282px; top: 152px; transform: skew(57.295780181884766deg, 180deg); }
        .skew_axis_x { left: 414px; top: 152px; transform: skewX(45deg); }
        .skew_axis_y { left: 18px; top: 220px; transform: skewY(45deg); }
        .skew_axis_x_rad { left: 150px; top: 220px; transform: skewX(30deg); }
        .skew_axis_y_deg { left: 282px; top: 220px; transform: skewY(15deg); }
        .list_two { left: 414px; top: 220px; transform: rotate(180deg) skewY(45deg); }
        .plane { width: 104px; height: 46px; }
        .list_mix { left: 30px; top: 320px; transform-origin: 20% 60%; transform: translate(14px, -8px) rotate(180deg) skew(45deg, -45deg) scale(1.25, 0.8) rotate(90deg) skewX(45deg) skewY(-45deg); }
        .overlap_low { left: 280px; top: 310px; transform-origin: 30% 40%; transform: rotate(45deg); z-index: 2; }
        .overlap_high { left: 305px; top: 320px; transform-origin: 50% 50%; transform: skew(45deg, -45deg); z-index: 7; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Panel id="r_turn" class="slot r_turn" />
            <Panel id="r_grad" class="slot r_grad" />
            <Panel id="r_rad" class="slot r_rad" />
            <Panel id="r_deg" class="slot r_deg" />
            <Panel id="r_neg" class="slot r_neg" />
            <Panel id="r_odd" class="slot r_odd" />
            <Panel id="skew_turn" class="slot skew_turn" />
            <Panel id="skew_grad" class="slot skew_grad" />
            <Panel id="skew_rad" class="slot skew_rad" />
            <Panel id="skew_deg" class="slot skew_deg" />
            <Panel id="skew_mixed" class="slot skew_mixed" />
            <Panel id="skew_axis_x" class="slot skew_axis_x" />
            <Panel id="skew_axis_y" class="slot skew_axis_y" />
            <Panel id="skew_axis_x_rad" class="slot skew_axis_x_rad" />
            <Panel id="skew_axis_y_deg" class="slot skew_axis_y_deg" />
            <Panel id="list_two" class="slot list_two" />
            <Panel id="list_mix" class="slot plane list_mix" />
            <Panel id="overlap_low" class="slot overlap_low" />
            <Panel id="overlap_high" class="slot overlap_high" />
        </Row>
    };
    let target = RenderTarget::new(640, 500);
    let units = compute_layout(&view_node, &unit_sheet, target);
    let degs = compute_layout(&view_node, &deg_sheet, target);
    assert_tree_equal(&units, &degs);

    for node in units.nodes().iter().filter(|node| node.source_id.is_some()) {
        let label = node.source_id.as_deref().unwrap();
        assert!(node.visible, "{label} must be visible");
        assert!(node.local_to_final.inverse().is_some(), "{label}");
        let local_center = Point::new(
            node.local_border_box.x + node.local_border_box.width * 0.5,
            node.local_border_box.y + node.local_border_box.height * 0.5,
        );
        let final_center = mapped(node, local_center);
        let recovered = node
            .local_to_final
            .inverse()
            .unwrap()
            .map_point(final_center)
            .unwrap();
        assert!((recovered.x - local_center.x).abs() < 1e-3, "{label}");
        assert!((recovered.y - local_center.y).abs() < 1e-3, "{label}");
    }

    let viewport = Rect::new(0.0, 0.0, 640.0, 500.0);
    let probes = collect_probes(&units, viewport);
    let mut observed = std::collections::BTreeSet::new();
    for point in probes {
        assert_hit_contract(&units, point);
        assert_hit_contract(&degs, point);
        let unit_order = hit_order(&units, point);
        let deg_order = hit_order(&degs, point);
        assert_eq!(unit_order, deg_order, "point {point:?}");
        assert_eq!(
            hit_source(&units, point),
            hit_source(&degs, point),
            "point {point:?}"
        );
        if let Some(source) = hit_source(&units, point) {
            observed.insert(source.to_owned());
        }
    }
    assert!(
        observed.len() >= 10,
        "grid must exercise many nodes: {observed:?}"
    );

    let low = node_by_id(&units, "overlap_low");
    let high = node_by_id(&units, "overlap_high");
    assert!(low.stacking_order < high.stacking_order);
    let overlap_probe = find_grid_point(viewport, 128, 100, |point| {
        let order = hit_order(&units, point);
        order.contains(&"overlap_low") && order.contains(&"overlap_high")
    });
    let overlap_order = hit_order(&units, overlap_probe);
    assert_eq!(overlap_order[0], "overlap_high");
    assert_eq!(hit_source(&units, overlap_probe), Some("overlap_high"));
    assert_eq!(hit_order(&degs, overlap_probe), overlap_order);
}

#[test]
fn exact_clip_margin_nested_intersection_and_boundaries_match_deg() {
    let unit_sheet = style! { "
        .root { width: 480px; height: 380px; }
        .clip_turn { position: absolute; left: 70px; top: 55px; width: 90px; height: 64px; overflow: clip; overflow-clip-margin: 10px; transform-origin: 20px 12px; transform: rotate(50grad) scale(1.1, 0.85); }
        .child_turn { position: absolute; left: -30px; top: -15px; width: 170px; height: 120px; transform-origin: 30% 40%; transform: skew(0.125turn, -0.125turn); background-color: #aa0001; z-index: 50; }
        .clip_grad { position: absolute; left: 210px; top: 55px; width: 92px; height: 66px; overflow: clip; overflow-clip-margin: 0px; transform-origin: 60% 30%; transform: skew(50grad, 0grad); }
        .child_grad { position: absolute; left: -20px; top: -12px; width: 160px; height: 110px; transform-origin: 50% 50%; transform: rotate(-0.125turn); background-color: #aa0002; z-index: 51; }
        .hidden_margin { position: absolute; left: 70px; top: 200px; width: 86px; height: 58px; overflow: hidden; overflow-clip-margin: 14px; transform-origin: 12px 9px; transform: rotate(0.125turn); }
        .hidden_child { position: absolute; left: -10px; top: -8px; width: 110px; height: 78px; transform-origin: 15px 10px; transform: skew(50grad, -0.125turn); background-color: #aa0003; z-index: 52; }
        .outer_clip { position: absolute; left: 250px; top: 200px; width: 130px; height: 100px; overflow: hidden; transform-origin: 65px 50px; transform: rotate(-0.125turn); }
        .inner_clip { position: absolute; left: 28px; top: 16px; width: 76px; height: 60px; overflow: clip; overflow-clip-margin: 10px; transform-origin: 12% 30%; transform: skew(50grad, -0.125turn); }
        .nested_leaf { position: absolute; left: -30px; top: -20px; width: 180px; height: 140px; transform-origin: 50% 50%; transform: rotate(0.5turn); background-color: #aa0004; z-index: 53; }
        .probe { position: absolute; left: 430px; top: 250px; width: 60px; height: 30px; transform-origin: 0px 0px; transform: rotate(0.25turn); background-color: #aa0005; z-index: 60; }
    " };
    let deg_sheet = style! { "
        .root { width: 480px; height: 380px; }
        .clip_turn { position: absolute; left: 70px; top: 55px; width: 90px; height: 64px; overflow: clip; overflow-clip-margin: 10px; transform-origin: 20px 12px; transform: rotate(45deg) scale(1.1, 0.85); }
        .child_turn { position: absolute; left: -30px; top: -15px; width: 170px; height: 120px; transform-origin: 30% 40%; transform: skew(45deg, -45deg); background-color: #aa0001; z-index: 50; }
        .clip_grad { position: absolute; left: 210px; top: 55px; width: 92px; height: 66px; overflow: clip; overflow-clip-margin: 0px; transform-origin: 60% 30%; transform: skew(45deg, 0deg); }
        .child_grad { position: absolute; left: -20px; top: -12px; width: 160px; height: 110px; transform-origin: 50% 50%; transform: rotate(-45deg); background-color: #aa0002; z-index: 51; }
        .hidden_margin { position: absolute; left: 70px; top: 200px; width: 86px; height: 58px; overflow: hidden; overflow-clip-margin: 14px; transform-origin: 12px 9px; transform: rotate(45deg); }
        .hidden_child { position: absolute; left: -10px; top: -8px; width: 110px; height: 78px; transform-origin: 15px 10px; transform: skew(45deg, -45deg); background-color: #aa0003; z-index: 52; }
        .outer_clip { position: absolute; left: 250px; top: 200px; width: 130px; height: 100px; overflow: hidden; transform-origin: 65px 50px; transform: rotate(-45deg); }
        .inner_clip { position: absolute; left: 28px; top: 16px; width: 76px; height: 60px; overflow: clip; overflow-clip-margin: 10px; transform-origin: 12% 30%; transform: skew(45deg, -45deg); }
        .nested_leaf { position: absolute; left: -30px; top: -20px; width: 180px; height: 140px; transform-origin: 50% 50%; transform: rotate(180deg); background-color: #aa0004; z-index: 53; }
        .probe { position: absolute; left: 430px; top: 250px; width: 60px; height: 30px; transform-origin: 0px 0px; transform: rotate(90deg); background-color: #aa0005; z-index: 60; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Column id="clip_turn" class="clip_turn"><Panel id="child_turn" class="child_turn" /></Column>
            <Column id="clip_grad" class="clip_grad"><Panel id="child_grad" class="child_grad" /></Column>
            <Column id="hidden_margin" class="hidden_margin"><Panel id="hidden_child" class="hidden_child" /></Column>
            <Column id="outer_clip" class="outer_clip"><Column id="inner_clip" class="inner_clip"><Panel id="nested_leaf" class="nested_leaf" /></Column></Column>
            <Panel id="probe" class="probe" />
        </Row>
    };
    let target = RenderTarget::new(480, 380);
    let units = compute_layout(&view_node, &unit_sheet, target);
    let degs = compute_layout(&view_node, &deg_sheet, target);
    assert_tree_equal(&units, &degs);

    let viewport = Rect::new(0.0, 0.0, 480.0, 380.0);
    let viewport_polygon = ConvexPolygon::from_rect(viewport);
    let clip_turn = node_by_id(&units, "clip_turn");
    let child_turn = node_by_id(&units, "child_turn");
    let clip_grad = node_by_id(&units, "clip_grad");
    let child_grad = node_by_id(&units, "child_grad");
    let hidden_margin = node_by_id(&units, "hidden_margin");
    let hidden_child = node_by_id(&units, "hidden_child");
    let outer_clip = node_by_id(&units, "outer_clip");
    let inner_clip = node_by_id(&units, "inner_clip");
    let nested_leaf = node_by_id(&units, "nested_leaf");
    let probe = node_by_id(&units, "probe");
    for node in [child_turn, child_grad, hidden_child, nested_leaf] {
        let label = node.source_id.as_deref().unwrap();
        assert!(node.visible, "{label}");
        assert_eq!(node.clip_rect, node.clip_polygon.bounds(), "{label}");
        assert_ne!(
            node.clip_polygon,
            ConvexPolygon::from_rect(node.clip_rect),
            "{label} clip must stay an exact polygon"
        );
    }

    let tight_parent =
        ConvexPolygon::from_rect(clip_turn.local_border_box).transformed(clip_turn.local_to_final);
    let margin = clip_turn.overflow_clip_margin;
    let expanded_local = Rect::new(
        clip_turn.local_border_box.x - margin,
        clip_turn.local_border_box.y - margin,
        clip_turn.local_border_box.width + margin * 2.0,
        clip_turn.local_border_box.height + margin * 2.0,
    );
    let expanded_turn =
        ConvexPolygon::from_rect(expanded_local).transformed(clip_turn.local_to_final);
    let expected_turn = expanded_turn.intersection(&viewport_polygon);
    assert_polygon_close(&child_turn.clip_polygon, &expected_turn, "clip margin");
    assert!(child_turn.clip_polygon.area() > tight_parent.intersection(&viewport_polygon).area());

    let expected_grad = ConvexPolygon::from_rect(clip_grad.local_border_box)
        .transformed(clip_grad.local_to_final)
        .intersection(&viewport_polygon);
    assert_polygon_close(&child_grad.clip_polygon, &expected_grad, "zero margin clip");

    assert_eq!(hidden_margin.overflow_clip_margin, 14.0);
    let hidden_parent_polygon = ConvexPolygon::from_rect(hidden_margin.local_border_box)
        .transformed(hidden_margin.local_to_final);
    let expected_hidden = hidden_parent_polygon.intersection(&viewport_polygon);
    assert_polygon_close(&hidden_child.clip_polygon, &expected_hidden, "hidden clip");
    let hidden_inverse = hidden_child.local_to_final.inverse().unwrap();
    let hidden_margin_point = find_grid_point(viewport, 160, 140, |point| {
        viewport_polygon.contains(point)
            && !hidden_parent_polygon.contains(point)
            && !hidden_child.clip_polygon.contains(point)
            && hidden_inverse
                .map_point(point)
                .is_some_and(|local| hidden_child.local_border_box.contains(local))
    });
    let hidden_margin_local = hidden_inverse.map_point(hidden_margin_point).unwrap();
    assert!(hidden_child.local_border_box.contains(hidden_margin_local));
    assert!(!hidden_parent_polygon.contains(hidden_margin_point));
    assert!(!hidden_child.clip_polygon.contains(hidden_margin_point));
    assert_ne!(units.hit_test(hidden_margin_point), Some(hidden_child.id));

    let outer_polygon = ConvexPolygon::from_rect(outer_clip.local_border_box)
        .transformed(outer_clip.local_to_final);
    let inner_margin = inner_clip.overflow_clip_margin;
    let inner_expanded_local = Rect::new(
        inner_clip.local_border_box.x - inner_margin,
        inner_clip.local_border_box.y - inner_margin,
        inner_clip.local_border_box.width + inner_margin * 2.0,
        inner_clip.local_border_box.height + inner_margin * 2.0,
    );
    let inner_expanded =
        ConvexPolygon::from_rect(inner_expanded_local).transformed(inner_clip.local_to_final);
    let expected_nested = outer_polygon
        .intersection(&inner_expanded)
        .intersection(&viewport_polygon);
    assert_polygon_close(&nested_leaf.clip_polygon, &expected_nested, "nested clip");
    assert!(nested_leaf.clip_polygon.area() < outer_polygon.area());
    assert!(nested_leaf.clip_polygon.area() < inner_expanded.area());

    let mut aabb_only_corners = 0usize;
    for (node, label) in [
        (clip_turn, "clip_turn"),
        (child_turn, "child_turn"),
        (clip_grad, "clip_grad"),
        (child_grad, "child_grad"),
        (outer_clip, "outer_clip"),
        (nested_leaf, "nested_leaf"),
    ] {
        if node.border_polygon == ConvexPolygon::from_rect(node.border_box) {
            continue;
        }
        let corners = [
            Point::new(node.border_box.x + 0.5, node.border_box.y + 0.5),
            Point::new(node.border_box.right() - 0.5, node.border_box.y + 0.5),
            Point::new(
                node.border_box.right() - 0.5,
                node.border_box.bottom() - 0.5,
            ),
            Point::new(node.border_box.x + 0.5, node.border_box.bottom() - 0.5),
        ];
        let corner = corners
            .into_iter()
            .find(|point| node.border_box.contains(*point) && !node.border_polygon.contains(*point))
            .unwrap_or_else(|| panic!("{label} must expose an AABB corner outside its polygon"));
        assert!(!node.border_polygon.contains(corner), "{label}");
        assert_ne!(units.hit_test(corner), Some(node.id), "{label}");
        aabb_only_corners += 1;
    }
    assert!(aabb_only_corners >= 2);

    let mut saw_clip_boundary_inside = 0usize;
    let mut saw_clip_boundary_outside = 0usize;
    let vertices = child_turn.clip_polygon.vertices();
    for (&start, &end) in vertices
        .iter()
        .zip(vertices.iter().cycle().skip(1))
        .take(vertices.len())
    {
        let mid = Point::new((start.x + end.x) * 0.5, (start.y + end.y) * 0.5);
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let length = (dx * dx + dy * dy).sqrt();
        if length == 0.0 {
            continue;
        }
        let outward = Point::new(dy / length, -dx / length);
        let inside = Point::new(mid.x - outward.x * 0.05, mid.y - outward.y * 0.05);
        let outside = Point::new(mid.x + outward.x * 0.05, mid.y + outward.y * 0.05);
        let inverse = child_turn.local_to_final.inverse().unwrap();
        if inverse
            .map_point(mid)
            .is_some_and(|local| child_turn.local_border_box.contains(local))
            && child_turn.border_polygon.contains(mid)
        {
            assert!(child_turn.clip_polygon.contains(mid));
            assert_eq!(units.hit_test(mid), Some(child_turn.id));
        }
        if inverse
            .map_point(inside)
            .is_some_and(|local| child_turn.local_border_box.contains(local))
            && child_turn.border_polygon.contains(inside)
        {
            assert!(child_turn.clip_polygon.contains(inside));
            assert_eq!(units.hit_test(inside), Some(child_turn.id));
            saw_clip_boundary_inside += 1;
        }
        if inverse
            .map_point(outside)
            .is_some_and(|local| child_turn.local_border_box.contains(local))
            && child_turn.border_polygon.contains(outside)
        {
            assert!(!child_turn.clip_polygon.contains(outside));
            assert_ne!(units.hit_test(outside), Some(child_turn.id));
            saw_clip_boundary_outside += 1;
        }
    }
    assert!(saw_clip_boundary_inside > 0);
    assert!(saw_clip_boundary_outside > 0);

    for (local, inside_local) in [
        (Point::new(0.0, 15.0), true),
        (Point::new(30.0, 0.0), true),
        (Point::new(45.0, 15.0), true),
        (Point::new(60.0, 15.0), false),
        (Point::new(30.0, 30.0), false),
        (Point::new(-0.01, 15.0), false),
        (Point::new(30.0, -0.01), false),
    ] {
        assert_eq!(
            probe.local_border_box.contains(local),
            inside_local,
            "{local:?}"
        );
        let final_point = mapped(probe, local);
        if inside_local {
            assert_eq!(units.hit_test(final_point), Some(probe.id), "{local:?}");
        } else {
            assert_ne!(units.hit_test(final_point), Some(probe.id), "{local:?}");
        }
    }
    let right_boundary = mapped(probe, Point::new(60.0, 15.0));
    let bottom_boundary = mapped(probe, Point::new(30.0, 30.0));
    let left_boundary = mapped(probe, Point::new(0.0, 15.0));
    let top_boundary = mapped(probe, Point::new(30.0, 0.0));
    assert!(probe.clip_polygon.contains(left_boundary));
    assert!(probe.clip_polygon.contains(top_boundary));
    assert!(probe.clip_polygon.contains(right_boundary));
    assert!(probe.clip_polygon.contains(bottom_boundary));
    assert_ne!(units.hit_test(right_boundary), Some(probe.id));
    assert_ne!(units.hit_test(bottom_boundary), Some(probe.id));

    let probes = collect_probes(&units, viewport);
    for point in probes {
        assert_hit_contract(&units, point);
        assert_hit_contract(&degs, point);
        assert_eq!(hit_order(&units, point), hit_order(&degs, point));
        assert_eq!(hit_source(&units, point), hit_source(&degs, point));
    }
}

#[test]
fn singular_overflow_zero_size_and_non_finite_points_never_hit() {
    let unit_sheet = style! { "
        .root { width: 420px; height: 300px; }
        .slot { position: absolute; width: 72px; height: 34px; transform-origin: 12px 8px; background-color: #ff0000; }
        .normal { left: 20px; top: 20px; transform: rotate(0.25turn); background-color: #00aa00; z-index: 2; }
        .singular_pair { left: 110px; top: 20px; transform: skew(50grad, 50grad); z-index: 3; }
        .singular_x { left: 200px; top: 20px; transform: skewX(100grad); z-index: 4; }
        .singular_mixed { left: 290px; top: 20px; transform: rotate(0.25turn) scale(0, 1); z-index: 5; }
        .overflowed { left: 20px; top: 100px; transform: scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) rotate(0.5turn); z-index: 6; }
        .zero_width { left: 130px; top: 100px; width: 0px; height: 34px; transform: rotate(0.5turn); z-index: 7; }
        .zero_height { left: 230px; top: 100px; width: 72px; height: 0px; transform: skew(50grad, -50grad); z-index: 8; }
        .zero_both { left: 320px; top: 100px; width: 0px; height: 0px; transform: skewX(0.125turn); z-index: 9; }
    " };
    let deg_sheet = style! { "
        .root { width: 420px; height: 300px; }
        .slot { position: absolute; width: 72px; height: 34px; transform-origin: 12px 8px; background-color: #ff0000; }
        .normal { left: 20px; top: 20px; transform: rotate(90deg); background-color: #00aa00; z-index: 2; }
        .singular_pair { left: 110px; top: 20px; transform: skew(45deg, 45deg); z-index: 3; }
        .singular_x { left: 200px; top: 20px; transform: skewX(90deg); z-index: 4; }
        .singular_mixed { left: 290px; top: 20px; transform: rotate(90deg) scale(0, 1); z-index: 5; }
        .overflowed { left: 20px; top: 100px; transform: scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) rotate(180deg); z-index: 6; }
        .zero_width { left: 130px; top: 100px; width: 0px; height: 34px; transform: rotate(180deg); z-index: 7; }
        .zero_height { left: 230px; top: 100px; width: 72px; height: 0px; transform: skew(45deg, -45deg); z-index: 8; }
        .zero_both { left: 320px; top: 100px; width: 0px; height: 0px; transform: skewX(45deg); z-index: 9; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Panel id="normal" class="slot normal" />
            <Panel id="singular_pair" class="slot singular_pair" />
            <Panel id="singular_x" class="slot singular_x" />
            <Panel id="singular_mixed" class="slot singular_mixed" />
            <Panel id="overflowed" class="slot overflowed" />
            <Panel id="zero_width" class="slot zero_width" />
            <Panel id="zero_height" class="slot zero_height" />
            <Panel id="zero_both" class="slot zero_both" />
        </Row>
    };
    let target = RenderTarget::new(420, 300);
    let units = compute_layout(&view_node, &unit_sheet, target);
    let degs = compute_layout(&view_node, &deg_sheet, target);
    assert_tree_equal(&units, &degs);

    let normal = node_by_id(&units, "normal");
    assert!(normal.visible);
    let special_ids = [
        "singular_pair",
        "singular_x",
        "singular_mixed",
        "overflowed",
    ];
    for id in special_ids {
        let node = node_by_id(&units, id);
        assert_eq!(node.local_to_final.inverse(), None, "{id}");
        assert!(!node.visible, "{id}");
        if let Some(point) = node.local_to_final.map_point(Point::new(
            node.local_border_box.width * 0.5,
            node.local_border_box.height * 0.5,
        )) {
            assert_ne!(units.hit_test(point), Some(node.id), "{id}");
            assert_ne!(degs.hit_test(point), Some(node.id), "{id}");
        }
    }
    let zero_width = node_by_id(&units, "zero_width");
    let zero_height = node_by_id(&units, "zero_height");
    let zero_both = node_by_id(&units, "zero_both");
    assert_eq!(zero_width.local_border_box.width, 0.0);
    assert_eq!(zero_height.local_border_box.height, 0.0);
    assert_eq!(zero_both.local_border_box.width, 0.0);
    assert_eq!(zero_both.local_border_box.height, 0.0);
    for node in [zero_width, zero_height, zero_both] {
        let id = node.source_id.as_deref().unwrap();
        assert!(!node.visible, "{id}");
        if let Some(point) = node.local_to_final.map_point(Point::new(
            node.local_border_box.width * 0.5,
            node.local_border_box.height * 0.5,
        )) {
            assert_ne!(units.hit_test(point), Some(node.id), "{id}");
            assert_ne!(degs.hit_test(point), Some(node.id), "{id}");
        }
    }
    for point in [
        Point::new(f32::NAN, 10.0),
        Point::new(10.0, f32::NAN),
        Point::new(f32::INFINITY, 10.0),
        Point::new(f32::NEG_INFINITY, 10.0),
        Point::new(10.0, f32::INFINITY),
        Point::new(10.0, f32::NEG_INFINITY),
    ] {
        assert_eq!(units.hit_test(point), None, "{point:?}");
        assert_eq!(degs.hit_test(point), None, "{point:?}");
    }
    let viewport = Rect::new(0.0, 0.0, 420.0, 300.0);
    for point in collect_probes(&units, viewport) {
        assert_hit_contract(&units, point);
        assert_hit_contract(&degs, point);
        assert_eq!(hit_order(&units, point), hit_order(&degs, point));
        assert_eq!(hit_source(&units, point), hit_source(&degs, point));
    }
}
