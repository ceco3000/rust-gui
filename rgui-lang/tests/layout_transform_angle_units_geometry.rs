use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Length, StyleSheet, Transform,
    TransformFunction, TransformList, ViewNode,
};

fn rad_to_deg(radians: f64) -> f32 {
    ((radians * 180.0) / std::f64::consts::PI) as f32
}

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

fn own_affine(transform: Transform, origin: Point, width: f32, height: f32) -> Affine2D {
    match transform {
        Transform::Translate { x, y } => {
            Affine2D::translation(resolve_length(x, width), resolve_length(y, height))
        }
        Transform::List(list) => Affine2D::translation(origin.x, origin.y)
            .after(list_affine(list, width, height))
            .after(Affine2D::translation(-origin.x, -origin.y)),
        Transform::Scale { x, y } => Affine2D::translation(origin.x, origin.y)
            .after(Affine2D::scaling(x, y))
            .after(Affine2D::translation(-origin.x, -origin.y)),
        Transform::Rotate { degrees } => Affine2D::translation(origin.x, origin.y)
            .after(Affine2D::rotation_degrees(degrees))
            .after(Affine2D::translation(-origin.x, -origin.y)),
        Transform::Skew {
            x_degrees,
            y_degrees,
        } => Affine2D::translation(origin.x, origin.y)
            .after(Affine2D::skew_degrees(x_degrees, y_degrees))
            .after(Affine2D::translation(-origin.x, -origin.y)),
        Transform::Matrix { a, b, c, d, tx, ty } => Affine2D::translation(origin.x, origin.y)
            .after(Affine2D { a, b, c, d, tx, ty })
            .after(Affine2D::translation(-origin.x, -origin.y)),
    }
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
        "{context} vertex count"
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

fn assert_trees_geometry_close(expected: &LayoutTree, actual: &LayoutTree) {
    assert_eq!(expected.nodes().len(), actual.nodes().len());
    for (expected, actual) in expected.nodes().iter().zip(actual.nodes()) {
        let context = expected.source_id.as_deref().unwrap_or("anonymous");
        assert_eq!(expected.id, actual.id, "{context} id");
        assert_eq!(expected.parent, actual.parent, "{context} parent");
        assert_eq!(expected.children, actual.children, "{context} children");
        assert_eq!(expected.source_id, actual.source_id, "{context} source_id");
        assert_eq!(
            expected.source_path, actual.source_path,
            "{context} source_path"
        );
        assert_eq!(
            expected.transform_list, actual.transform_list,
            "{context} transform_list"
        );
        assert_eq!(
            expected.stacking_order, actual.stacking_order,
            "{context} stacking_order"
        );
        assert_eq!(expected.visible, actual.visible, "{context} visible");
        assert_eq!(
            expected.stacking_context, actual.stacking_context,
            "{context} stacking_context"
        );
        assert_eq!(
            expected.transform_origin, actual.transform_origin,
            "{context} origin"
        );
        assert_rect_close(
            actual.local_border_box,
            expected.local_border_box,
            &format!("{context} local border"),
        );
        assert_rect_close(
            actual.local_content_box,
            expected.local_content_box,
            &format!("{context} local content"),
        );
        assert_rect_close(
            actual.border_box,
            expected.border_box,
            &format!("{context} AABB border"),
        );
        assert_rect_close(
            actual.content_box,
            expected.content_box,
            &format!("{context} AABB content"),
        );
        assert_rect_close(
            actual.clip_rect,
            expected.clip_rect,
            &format!("{context} AABB clip"),
        );
        assert_affine_close(
            actual.local_to_final,
            expected.local_to_final,
            &format!("{context} affine"),
        );
        assert_polygon_close(
            &actual.border_polygon,
            &expected.border_polygon,
            &format!("{context} border_polygon"),
        );
        assert_polygon_close(
            &actual.content_polygon,
            &expected.content_polygon,
            &format!("{context} content_polygon"),
        );
        assert_polygon_close(
            &actual.clip_polygon,
            &expected.clip_polygon,
            &format!("{context} clip_polygon"),
        );
        assert_node_safe(actual);
    }
}

fn assert_expected_own_origin(node: &LayoutNode, base: Point, context: &str) {
    let list = node.transform_list.expect("transform list");
    let origin = node.transform_origin;
    let width = node.local_border_box.width;
    let height = node.local_border_box.height;
    let expected = Affine2D::translation(base.x, base.y).after(own_affine(
        Transform::List(list),
        origin,
        width,
        height,
    ));
    assert_affine_close(node.local_to_final, expected, context);
}

#[test]
fn four_units_match_equivalent_degrees_across_origins_and_skew_axes() {
    let shared = style! { "
        .root { width: 420px; height: 340px; }
        .shape { position: absolute; left: 24px; top: 18px; width: 120px; height: 60px; padding: 4px; border-width: 2px; background-color: #336699; }
        .origin_px { transform-origin: 17px 9px; }
        .origin_percent { transform-origin: 25% 75%; }
        .origin_mixed { transform-origin: 10% 20px; }
    " };
    let units = StyleSheet::merge([
        shared.clone(),
        style! { "
            .u1 { transform: rotate(0.5turn); }
            .u2 { transform: rotate(-0.25turn); }
            .u3 { transform: rotate(200grad); }
            .u4 { transform: skewX(100grad); }
            .u5 { transform: skewY(0.5turn); }
            .u6 { transform: skew(50grad, -50grad); }
            .u7 { transform: skewY(1rad); }
            .u8 { transform: rotate(1rad); }
        " },
    ]);
    let degrees = StyleSheet::merge([
        shared,
        style! { "
            .u1 { transform: rotate(180deg); }
            .u2 { transform: rotate(-90deg); }
            .u3 { transform: rotate(180deg); }
            .u4 { transform: skew(90deg, 0deg); }
            .u5 { transform: skew(0deg, 180deg); }
            .u6 { transform: skew(45deg, -45deg); }
            .u7 { transform: skew(0deg, 57.29577951308232deg); }
            .u8 { transform: rotate(57.29577951308232deg); }
        " },
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="u1" class="shape u1" />
            <Panel id="u2" class="shape origin_px u2" />
            <Panel id="u3" class="shape origin_percent u3" />
            <Panel id="u4" class="shape origin_mixed u4" />
            <Panel id="u5" class="shape u5" />
            <Panel id="u6" class="shape origin_px u6" />
            <Panel id="u7" class="shape origin_mixed u7" />
            <Panel id="u8" class="shape origin_percent u8" />
        </Row>
    };
    let target = RenderTarget::new(420, 340);
    let unit_tree = compute_layout(&view_node, &units, target);
    let deg_tree = compute_layout(&view_node, &degrees, target);
    assert_eq!(unit_tree, compute_layout(&view_node, &units, target));
    assert_eq!(deg_tree, compute_layout(&view_node, &degrees, target));
    assert_trees_geometry_close(&deg_tree, &unit_tree);

    for unit_id in ["u1", "u2", "u3", "u5", "u6", "u7", "u8"] {
        assert_expected_own_origin(
            node_by_id(&unit_tree, unit_id),
            Point::new(24.0, 18.0),
            unit_id,
        );
        assert_affine_close(
            node_by_id(&deg_tree, unit_id).local_to_final,
            node_by_id(&unit_tree, unit_id).local_to_final,
            &format!("{unit_id} unit vs deg"),
        );
    }
    assert_eq!(
        node_by_id(&unit_tree, "u1").transform_origin,
        Point::new(60.0, 30.0)
    );
    assert_eq!(
        node_by_id(&unit_tree, "u2").transform_origin,
        Point::new(17.0, 9.0)
    );
    assert_eq!(
        node_by_id(&unit_tree, "u3").transform_origin,
        Point::new(30.0, 45.0)
    );
    assert_eq!(
        node_by_id(&unit_tree, "u4").transform_origin,
        Point::new(12.0, 20.0)
    );
    assert_eq!(
        node_by_id(&unit_tree, "u7").transform_origin,
        Point::new(12.0, 20.0)
    );
    assert_eq!(
        node_by_id(&unit_tree, "u4").transform_list,
        TransformList::new(&[TransformFunction::Skew {
            x_degrees: 90.0,
            y_degrees: 0.0
        }])
        .ok()
    );
    assert_eq!(
        node_by_id(&unit_tree, "u5").transform_list,
        TransformList::new(&[TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: 180.0
        }])
        .ok()
    );
    assert_eq!(
        node_by_id(&unit_tree, "u7").transform_list,
        TransformList::new(&[TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: rad_to_deg(1.0)
        }])
        .ok()
    );
}

#[test]
fn mixed_two_and_eight_item_lists_fold_in_order_and_apply_origin_once() {
    let shared = style! { "
        .root { width: 360px; height: 300px; }
        .shape { position: absolute; left: 28px; top: 14px; width: 100px; height: 48px; padding: 3px; transform-origin: 10% 20px; }
    " };
    let units = StyleSheet::merge([
        shared.clone(),
        style! { "
            .two { transform: translate(4px, -2px) rotate(200grad); }
            .eight { transform: translate(1px, 2px) scale(2, 3) rotate(200grad) skew(1rad, 25grad) translate(-3px, 4px) rotate(0.5turn) scale(-1, 0.25) skewX(25grad); }
            .ab { transform: translate(10px, -4px) rotate(100grad) skew(50grad, -50grad) scale(1.5, 0.75); }
            .ba { transform: scale(1.5, 0.75) skew(50grad, -50grad) rotate(100grad) translate(10px, -4px); }
            .move { transform-origin: 15px 5px; transform: translate(7px, -3px); }
        " },
    ]);
    let degrees = StyleSheet::merge([
        shared,
        style! { "
            .two { transform: translate(4px, -2px) rotate(180deg); }
            .eight { transform: translate(1px, 2px) scale(2, 3) rotate(180deg) skew(57.29577951308232deg, 22.5deg) translate(-3px, 4px) rotate(180deg) scale(-1, 0.25) skewX(22.5deg); }
            .ab { transform: translate(10px, -4px) rotate(90deg) skew(45deg, -45deg) scale(1.5, 0.75); }
            .ba { transform: scale(1.5, 0.75) skew(45deg, -45deg) rotate(90deg) translate(10px, -4px); }
            .move { transform-origin: 15px 5px; transform: translate(7px, -3px); }
        " },
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="two" class="shape two" />
            <Panel id="eight" class="shape eight" />
            <Panel id="ab" class="shape ab" />
            <Panel id="ba" class="shape ba" />
            <Panel id="move" class="shape move" />
        </Row>
    };
    let target = RenderTarget::new(360, 300);
    let unit_tree = compute_layout(&view_node, &units, target);
    let deg_tree = compute_layout(&view_node, &degrees, target);
    assert_eq!(unit_tree, compute_layout(&view_node, &units, target));
    assert_eq!(deg_tree, compute_layout(&view_node, &degrees, target));
    assert_trees_geometry_close(&deg_tree, &unit_tree);

    for id in ["two", "eight", "ab", "ba"] {
        assert_expected_own_origin(node_by_id(&unit_tree, id), Point::new(28.0, 14.0), id);
    }
    assert_eq!(
        node_by_id(&unit_tree, "two").transform_list.unwrap().len(),
        2
    );
    assert_eq!(
        node_by_id(&unit_tree, "eight")
            .transform_list
            .unwrap()
            .len(),
        8
    );
    let ab = node_by_id(&unit_tree, "ab");
    let ba = node_by_id(&unit_tree, "ba");
    assert_ne!(ab.local_to_final, ba.local_to_final);
    assert_ne!(ab.border_polygon, ba.border_polygon);

    let list = ab.transform_list.unwrap();
    let own = own_affine(
        Transform::List(list),
        ab.transform_origin,
        ab.local_border_box.width,
        ab.local_border_box.height,
    );
    let expected_ab = Affine2D::translation(28.0, 14.0).after(own);
    assert_affine_close(ab.local_to_final, expected_ab, "ab fold order");
    assert_eq!(
        node_by_id(&unit_tree, "eight").border_polygon,
        ConvexPolygon::from_rect(node_by_id(&unit_tree, "eight").local_border_box)
            .transformed(node_by_id(&unit_tree, "eight").local_to_final)
    );

    let moved = node_by_id(&unit_tree, "move");
    assert_eq!(moved.transform_origin, Point::new(15.0, 5.0));
    assert_eq!(moved.local_to_final, Affine2D::translation(35.0, 11.0));
    assert_eq!(
        node_by_id(&unit_tree, "two").border_box,
        node_by_id(&unit_tree, "two").border_polygon.bounds()
    );
}

#[test]
fn reflection_zero_scale_singular_compositions_and_ancestors_stay_consistent() {
    let units = style! { "
        .root { width: 380px; height: 300px; }
        .shape { position: absolute; width: 80px; height: 40px; background-color: #cc3300; }
        .reflect { left: 110px; top: 100px; transform: scale(-1, 0.75) rotate(0.5turn); }
        .zero { left: 18px; top: 18px; transform: scale(0, 1) rotate(0.25turn); }
        .combo { left: 260px; top: 170px; transform: rotate(0.5turn) skew(45deg, 45deg); }
        .outer { left: 18px; top: 150px; width: 130px; height: 80px; transform-origin: 10px 8px; transform: rotate(0.25turn); }
        .middle { left: 10px; top: 8px; width: 60px; height: 36px; transform-origin: 5px 4px; transform: skew(-0.1turn, 50grad); }
        .leaf { left: 5px; top: 4px; width: 20px; height: 12px; transform-origin: 2px 1px; transform: rotate(100grad) skewX(20grad); }
        .bad_outer { left: 220px; top: 18px; width: 120px; height: 80px; transform: skew(45deg, 45deg); }
        .bad_child { left: 12px; top: 9px; width: 50px; height: 30px; transform: rotate(0.25turn); }
        .bad_leaf { left: 4px; top: 3px; width: 18px; height: 10px; transform: skew(1rad, 50grad); }
    " };
    let degrees = style! { "
        .root { width: 380px; height: 300px; }
        .shape { position: absolute; width: 80px; height: 40px; background-color: #cc3300; }
        .reflect { left: 110px; top: 100px; transform: scale(-1, 0.75) rotate(180deg); }
        .zero { left: 18px; top: 18px; transform: scale(0, 1) rotate(90deg); }
        .combo { left: 260px; top: 170px; transform: rotate(180deg) skew(45deg, 45deg); }
        .outer { left: 18px; top: 150px; width: 130px; height: 80px; transform-origin: 10px 8px; transform: rotate(90deg); }
        .middle { left: 10px; top: 8px; width: 60px; height: 36px; transform-origin: 5px 4px; transform: skew(-36deg, 45deg); }
        .leaf { left: 5px; top: 4px; width: 20px; height: 12px; transform-origin: 2px 1px; transform: rotate(90deg) skewX(18deg); }
        .bad_outer { left: 220px; top: 18px; width: 120px; height: 80px; transform: skew(45deg, 45deg); }
        .bad_child { left: 12px; top: 9px; width: 50px; height: 30px; transform: rotate(90deg); }
        .bad_leaf { left: 4px; top: 3px; width: 18px; height: 10px; transform: skew(57.29577951308232deg, 45deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="reflect" class="shape reflect" />
            <Panel id="zero" class="shape zero" />
            <Panel id="combo" class="shape combo" />
            <Column id="outer" class="shape outer">
                <Column id="middle" class="shape middle"><Panel id="leaf" class="shape leaf" /></Column>
            </Column>
            <Column id="bad_outer" class="shape bad_outer">
                <Column id="bad_child" class="shape bad_child"><Panel id="bad_leaf" class="shape bad_leaf" /></Column>
            </Column>
        </Row>
    };
    let target = RenderTarget::new(380, 300);
    let unit_tree = compute_layout(&view_node, &units, target);
    let repeated = compute_layout(&view_node, &units, target);
    let deg_tree = compute_layout(&view_node, &degrees, target);
    assert_eq!(unit_tree, repeated);
    assert_eq!(deg_tree, compute_layout(&view_node, &degrees, target));
    assert_trees_geometry_close(&deg_tree, &unit_tree);
    for node in unit_tree.nodes() {
        assert_node_safe(node);
    }

    let reflect = node_by_id(&unit_tree, "reflect");
    assert!(reflect.visible);
    assert!(reflect.local_to_final.inverse().is_some());
    let determinant = reflect.local_to_final.a * reflect.local_to_final.d
        - reflect.local_to_final.b * reflect.local_to_final.c;
    assert!(determinant < 0.0);
    assert_eq!(
        reflect.border_polygon,
        ConvexPolygon::from_rect(reflect.local_border_box).transformed(reflect.local_to_final)
    );
    for id in ["zero", "combo", "bad_outer", "bad_child", "bad_leaf"] {
        let node = node_by_id(&unit_tree, id);
        assert_eq!(node.local_to_final.inverse(), None, "{id}");
        assert!(!node.visible, "{id}");
    }
    let commands = unit_tree.display_list().commands;
    let mut painted = ["reflect", "outer", "middle", "leaf"]
        .into_iter()
        .map(|id| node_by_id(&unit_tree, id))
        .collect::<Vec<_>>();
    painted.sort_by_key(|node| node.stacking_order);
    assert_eq!(commands.len(), painted.len());
    for (command, node) in commands.iter().zip(painted) {
        match command {
            rgui_graphics_core::DrawCommand::FillRect(fill) => {
                assert_eq!(fill.rect, node.local_border_box);
                assert_eq!(fill.affine, node.local_to_final);
                assert_eq!(fill.color, rgui_graphics_core::Color::rgb(204, 51, 0));
            }
            other => panic!("unexpected command for {:?}: {other:?}", node.source_id),
        }
    }
    for id in ["zero", "combo", "bad_outer", "bad_child", "bad_leaf"] {
        let node = node_by_id(&unit_tree, id);
        assert!(commands.iter().all(|command| match command {
            rgui_graphics_core::DrawCommand::FillRect(fill) =>
                fill.rect != node.local_border_box || fill.affine != node.local_to_final,
            rgui_graphics_core::DrawCommand::StrokeRect(stroke) =>
                stroke.rect != node.local_border_box || stroke.affine != node.local_to_final,
        }));
        if let Some(point) = node.local_to_final.map_point(Point::new(
            node.local_border_box.width / 2.0,
            node.local_border_box.height / 2.0,
        )) {
            assert_ne!(unit_tree.hit_test(point), Some(node.id));
        }
    }

    let outer = node_by_id(&unit_tree, "outer");
    let middle = node_by_id(&unit_tree, "middle");
    let leaf = node_by_id(&unit_tree, "leaf");
    let expected_outer = Affine2D::translation(18.0, 150.0).after(own_affine(
        Transform::List(outer.transform_list.unwrap()),
        outer.transform_origin,
        130.0,
        80.0,
    ));
    assert_affine_close(outer.local_to_final, expected_outer, "outer");
    let expected_middle = outer
        .local_to_final
        .after(Affine2D::translation(10.0, 8.0))
        .after(own_affine(
            Transform::List(middle.transform_list.unwrap()),
            middle.transform_origin,
            60.0,
            36.0,
        ));
    assert_affine_close(middle.local_to_final, expected_middle, "middle");
    let expected_leaf = middle
        .local_to_final
        .after(Affine2D::translation(5.0, 4.0))
        .after(own_affine(
            Transform::List(leaf.transform_list.unwrap()),
            leaf.transform_origin,
            20.0,
            12.0,
        ));
    assert_affine_close(leaf.local_to_final, expected_leaf, "leaf");
    assert!(outer.local_to_final.inverse().is_some());
    assert!(middle.local_to_final.inverse().is_some());
    assert!(leaf.local_to_final.inverse().is_some());
}
