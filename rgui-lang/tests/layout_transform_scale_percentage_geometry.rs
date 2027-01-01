use rgui_graphics_core::{Color, ConvexPolygon, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, Tag, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn target_layout(sheet: &rgui_lang::StyleSheet, class: &str) -> LayoutTree {
    let root: ViewNode<()> = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(ViewNode::new(Tag::Panel).id("target").class_str(class));
    compute_layout(&root, sheet, RenderTarget::new(360, 260))
}

fn mapped(node: &LayoutNode, local: Point) -> Point {
    node.local_to_final
        .map_point(local)
        .unwrap_or_else(|| panic!("local point {local:?} must map for {node:?}"))
}

fn assert_positive_zero_or_finite(value: f32) {
    assert!(value.is_finite(), "non-finite geometry value {value:?}");
    if value == 0.0 {
        assert_eq!(value.to_bits(), 0.0_f32.to_bits());
    }
}

fn assert_node_safe(node: &LayoutNode) {
    for value in [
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
        node.local_border_box.x,
        node.local_border_box.y,
        node.local_border_box.width,
        node.local_border_box.height,
        node.local_content_box.x,
        node.local_content_box.y,
        node.local_content_box.width,
        node.local_content_box.height,
        node.local_to_final.a,
        node.local_to_final.b,
        node.local_to_final.c,
        node.local_to_final.d,
        node.local_to_final.tx,
        node.local_to_final.ty,
        node.transform_origin.x,
        node.transform_origin.y,
        node.scale.x,
        node.scale.y,
    ] {
        assert_positive_zero_or_finite(value);
    }
    for polygon in [
        &node.border_polygon,
        &node.content_polygon,
        &node.clip_polygon,
    ] {
        for vertex in polygon.vertices() {
            assert_positive_zero_or_finite(vertex.x);
            assert_positive_zero_or_finite(vertex.y);
        }
    }
}

fn assert_tree_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        assert_node_safe(node);
    }
}

fn find_grid_point(
    bounds: Rect,
    columns: u32,
    rows: u32,
    predicate: impl Fn(Point) -> bool,
) -> Point {
    assert!(bounds.width > 0.0 && bounds.height > 0.0);
    (0..rows)
        .find_map(|row| {
            (0..columns).find_map(|column| {
                let point = Point::new(
                    bounds.x + bounds.width * (column as f32 + 0.5) / columns as f32,
                    bounds.y + bounds.height * (row as f32 + 0.5) / rows as f32,
                );
                predicate(point).then_some(point)
            })
        })
        .expect("fixture must contain a matching sample point")
}

fn find_border_outside_polygon(node: &LayoutNode) -> Point {
    find_grid_point(node.border_box, 128, 128, |point| {
        node.border_box.contains(point) && !node.border_polygon.contains(point)
    })
}

fn find_border_inside_clip(node: &LayoutNode) -> Point {
    let inverse = node
        .local_to_final
        .inverse()
        .expect("visible affine inverse");
    find_grid_point(node.clip_rect, 128, 128, |point| {
        node.clip_polygon.contains(point)
            && node.border_polygon.contains(point)
            && inverse
                .map_point(point)
                .is_some_and(|local| node.local_border_box.contains(local))
    })
}

fn find_border_outside_clip(node: &LayoutNode, viewport: Rect) -> Point {
    let inverse = node
        .local_to_final
        .inverse()
        .expect("visible affine inverse");
    find_grid_point(viewport, 180, 140, |point| {
        node.border_polygon.contains(point)
            && !node.clip_polygon.contains(point)
            && inverse
                .map_point(point)
                .is_some_and(|local| node.local_border_box.contains(local))
    })
}

fn command_color(command: &DrawCommand) -> Color {
    match command {
        DrawCommand::FillRect(fill) => fill.color,
        DrawCommand::StrokeRect(stroke) => stroke.color,
    }
}

fn command_index(list: &rgui_graphics_core::DisplayList, color: Color) -> usize {
    list.commands
        .iter()
        .position(|command| command_color(command) == color)
        .unwrap_or_else(|| panic!("missing command for color {color:?}"))
}

#[test]
fn percentage_scales_match_unitless_exact_geometry_across_origins_and_lists() {
    let sheet = style! { "
        .root { width: 360px; height: 260px; align-items: flex-start; }
        .shape { position: absolute; left: 64px; top: 42px; width: 84px; height: 48px; padding: 4px; border-width: 2px; background-color: #336699; overflow: clip; overflow-clip-margin: 7px; }
        .p1 { transform: scale(50%); }
        .u1 { transform: scale(0.5); }
        .p2 { transform-origin: 10px 20px; transform: scale(150%, -100%); }
        .u2 { transform-origin: 10px 20px; transform: scale(1.5, -1); }
        .p3 { transform-origin: 10% 20px; transform: scaleX(50%); }
        .u3 { transform-origin: 10% 20px; transform: scaleX(0.5); }
        .p4 { transform-origin: 0% 50%; transform: scaleY(-100%); }
        .u4 { transform-origin: 0% 50%; transform: scaleY(-1); }
        .p5 { transform-origin: 100% 100%; transform: scale(50%, 2); }
        .u5 { transform-origin: 100% 100%; transform: scale(0.5, 2); }
        .p6 { transform-origin: -25% 150%; transform: scale(2, -25%); }
        .u6 { transform-origin: -25% 150%; transform: scale(2, -0.25); }
        .p7 { transform-origin: 25% 50%; transform: translate(10%, -5%) scale(150%, -100%) rotate(15deg) skew(8deg, 0deg) matrix(0.8, 0.1, 0.2, 0.9, 4, 3); }
        .u7 { transform-origin: 25% 50%; transform: translate(10%, -5%) scale(1.5, -1) rotate(15deg) skew(8deg, 0deg) matrix(0.8, 0.1, 0.2, 0.9, 4, 3); }
    " };

    for (percent_class, plain_class, label) in [
        ("p1", "u1", "default 50%"),
        ("p2", "u2", "pixel origin 150% -100%"),
        ("p3", "u3", "percentage origin scaleX 50%"),
        ("p4", "u4", "percentage origin scaleY -100%"),
        ("p5", "u5", "100% 100% mixed 50% 2"),
        ("p6", "u6", "out-of-range origin 2 -25%"),
        ("p7", "u7", "ordered list"),
    ] {
        let percent_tree = target_layout(&sheet, &format!("shape {percent_class}"));
        let plain_tree = target_layout(&sheet, &format!("shape {plain_class}"));
        let percent = node_by_id(&percent_tree, "target");
        let plain = node_by_id(&plain_tree, "target");

        assert!(
            percent.visible,
            "percentage fixture must be visible: {label}"
        );
        assert_eq!(percent.transform_origin, plain.transform_origin, "{label}");
        assert_eq!(percent.transform_list, plain.transform_list, "{label}");
        assert_eq!(percent.local_to_final, plain.local_to_final, "{label}");
        assert_eq!(percent.border_polygon, plain.border_polygon, "{label}");
        assert_eq!(percent.content_polygon, plain.content_polygon, "{label}");
        assert_eq!(percent.clip_polygon, plain.clip_polygon, "{label}");
        assert_eq!(percent.border_box, plain.border_box, "{label}");
        assert_eq!(percent.clip_rect, plain.clip_rect, "{label}");
        assert_eq!(percent.visible, plain.visible, "{label}");
        assert_eq!(
            percent.border_box,
            percent.border_polygon.bounds(),
            "{label}"
        );
        assert_eq!(percent.clip_rect, percent.clip_polygon.bounds(), "{label}");
        assert_eq!(
            percent.border_box,
            ConvexPolygon::from_rect(percent.local_border_box)
                .transformed(percent.local_to_final)
                .bounds(),
            "{label}"
        );
        let local_center = Point::new(
            percent.local_border_box.x + percent.local_border_box.width * 0.5,
            percent.local_border_box.y + percent.local_border_box.height * 0.5,
        );
        let center = mapped(percent, local_center);
        assert_eq!(
            percent_tree.hit_test(center),
            plain_tree.hit_test(center),
            "{label}"
        );
        assert_tree_safe(&percent_tree);
        assert_tree_safe(&plain_tree);
    }
}

#[test]
fn percentage_scale_exact_clip_and_hit_testing_respect_conservative_aabbs() {
    let sheet = style! { "
        .root { width: 360px; height: 260px; }
        .clip_percent { position: absolute; left: 38px; top: 32px; width: 122px; height: 82px; overflow: clip; overflow-clip-margin: 9px; transform-origin: 20% 30%; transform: translate(6%, 4%) scale(120%) rotate(20deg) skew(8deg, 0deg); }
        .child_percent { position: absolute; left: -34px; top: 6px; width: 92px; height: 58px; padding: 3px; border-width: 2px; transform-origin: 50% 50%; transform: scale(150%, -100%); background-color: #ff0000; }
        .clip_plain { position: absolute; left: 38px; top: 32px; width: 122px; height: 82px; overflow: clip; overflow-clip-margin: 9px; transform-origin: 20% 30%; transform: translate(6%, 4%) scale(1.2) rotate(20deg) skew(8deg, 0deg); }
        .child_plain { position: absolute; left: -34px; top: 6px; width: 92px; height: 58px; padding: 3px; border-width: 2px; transform-origin: 50% 50%; transform: scale(1.5, -1); background-color: #ff0000; }
        .clip_zero_margin { position: absolute; left: 38px; top: 32px; width: 122px; height: 82px; overflow: clip; overflow-clip-margin: 0px; transform-origin: 20% 30%; transform: translate(6%, 4%) scale(120%) rotate(20deg) skew(8deg, 0deg); }
        .child_zero_margin { position: absolute; left: -34px; top: 6px; width: 92px; height: 58px; padding: 3px; border-width: 2px; transform-origin: 50% 50%; transform: scale(150%, -100%); background-color: #ff0000; }
    " };

    let percent_view: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip_percent" class="clip_percent">
                <Panel id="child_percent" class="child_percent" />
            </Column>
        </Row>
    };
    let plain_view: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip_plain" class="clip_plain">
                <Panel id="child_plain" class="child_plain" />
            </Column>
        </Row>
    };
    let zero_margin_view: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip_zero_margin" class="clip_zero_margin">
                <Panel id="child_zero_margin" class="child_zero_margin" />
            </Column>
        </Row>
    };

    let percent_tree = compute_layout(&percent_view, &sheet, RenderTarget::new(360, 260));
    let plain_tree = compute_layout(&plain_view, &sheet, RenderTarget::new(360, 260));
    let zero_margin_tree = compute_layout(&zero_margin_view, &sheet, RenderTarget::new(360, 260));
    let percent = node_by_id(&percent_tree, "child_percent");
    let plain = node_by_id(&plain_tree, "child_plain");
    let zero_margin = node_by_id(&zero_margin_tree, "child_zero_margin");

    assert!(percent.visible);
    assert_eq!(percent.local_to_final, plain.local_to_final);
    assert_eq!(percent.border_polygon, plain.border_polygon);
    assert_eq!(percent.content_polygon, plain.content_polygon);
    assert_eq!(percent.clip_polygon, plain.clip_polygon);
    assert_eq!(percent.border_box, plain.border_box);
    assert_eq!(percent.clip_rect, plain.clip_rect);
    assert_eq!(percent.border_box, percent.border_polygon.bounds());
    assert_eq!(percent.clip_rect, percent.clip_polygon.bounds());
    assert_ne!(
        percent.border_polygon,
        ConvexPolygon::from_rect(percent.border_box)
    );
    assert_ne!(
        percent.clip_polygon,
        ConvexPolygon::from_rect(percent.clip_rect)
    );
    assert!(percent.clip_polygon.area() > zero_margin.clip_polygon.area());

    let inside = find_border_inside_clip(percent);
    assert!(percent.border_polygon.contains(inside));
    assert!(percent.clip_polygon.contains(inside));
    assert_eq!(percent_tree.hit_test(inside), Some(percent.id));
    assert_eq!(plain_tree.hit_test(inside), Some(plain.id));

    let aabb_outside = find_border_outside_polygon(percent);
    assert!(percent.border_box.contains(aabb_outside));
    assert!(!percent.border_polygon.contains(aabb_outside));
    assert_ne!(percent_tree.hit_test(aabb_outside), Some(percent.id));
    assert_ne!(plain_tree.hit_test(aabb_outside), Some(plain.id));

    let outside_clip = find_border_outside_clip(percent, Rect::new(0.0, 0.0, 360.0, 260.0));
    assert!(percent.border_polygon.contains(outside_clip));
    assert!(!percent.clip_polygon.contains(outside_clip));
    assert_ne!(percent_tree.hit_test(outside_clip), Some(percent.id));
    assert_ne!(plain_tree.hit_test(outside_clip), Some(plain.id));

    let inside_border_near_edge = mapped(
        percent,
        Point::new(
            percent.local_border_box.width - 0.25,
            percent.local_border_box.height * 0.5,
        ),
    );
    if percent.clip_polygon.contains(inside_border_near_edge) {
        assert_eq!(
            percent_tree.hit_test(inside_border_near_edge),
            Some(percent.id)
        );
    }
    let outside_border = mapped(
        percent,
        Point::new(
            percent.local_border_box.width + 0.25,
            percent.local_border_box.height * 0.5,
        ),
    );
    assert_ne!(percent_tree.hit_test(outside_border), Some(percent.id));

    assert_tree_safe(&percent_tree);
    assert_tree_safe(&plain_tree);
    assert_tree_safe(&zero_margin_tree);
}

#[test]
fn singular_percentage_scales_are_invisible_unpainted_and_unhittable() {
    let sheet = style! { "
        .root { width: 360px; height: 260px; align-items: flex-start; }
        .zero_both { width: 60px; height: 40px; flex-shrink: 0; transform-origin: 50% 50%; transform: scale(0%); background-color: #ff0000; }
        .zero_x { width: 60px; height: 40px; flex-shrink: 0; transform-origin: 50% 50%; transform: scaleX(0%); background-color: #00ff00; }
        .zero_y { width: 60px; height: 40px; flex-shrink: 0; transform-origin: 50% 50%; transform: scaleY(0%); background-color: #0000ff; }
        .zero_matrix { width: 60px; height: 40px; flex-shrink: 0; transform-origin: 50% 50%; transform: matrix(0, 0, 0, 0, 0, 0); background-color: #ffff00; }
        .zero_combo { width: 60px; height: 40px; flex-shrink: 0; transform-origin: 25% 75%; transform: translate(10%, 10%) scale(150%) rotate(30deg) scaleY(0%); background-color: #00ffff; }
        .zero_ordered { width: 60px; height: 40px; flex-shrink: 0; transform-origin: 50% 50%; transform: scale(50%) scaleX(0%) rotate(15deg); background-color: #ff00ff; }
        .negative_zero { width: 60px; height: 40px; flex-shrink: 0; transform-origin: 50% 50%; transform: scale(-0%); background-color: #ffffff; }
    " };

    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="zero_both" class="zero_both" />
            <Panel id="zero_x" class="zero_x" />
            <Panel id="zero_y" class="zero_y" />
            <Panel id="zero_matrix" class="zero_matrix" />
            <Panel id="zero_combo" class="zero_combo" />
            <Panel id="zero_ordered" class="zero_ordered" />
            <Panel id="negative_zero" class="negative_zero" />
        </Row>
    };
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(360, 260));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(360, 260));
    assert_eq!(first, second);
    assert_tree_safe(&first);
    let list = first.display_list();

    for (id, color) in [
        ("zero_both", Color::rgb(255, 0, 0)),
        ("zero_x", Color::rgb(0, 255, 0)),
        ("zero_y", Color::rgb(0, 0, 255)),
        ("zero_matrix", Color::rgb(255, 255, 0)),
        ("zero_combo", Color::rgb(0, 255, 255)),
        ("zero_ordered", Color::rgb(255, 0, 255)),
        ("negative_zero", Color::rgb(255, 255, 255)),
    ] {
        let node = node_by_id(&first, id);
        assert_eq!(node.local_to_final.inverse(), None, "{id}");
        assert!(!node.visible, "{id}");
        assert!(
            list.commands
                .iter()
                .all(|command| command_color(command) != color),
            "singular node must not emit display commands: {id}"
        );
        let local_center = Point::new(
            node.local_border_box.x + node.local_border_box.width * 0.5,
            node.local_border_box.y + node.local_border_box.height * 0.5,
        );
        let probe = mapped(node, local_center);
        assert_ne!(first.hit_test(probe), Some(node.id), "{id}");
    }
}

#[test]
fn negative_percentage_reflection_preserves_exact_polygon_and_hit_testing() {
    let sheet = style! { "
        .root { width: 260px; height: 180px; }
        .mirror { position: absolute; left: 96px; top: 62px; width: 64px; height: 38px; padding: 3px; border-width: 2px; transform-origin: 50% 50%; transform: scale(-150%, 100%); background-color: #ff8800; }
    " };
    let root: ViewNode<()> = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(ViewNode::new(Tag::Panel).id("mirror").class_str("mirror"));
    let tree = compute_layout(&root, &sheet, RenderTarget::new(260, 180));
    let mirror = node_by_id(&tree, "mirror");
    let determinant = mirror.local_to_final.a * mirror.local_to_final.d
        - mirror.local_to_final.b * mirror.local_to_final.c;
    assert!(mirror.visible);
    assert!(
        determinant < 0.0,
        "expected negative determinant, got {determinant}"
    );
    assert_eq!(mirror.border_box, mirror.border_polygon.bounds());
    let inside = mapped(
        mirror,
        Point::new(
            mirror.local_border_box.width * 0.25,
            mirror.local_border_box.height * 0.5,
        ),
    );
    assert!(mirror.border_polygon.contains(inside));
    assert!(mirror.clip_polygon.contains(inside));
    assert_eq!(tree.hit_test(inside), Some(mirror.id));
    let outside = mapped(
        mirror,
        Point::new(
            mirror.local_border_box.width + 0.5,
            mirror.local_border_box.height * 0.5,
        ),
    );
    assert_ne!(tree.hit_test(outside), Some(mirror.id));
    assert_tree_safe(&tree);
}

#[test]
fn display_commands_keep_local_fields_radius_stroke_and_final_affine() {
    let sheet = style! { "
        .root { width: 320px; height: 220px; }
        .paint { position: absolute; left: 54px; top: 44px; width: 96px; height: 52px; overflow: clip; overflow-clip-margin: 11px; border-radius: 7px; border-width: 3px; border-color: #112233; background-color: #ff8800; transform-origin: 20% 30%; transform: translate(8%, -4%) scale(150%, -100%) rotate(15deg); }
    " };
    let root: ViewNode<()> = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(ViewNode::new(Tag::Panel).id("paint").class_str("paint"));
    let tree = compute_layout(&root, &sheet, RenderTarget::new(320, 220));
    let paint = node_by_id(&tree, "paint");
    let list = tree.display_list();
    let fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == Color::rgb(255, 136, 0) => Some(fill),
            _ => None,
        })
        .expect("rounded fill command");
    let stroke = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::StrokeRect(stroke) if stroke.color == Color::rgb(17, 34, 51) => {
                Some(stroke)
            }
            _ => None,
        })
        .expect("rounded stroke command");

    assert_eq!(fill.rect, paint.local_border_box);
    assert_eq!(fill.affine, paint.local_to_final);
    assert_eq!(fill.corner_radius, 7.0);
    let fill_clip = fill.clip.as_ref().expect("fill exact clip");
    assert_eq!(fill_clip.rect, paint.clip_rect);
    assert_eq!(fill_clip.polygon, paint.clip_polygon);

    assert_eq!(stroke.rect, paint.local_border_box);
    assert_eq!(stroke.affine, paint.local_to_final);
    assert_eq!(stroke.corner_radius, 7.0);
    assert_eq!(stroke.stroke_width, 3.0);
    let stroke_clip = stroke.clip.as_ref().expect("stroke exact clip");
    assert_eq!(stroke_clip.rect, paint.clip_rect);
    assert_eq!(stroke_clip.polygon, paint.clip_polygon);
    assert_tree_safe(&tree);
}

#[test]
fn stacking_order_wins_for_overlapping_percentage_scales_and_skips_singular_nodes() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; }
        .back { position: absolute; left: 30px; top: 30px; width: 100px; height: 70px; transform-origin: 50% 50%; transform: scale(150%, 100%); z-index: 1; background-color: #ff0000; }
        .front { position: absolute; left: 72px; top: 42px; width: 62px; height: 48px; transform-origin: 50% 50%; transform: scale(100%, 150%); z-index: 4; background-color: #0000ff; }
        .singular { position: absolute; left: 42px; top: 34px; width: 84px; height: 70px; transform-origin: 50% 50%; transform: scale(100%, 0%); z-index: 9; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="back" class="back" />
            <Panel id="front" class="front" />
            <Panel id="singular" class="singular" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let back = node_by_id(&tree, "back");
    let front = node_by_id(&tree, "front");
    let singular = node_by_id(&tree, "singular");
    assert!(back.stacking_order < front.stacking_order);
    assert!(front.stacking_order < singular.stacking_order);
    assert!(!singular.visible);

    let overlap = find_grid_point(Rect::new(0.0, 0.0, 240.0, 160.0), 240, 160, |point| {
        back.border_polygon.contains(point)
            && front.border_polygon.contains(point)
            && back.clip_polygon.contains(point)
            && front.clip_polygon.contains(point)
    });
    assert_eq!(tree.hit_test(overlap), Some(front.id));

    let back_only = find_grid_point(Rect::new(0.0, 0.0, 240.0, 160.0), 240, 160, |point| {
        back.border_polygon.contains(point)
            && !front.border_polygon.contains(point)
            && back.clip_polygon.contains(point)
    });
    assert_eq!(tree.hit_test(back_only), Some(back.id));

    let list = tree.display_list();
    let back_index = command_index(&list, Color::rgb(255, 0, 0));
    let front_index = command_index(&list, Color::rgb(0, 0, 255));
    assert!(back_index < front_index);
    assert!(list
        .commands
        .iter()
        .all(|command| command_color(command) != Color::rgb(0, 255, 0)));
    assert_tree_safe(&tree);
}
