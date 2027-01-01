use rgui_graphics_core::{Point, RenderTarget};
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

#[test]
fn list_order_changes_hit_regions_and_each_point_inverts_to_local_box() {
    let sheet = style! { "
        .root { width: 260px; height: 160px; }
        .tr { position: absolute; left: 60px; top: 20px; width: 60px; height: 20px; transform-origin: 0px 0px; transform: translate(10px, 0px) rotate(90deg); z-index: 1; }
        .rt { position: absolute; left: 60px; top: 20px; width: 60px; height: 20px; transform-origin: 0px 0px; transform: rotate(90deg) translate(10px, 0px); z-index: 2; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="tr" class="tr" /><Panel id="rt" class="rt" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(260, 160));
    let tr = node_by_id(&tree, "tr");
    let rt = node_by_id(&tree, "rt");
    assert_eq!(
        tree.hit_test(mapped(tr, Point::new(30.0, 15.0))),
        Some(rt.id)
    );
    let tr_only_local = Point::new(30.0, 1.0);
    let tr_only = mapped(tr, tr_only_local);
    assert!(tr.local_border_box.contains(tr_only_local));
    assert!(!tr.border_box.contains(rt_only_point(rt, tr_only)));
    assert_eq!(tree.hit_test(tr_only), Some(tr.id));
    let tr_inverse = tr.local_to_final.inverse().unwrap();
    let rt_inverse = rt.local_to_final.inverse().unwrap();
    assert!(!rt
        .local_border_box
        .contains(rt_inverse.map_point(tr_only).unwrap()));
    assert_eq!(tr_inverse.map_point(tr_only), Some(tr_only_local));

    let rt_only_local = Point::new(30.0, 15.0);
    let rt_only = mapped(rt, rt_only_local);
    assert!(!tr
        .local_border_box
        .contains(tr_inverse.map_point(rt_only).unwrap()));
    assert_eq!(rt_inverse.map_point(rt_only), Some(rt_only_local));
    assert_eq!(tree.hit_test(rt_only), Some(rt.id));
    assert!(rt_only_local.y > tr_only_local.y);
    assert_ne!(tr.border_polygon, rt.border_polygon);
}

fn rt_only_point(node: &LayoutNode, point: Point) -> Point {
    node.local_to_final
        .inverse()
        .and_then(|inverse| inverse.map_point(point))
        .unwrap_or(Point::new(-1e6, -1e6))
}

fn find_border_inside_clip_outside(node: &LayoutNode) -> Point {
    let bounds = node.border_box;
    let inverse = node.local_to_final.inverse().unwrap();
    (0..72)
        .find_map(|row| {
            (0..72).find_map(|column| {
                let point = Point::new(
                    bounds.x + bounds.width * (column as f32 + 0.5) / 72.0,
                    bounds.y + bounds.height * (row as f32 + 0.5) / 72.0,
                );
                let local = inverse.map_point(point)?;
                (node.border_polygon.contains(point)
                    && !node.clip_polygon.contains(point)
                    && node.local_border_box.contains(local))
                .then_some(point)
            })
        })
        .expect("fixture must include border-inside, clip-outside points")
}

#[test]
fn mixed_list_hit_checks_exact_clip_then_inverse_then_local_border() {
    let sheet = style! { "
        .root { width: 320px; height: 240px; }
        .clip_parent { position: absolute; left: 20px; top: 20px; width: 110px; height: 90px; overflow: hidden; transform-origin: 55px 45px; transform: translate(4px, 2px) rotate(12deg) scale(1.1, 0.9); }
        .target { position: absolute; left: 20px; top: 10px; width: 90px; height: 50px; transform-origin: 10px 5px; transform: translate(14px, -6px) scale(1.4, 0.7) rotate(-22deg) skew(14deg, -9deg); z-index: 5; background-color: #ff0000; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Column id="clip_parent" class="clip_parent"><Panel id="target" class="target" /></Column></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 240));
    let target = node_by_id(&tree, "target");
    assert!(target.visible);
    assert_ne!(
        target.clip_polygon,
        rgui_graphics_core::ConvexPolygon::from_rect(target.clip_rect)
    );

    let clip_rejected = find_border_inside_clip_outside(target);
    assert!(target.border_polygon.contains(clip_rejected));
    assert!(!target.clip_polygon.contains(clip_rejected));
    assert!(target
        .local_to_final
        .inverse()
        .unwrap()
        .map_point(clip_rejected)
        .is_some_and(|local| target.local_border_box.contains(local)));
    assert_ne!(tree.hit_test(clip_rejected), Some(target.id));

    let inverse = target.local_to_final.inverse().unwrap();
    let border_rejected = (0..72)
        .find_map(|row| {
            (0..72).find_map(|column| {
                let bounds = target.clip_rect;
                let point = Point::new(
                    bounds.x + bounds.width * (column as f32 + 0.5) / 72.0,
                    bounds.y + bounds.height * (row as f32 + 0.5) / 72.0,
                );
                let local = inverse.map_point(point)?;
                (target.clip_polygon.contains(point) && !target.local_border_box.contains(local))
                    .then_some(point)
            })
        })
        .expect("fixture must include clip-inside, local-border-outside points");
    assert_ne!(tree.hit_test(border_rejected), Some(target.id));

    let local_center = Point::new(
        target.local_border_box.width / 2.0,
        target.local_border_box.height / 2.0,
    );
    let accepted = mapped(target, local_center);
    assert!(target.clip_polygon.contains(accepted));
    assert_eq!(tree.hit_test(accepted), Some(target.id));
    let near_left = mapped(
        target,
        Point::new(0.05, target.local_border_box.height / 2.0),
    );
    if target.clip_polygon.contains(near_left) {
        assert_eq!(tree.hit_test(near_left), Some(target.id));
    }
    let just_outside = mapped(
        target,
        Point::new(-0.02, target.local_border_box.height / 2.0),
    );
    if target.clip_polygon.contains(just_outside) {
        assert_ne!(tree.hit_test(just_outside), Some(target.id));
    }
    let near_right = mapped(
        target,
        Point::new(
            target.local_border_box.width - 0.05,
            target.local_border_box.height / 2.0,
        ),
    );
    if target.clip_polygon.contains(near_right) {
        assert_eq!(tree.hit_test(near_right), Some(target.id));
    }
    let beyond_right = mapped(
        target,
        Point::new(
            target.local_border_box.width + 0.05,
            target.local_border_box.height / 2.0,
        ),
    );
    if target.clip_polygon.contains(beyond_right) {
        assert_ne!(tree.hit_test(beyond_right), Some(target.id));
    }

    let aabb_corner = [
        Point::new(target.border_box.x, target.border_box.y),
        Point::new(target.border_box.right(), target.border_box.y),
        Point::new(target.border_box.right(), target.border_box.bottom()),
        Point::new(target.border_box.x, target.border_box.bottom()),
    ]
    .into_iter()
    .find(|corner| !target.border_polygon.contains(*corner))
    .expect("mixed affine border must exclude at least one AABB corner");
    assert!(!target.border_polygon.contains(aabb_corner));
    assert_ne!(tree.hit_test(aabb_corner), Some(target.id));
}

#[test]
fn negative_non_uniform_unit_zero_and_singular_lists_hit_by_final_geometry() {
    let sheet = style! { "
        .root { width: 360px; height: 260px; }
        .negative { position: absolute; left: 130px; top: 20px; width: 44px; height: 30px; transform-origin: 8px 6px; transform: translate(10px, 5px) scale(-1.5, 0.75) rotate(25deg); background-color: #ff0000; }
        .unit { position: absolute; left: 20px; top: 160px; width: 40px; height: 30px; transform-origin: 7px 9px; transform: translate(0px, 0px) rotate(0deg) scale(1, 1) skew(0deg, 0deg); background-color: #00ff00; }
        .zero_width { position: absolute; left: 100px; top: 160px; width: 0px; height: 30px; transform: translate(4px, 0px) rotate(10deg); background-color: #0000ff; }
        .singular { position: absolute; left: 180px; top: 160px; width: 60px; height: 30px; transform-origin: 0px 0px; transform: translate(0px, 0px) skew(45deg, 45deg); background-color: #ffff00; }
        .clipped_out { position: absolute; left: 30px; top: 20px; width: 36px; height: 30px; overflow: hidden; transform-origin: 0px 0px; transform: translate(8px, 4px) scale(1.2, 0.8) rotate(-18deg); }
        .child { position: absolute; left: -25px; top: 0px; width: 18px; height: 16px; z-index: 5; background-color: #00ffff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="negative" class="negative" />
            <Panel id="unit" class="unit" />
            <Panel id="zero_width" class="zero_width" />
            <Panel id="singular" class="singular" />
            <Column id="clipped_out" class="clipped_out"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(360, 260));
    let negative = node_by_id(&tree, "negative");
    let unit = node_by_id(&tree, "unit");
    let zero_width = node_by_id(&tree, "zero_width");
    let singular = node_by_id(&tree, "singular");
    let clipped_out = node_by_id(&tree, "clipped_out");
    let child = node_by_id(&tree, "child");

    let negative_local = Point::new(20.0, 15.0);
    let negative_point = mapped(negative, negative_local);
    assert!(negative.border_polygon.contains(negative_point));
    let recovered = negative
        .local_to_final
        .inverse()
        .unwrap()
        .map_point(negative_point)
        .unwrap();
    assert!((recovered.x - negative_local.x).abs() < 1e-3);
    assert!((recovered.y - negative_local.y).abs() < 1e-3);
    assert_eq!(tree.hit_test(negative_point), Some(negative.id));
    let negative_outside = mapped(negative, Point::new(-1.0, 15.0));
    assert_ne!(tree.hit_test(negative_outside), Some(negative.id));

    assert_eq!(
        unit.local_to_final,
        rgui_graphics_core::Affine2D::translation(20.0, 160.0)
    );
    let unit_inside = mapped(unit, Point::new(10.0, 10.0));
    assert_eq!(tree.hit_test(unit_inside), Some(unit.id));
    let unit_right_boundary = mapped(unit, Point::new(40.0, 15.0));
    assert_ne!(tree.hit_test(unit_right_boundary), Some(unit.id));

    assert_eq!(zero_width.local_border_box.width, 0.0);
    assert!(!zero_width.visible);
    let zero_probe = mapped(zero_width, Point::new(0.0, 15.0));
    assert_ne!(tree.hit_test(zero_probe), Some(zero_width.id));
    assert!(!singular.visible);
    let singular_probe = mapped(singular, Point::new(30.0, 15.0));
    assert_ne!(tree.hit_test(singular_probe), Some(singular.id));

    assert!(!child.visible);
    let child_probe = mapped(child, Point::new(9.0, 8.0));
    assert_ne!(tree.hit_test(child_probe), Some(child.id));
    assert_ne!(clipped_out.id, child.id);

    assert_eq!(tree.hit_test(Point::new(f32::NAN, 10.0)), None);
    assert_eq!(tree.hit_test(Point::new(f32::INFINITY, 10.0)), None);
}
