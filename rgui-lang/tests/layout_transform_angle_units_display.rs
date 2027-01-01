use rgui_graphics_core::{Affine2D, Clip, Color, ConvexPolygon, DrawCommand, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

struct NodeExpectation<'a> {
    id: &'a str,
    fill: Color,
    stroke: Color,
    width: f32,
    height: f32,
    stroke_width: f32,
    corner_radius: f32,
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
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

fn assert_display_lists_equal(units: &LayoutTree, degs: &LayoutTree) {
    let unit_list = units.display_list();
    let deg_list = degs.display_list();
    assert_eq!(unit_list.target, deg_list.target);
    assert_eq!(unit_list.clear, deg_list.clear);
    assert_eq!(unit_list, deg_list);
    assert_eq!(unit_list.commands.len(), deg_list.commands.len());
    for (index, (unit, deg)) in unit_list
        .commands
        .iter()
        .zip(deg_list.commands.iter())
        .enumerate()
    {
        match (unit, deg) {
            (DrawCommand::FillRect(unit), DrawCommand::FillRect(deg)) => {
                assert_eq!(unit.rect, deg.rect, "command {index} rect");
                assert_eq!(unit.affine, deg.affine, "command {index} affine");
                assert_eq!(unit.color, deg.color, "command {index} color");
                assert_eq!(
                    unit.corner_radius, deg.corner_radius,
                    "command {index} corner radius"
                );
                assert_eq!(unit.clip, deg.clip, "command {index} clip");
            }
            (DrawCommand::StrokeRect(unit), DrawCommand::StrokeRect(deg)) => {
                assert_eq!(unit.rect, deg.rect, "command {index} rect");
                assert_eq!(unit.affine, deg.affine, "command {index} affine");
                assert_eq!(unit.color, deg.color, "command {index} color");
                assert_eq!(
                    unit.stroke_width, deg.stroke_width,
                    "command {index} stroke width"
                );
                assert_eq!(
                    unit.corner_radius, deg.corner_radius,
                    "command {index} corner radius"
                );
                assert_eq!(unit.clip, deg.clip, "command {index} clip");
            }
            _ => panic!("command {index} variant mismatch"),
        }
    }
    assert_eq!(units.nodes().len(), degs.nodes().len());
    for (unit, deg) in units.nodes().iter().zip(degs.nodes()) {
        let label = unit.source_id.as_deref().unwrap_or("<root>");
        assert_eq!(unit.source_id, deg.source_id, "{label}");
        assert_eq!(unit.stacking_order, deg.stacking_order, "{label}");
        assert_eq!(unit.visible, deg.visible, "{label}");
        assert_eq!(unit.local_to_final, deg.local_to_final, "{label}");
        assert_eq!(unit.local_border_box, deg.local_border_box, "{label}");
        assert_eq!(unit.border_polygon, deg.border_polygon, "{label}");
        assert_eq!(unit.clip_polygon, deg.clip_polygon, "{label}");
        assert_eq!(unit.clip_rect, deg.clip_rect, "{label}");
        assert_eq!(unit.border_box, deg.border_box, "{label}");
        assert_eq!(unit.transform_origin, deg.transform_origin, "{label}");
        assert_eq!(
            unit.overflow_clip_margin, deg.overflow_clip_margin,
            "{label}"
        );
    }
}

fn assert_commands_match_nodes(tree: &LayoutTree, expectations: &[NodeExpectation<'_>]) {
    let list = tree.display_list();
    let mut ordered: Vec<&NodeExpectation<'_>> = expectations.iter().collect();
    ordered.sort_by_key(|spec| node_by_id(tree, spec.id).stacking_order);
    assert_eq!(list.commands.len(), ordered.len() * 2);
    for (spec, pair) in ordered.iter().zip(list.commands.chunks_exact(2)) {
        let node = node_by_id(tree, spec.id);
        assert!(node.visible, "{}", spec.id);
        assert!(node.local_to_final.inverse().is_some(), "{}", spec.id);
        assert_eq!(
            node.local_border_box,
            Rect::new(0.0, 0.0, spec.width, spec.height),
            "{}",
            spec.id
        );
        assert_ne!(node.local_to_final, Affine2D::IDENTITY, "{}", spec.id);
        assert_ne!(node.border_box, node.local_border_box, "{}", spec.id);
        let transformed =
            ConvexPolygon::from_rect(node.local_border_box).transformed(node.local_to_final);
        assert_eq!(transformed.bounds(), node.border_box, "{}", spec.id);
        let expected_clip = Some(Clip::from_polygon(
            node.clip_rect,
            node.clip_polygon.clone(),
        ));
        match (&pair[0], &pair[1]) {
            (DrawCommand::FillRect(fill), DrawCommand::StrokeRect(stroke)) => {
                assert_eq!(fill.rect, node.local_border_box, "{} fill rect", spec.id);
                assert_eq!(fill.affine, node.local_to_final, "{} fill affine", spec.id);
                assert_eq!(fill.color, spec.fill, "{} fill color", spec.id);
                assert_eq!(
                    fill.corner_radius, spec.corner_radius,
                    "{} fill corner radius",
                    spec.id
                );
                assert_eq!(fill.clip, expected_clip, "{} fill clip", spec.id);
                assert_eq!(
                    stroke.rect, node.local_border_box,
                    "{} stroke rect",
                    spec.id
                );
                assert_eq!(
                    stroke.affine, node.local_to_final,
                    "{} stroke affine",
                    spec.id
                );
                assert_eq!(stroke.color, spec.stroke, "{} stroke color", spec.id);
                assert_eq!(
                    stroke.stroke_width, spec.stroke_width,
                    "{} stroke width",
                    spec.id
                );
                assert_eq!(
                    stroke.corner_radius, spec.corner_radius,
                    "{} stroke corner radius",
                    spec.id
                );
                assert_eq!(stroke.clip, expected_clip, "{} stroke clip", spec.id);
            }
            other => panic!("expected fill then stroke for {}, got {other:?}", spec.id),
        }
    }
}

#[test]
fn four_units_and_mixed_lists_display_lists_match_deg_with_local_sdf_inputs() {
    let unit_sheet = style! { "
        .root { width: 720px; height: 560px; }
        .rot_turn { position: absolute; left: 20px; top: 18px; width: 88px; height: 48px; transform-origin: 16px 10px; transform: rotate(0.5turn); overflow: clip; overflow-clip-margin: 7px; background-color: #d00101; border-color: #110101; border-width: 4px; border-radius: 11px; z-index: 2; }
        .rot_grad { position: absolute; left: 130px; top: 18px; width: 90px; height: 50px; transform-origin: 25% 35%; transform: rotate(50grad); background-color: #d00202; border-color: #110202; border-width: 3px; border-radius: 8px; z-index: 3; }
        .rot_rad { position: absolute; left: 250px; top: 18px; width: 92px; height: 52px; transform-origin: 12px 40%; transform: rotate(0.5235987755982988rad); background-color: #d00303; border-color: #110303; border-width: 4px; border-radius: 9px; z-index: 4; }
        .skew_turn { position: absolute; left: 370px; top: 18px; width: 94px; height: 54px; transform-origin: 20% 60%; transform: skew(0.125turn, -0.125turn); background-color: #d00404; border-color: #110404; border-width: 3px; border-radius: 10px; z-index: 5; }
        .skew_grad { position: absolute; left: 490px; top: 18px; width: 96px; height: 56px; transform-origin: 10px 8px; transform: skew(50grad, 0grad); background-color: #d00505; border-color: #110505; border-width: 4px; border-radius: 11px; z-index: 6; }
        .skew_rad { position: absolute; left: 40px; top: 120px; width: 98px; height: 58px; transform-origin: 30% 20%; transform: skew(0.5235987755982988rad, -0.2617993877991494rad); background-color: #d00606; border-color: #110606; border-width: 3px; border-radius: 12px; z-index: 7; }
        .axis_x { position: absolute; left: 170px; top: 120px; width: 100px; height: 60px; transform-origin: 50% 50%; transform: skewX(50grad); background-color: #d00707; border-color: #110707; border-width: 4px; border-radius: 13px; z-index: 8; }
        .axis_y { position: absolute; left: 300px; top: 120px; width: 102px; height: 62px; transform-origin: 25% 75%; transform: skewY(0.125turn); background-color: #d00808; border-color: #110808; border-width: 3px; border-radius: 14px; z-index: 9; }
        .list_mix { position: absolute; left: 40px; top: 240px; width: 112px; height: 60px; transform-origin: 18% 12px; transform: translate(14px, -8px) rotate(0.5turn) skew(50grad, -0.125turn) scale(1.25, 0.8) rotate(0.25turn) skewX(50grad) skewY(-50grad); background-color: #d00909; border-color: #110909; border-width: 5px; border-radius: 12px; z-index: 10; }
        .clip_parent { position: absolute; left: 210px; top: 230px; width: 150px; height: 100px; overflow: clip; overflow-clip-margin: 11px; transform-origin: 40% 35%; transform: rotate(0.125turn) scale(1.12, 0.88); background-color: #d00a0a; border-color: #110a0a; border-width: 3px; border-radius: 10px; z-index: 1; }
        .clip_child { position: absolute; left: -20px; top: -12px; width: 190px; height: 140px; transform-origin: 20% 70%; transform: skew(-50grad, 0.125turn); background-color: #d00b0b; border-color: #110b0b; border-width: 4px; border-radius: 9px; z-index: 11; }
        .mirror { position: absolute; left: 420px; top: 230px; width: 100px; height: 56px; transform-origin: 50% 50%; transform: scale(-150%, 100%) rotate(0.5turn); background-color: #d00c0c; border-color: #110c0c; border-width: 3px; border-radius: 8px; z-index: 12; }
        .back { position: absolute; left: 500px; top: 230px; width: 100px; height: 80px; transform-origin: 50px 40px; transform: rotate(-0.25turn); background-color: #d00d0d; border-color: #110d0d; border-width: 4px; border-radius: 7px; z-index: 3; }
        .front { position: absolute; left: 530px; top: 250px; width: 90px; height: 70px; transform-origin: 50% 50%; transform: skew(50grad, -0.125turn); background-color: #d00e0e; border-color: #110e0e; border-width: 3px; border-radius: 9px; z-index: 13; }
    " };
    let deg_sheet = style! { "
        .root { width: 720px; height: 560px; }
        .rot_turn { position: absolute; left: 20px; top: 18px; width: 88px; height: 48px; transform-origin: 16px 10px; transform: rotate(180deg); overflow: clip; overflow-clip-margin: 7px; background-color: #d00101; border-color: #110101; border-width: 4px; border-radius: 11px; z-index: 2; }
        .rot_grad { position: absolute; left: 130px; top: 18px; width: 90px; height: 50px; transform-origin: 25% 35%; transform: rotate(45deg); background-color: #d00202; border-color: #110202; border-width: 3px; border-radius: 8px; z-index: 3; }
        .rot_rad { position: absolute; left: 250px; top: 18px; width: 92px; height: 52px; transform-origin: 12px 40%; transform: rotate(30deg); background-color: #d00303; border-color: #110303; border-width: 4px; border-radius: 9px; z-index: 4; }
        .skew_turn { position: absolute; left: 370px; top: 18px; width: 94px; height: 54px; transform-origin: 20% 60%; transform: skew(45deg, -45deg); background-color: #d00404; border-color: #110404; border-width: 3px; border-radius: 10px; z-index: 5; }
        .skew_grad { position: absolute; left: 490px; top: 18px; width: 96px; height: 56px; transform-origin: 10px 8px; transform: skew(45deg, 0deg); background-color: #d00505; border-color: #110505; border-width: 4px; border-radius: 11px; z-index: 6; }
        .skew_rad { position: absolute; left: 40px; top: 120px; width: 98px; height: 58px; transform-origin: 30% 20%; transform: skew(30deg, -15deg); background-color: #d00606; border-color: #110606; border-width: 3px; border-radius: 12px; z-index: 7; }
        .axis_x { position: absolute; left: 170px; top: 120px; width: 100px; height: 60px; transform-origin: 50% 50%; transform: skew(45deg, 0deg); background-color: #d00707; border-color: #110707; border-width: 4px; border-radius: 13px; z-index: 8; }
        .axis_y { position: absolute; left: 300px; top: 120px; width: 102px; height: 62px; transform-origin: 25% 75%; transform: skew(0deg, 45deg); background-color: #d00808; border-color: #110808; border-width: 3px; border-radius: 14px; z-index: 9; }
        .list_mix { position: absolute; left: 40px; top: 240px; width: 112px; height: 60px; transform-origin: 18% 12px; transform: translate(14px, -8px) rotate(180deg) skew(45deg, -45deg) scale(1.25, 0.8) rotate(90deg) skewX(45deg) skewY(-45deg); background-color: #d00909; border-color: #110909; border-width: 5px; border-radius: 12px; z-index: 10; }
        .clip_parent { position: absolute; left: 210px; top: 230px; width: 150px; height: 100px; overflow: clip; overflow-clip-margin: 11px; transform-origin: 40% 35%; transform: rotate(45deg) scale(1.12, 0.88); background-color: #d00a0a; border-color: #110a0a; border-width: 3px; border-radius: 10px; z-index: 1; }
        .clip_child { position: absolute; left: -20px; top: -12px; width: 190px; height: 140px; transform-origin: 20% 70%; transform: skew(-45deg, 45deg); background-color: #d00b0b; border-color: #110b0b; border-width: 4px; border-radius: 9px; z-index: 11; }
        .mirror { position: absolute; left: 420px; top: 230px; width: 100px; height: 56px; transform-origin: 50% 50%; transform: scale(-150%, 100%) rotate(180deg); background-color: #d00c0c; border-color: #110c0c; border-width: 3px; border-radius: 8px; z-index: 12; }
        .back { position: absolute; left: 500px; top: 230px; width: 100px; height: 80px; transform-origin: 50px 40px; transform: rotate(-90deg); background-color: #d00d0d; border-color: #110d0d; border-width: 4px; border-radius: 7px; z-index: 3; }
        .front { position: absolute; left: 530px; top: 250px; width: 90px; height: 70px; transform-origin: 50% 50%; transform: skew(45deg, -45deg); background-color: #d00e0e; border-color: #110e0e; border-width: 3px; border-radius: 9px; z-index: 13; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Panel id="rot_turn" class="rot_turn" />
            <Panel id="rot_grad" class="rot_grad" />
            <Panel id="rot_rad" class="rot_rad" />
            <Panel id="skew_turn" class="skew_turn" />
            <Panel id="skew_grad" class="skew_grad" />
            <Panel id="skew_rad" class="skew_rad" />
            <Panel id="axis_x" class="axis_x" />
            <Panel id="axis_y" class="axis_y" />
            <Panel id="list_mix" class="list_mix" />
            <Column id="clip_parent" class="clip_parent">
                <Panel id="clip_child" class="clip_child" />
            </Column>
            <Panel id="mirror" class="mirror" />
            <Panel id="back" class="back" />
            <Panel id="front" class="front" />
        </Row>
    };
    let expectations = [
        NodeExpectation {
            id: "rot_turn",
            fill: Color::rgb(208, 1, 1),
            stroke: Color::rgb(17, 1, 1),
            width: 88.0,
            height: 48.0,
            stroke_width: 4.0,
            corner_radius: 11.0,
        },
        NodeExpectation {
            id: "rot_grad",
            fill: Color::rgb(208, 2, 2),
            stroke: Color::rgb(17, 2, 2),
            width: 90.0,
            height: 50.0,
            stroke_width: 3.0,
            corner_radius: 8.0,
        },
        NodeExpectation {
            id: "rot_rad",
            fill: Color::rgb(208, 3, 3),
            stroke: Color::rgb(17, 3, 3),
            width: 92.0,
            height: 52.0,
            stroke_width: 4.0,
            corner_radius: 9.0,
        },
        NodeExpectation {
            id: "skew_turn",
            fill: Color::rgb(208, 4, 4),
            stroke: Color::rgb(17, 4, 4),
            width: 94.0,
            height: 54.0,
            stroke_width: 3.0,
            corner_radius: 10.0,
        },
        NodeExpectation {
            id: "skew_grad",
            fill: Color::rgb(208, 5, 5),
            stroke: Color::rgb(17, 5, 5),
            width: 96.0,
            height: 56.0,
            stroke_width: 4.0,
            corner_radius: 11.0,
        },
        NodeExpectation {
            id: "skew_rad",
            fill: Color::rgb(208, 6, 6),
            stroke: Color::rgb(17, 6, 6),
            width: 98.0,
            height: 58.0,
            stroke_width: 3.0,
            corner_radius: 12.0,
        },
        NodeExpectation {
            id: "axis_x",
            fill: Color::rgb(208, 7, 7),
            stroke: Color::rgb(17, 7, 7),
            width: 100.0,
            height: 60.0,
            stroke_width: 4.0,
            corner_radius: 13.0,
        },
        NodeExpectation {
            id: "axis_y",
            fill: Color::rgb(208, 8, 8),
            stroke: Color::rgb(17, 8, 8),
            width: 102.0,
            height: 62.0,
            stroke_width: 3.0,
            corner_radius: 14.0,
        },
        NodeExpectation {
            id: "list_mix",
            fill: Color::rgb(208, 9, 9),
            stroke: Color::rgb(17, 9, 9),
            width: 112.0,
            height: 60.0,
            stroke_width: 5.0,
            corner_radius: 12.0,
        },
        NodeExpectation {
            id: "clip_parent",
            fill: Color::rgb(208, 10, 10),
            stroke: Color::rgb(17, 10, 10),
            width: 150.0,
            height: 100.0,
            stroke_width: 3.0,
            corner_radius: 10.0,
        },
        NodeExpectation {
            id: "clip_child",
            fill: Color::rgb(208, 11, 11),
            stroke: Color::rgb(17, 11, 11),
            width: 190.0,
            height: 140.0,
            stroke_width: 4.0,
            corner_radius: 9.0,
        },
        NodeExpectation {
            id: "mirror",
            fill: Color::rgb(208, 12, 12),
            stroke: Color::rgb(17, 12, 12),
            width: 100.0,
            height: 56.0,
            stroke_width: 3.0,
            corner_radius: 8.0,
        },
        NodeExpectation {
            id: "back",
            fill: Color::rgb(208, 13, 13),
            stroke: Color::rgb(17, 13, 13),
            width: 100.0,
            height: 80.0,
            stroke_width: 4.0,
            corner_radius: 7.0,
        },
        NodeExpectation {
            id: "front",
            fill: Color::rgb(208, 14, 14),
            stroke: Color::rgb(17, 14, 14),
            width: 90.0,
            height: 70.0,
            stroke_width: 3.0,
            corner_radius: 9.0,
        },
    ];
    let target = RenderTarget::new(720, 560);
    let units = compute_layout(&view_node, &unit_sheet, target);
    let degs = compute_layout(&view_node, &deg_sheet, target);
    assert_display_lists_equal(&units, &degs);
    assert_commands_match_nodes(&units, &expectations);
    assert_commands_match_nodes(&degs, &expectations);

    let clip_parent = node_by_id(&units, "clip_parent");
    let clip_child = node_by_id(&units, "clip_child");
    let viewport = ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 720.0, 560.0));
    let margin = clip_parent.overflow_clip_margin;
    assert_eq!(margin, 11.0);
    let tight = ConvexPolygon::from_rect(clip_parent.local_border_box)
        .transformed(clip_parent.local_to_final)
        .intersection(&viewport);
    let expanded_local = Rect::new(
        clip_parent.local_border_box.x - margin,
        clip_parent.local_border_box.y - margin,
        clip_parent.local_border_box.width + margin * 2.0,
        clip_parent.local_border_box.height + margin * 2.0,
    );
    let expanded = ConvexPolygon::from_rect(expanded_local)
        .transformed(clip_parent.local_to_final)
        .intersection(&viewport);
    assert_polygon_close(&clip_child.clip_polygon, &expanded, "clip child margin");
    assert!(clip_child.clip_polygon.area() > tight.area());
    assert_ne!(
        clip_child.clip_polygon,
        ConvexPolygon::from_rect(clip_child.clip_rect)
    );
    assert!(clip_parent.stacking_order < clip_child.stacking_order);

    let back = node_by_id(&units, "back");
    let front = node_by_id(&units, "front");
    assert!(back.stacking_order < front.stacking_order);
    let commands = units.display_list().commands;
    let fill_index = |color| {
        commands
            .iter()
            .position(
                |command| matches!(command, DrawCommand::FillRect(fill) if fill.color == color),
            )
            .unwrap_or_else(|| panic!("missing fill color {color:?}"))
    };
    assert!(fill_index(Color::rgb(208, 13, 13)) < fill_index(Color::rgb(208, 14, 14)));
}

#[test]
fn singular_overflow_and_zero_size_emit_no_visible_commands() {
    let unit_sheet = style! { "
        .root { width: 520px; height: 360px; }
        .control { position: absolute; left: 16px; top: 16px; width: 72px; height: 34px; transform-origin: 12px 8px; transform: rotate(0.25turn); background-color: #00aa00; border-color: #001100; border-width: 2px; border-radius: 6px; z-index: 1; }
        .singular_pair { position: absolute; left: 120px; top: 16px; width: 72px; height: 34px; transform-origin: 12px 8px; transform: skew(50grad, 50grad); background-color: #aa0001; border-color: #220001; border-width: 3px; border-radius: 7px; z-index: 2; }
        .singular_x { position: absolute; left: 220px; top: 16px; width: 72px; height: 34px; transform-origin: 12px 8px; transform: skewX(100grad); background-color: #aa0002; border-color: #220002; border-width: 3px; border-radius: 7px; z-index: 3; }
        .singular_mixed { position: absolute; left: 320px; top: 16px; width: 72px; height: 34px; transform-origin: 12px 8px; transform: rotate(0.25turn) scale(0, 1); background-color: #aa0003; border-color: #220003; border-width: 3px; border-radius: 7px; z-index: 4; }
        .overflowed { position: absolute; left: 16px; top: 120px; width: 72px; height: 34px; transform-origin: 12px 8px; transform: scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) rotate(0.5turn); background-color: #aa0004; border-color: #220004; border-width: 3px; border-radius: 7px; z-index: 5; }
        .zero_width { position: absolute; left: 130px; top: 120px; width: 0px; height: 34px; transform-origin: 0px 8px; transform: rotate(0.5turn); background-color: #aa0005; border-color: #220005; border-width: 3px; border-radius: 7px; z-index: 6; }
        .zero_height { position: absolute; left: 240px; top: 120px; width: 72px; height: 0px; transform-origin: 12px 0px; transform: skew(50grad, -50grad); background-color: #aa0006; border-color: #220006; border-width: 3px; border-radius: 7px; z-index: 7; }
        .zero_both { position: absolute; left: 360px; top: 120px; width: 0px; height: 0px; transform-origin: 0px 0px; transform: skewX(0.125turn); background-color: #aa0007; border-color: #220007; border-width: 3px; border-radius: 7px; z-index: 8; }
    " };
    let deg_sheet = style! { "
        .root { width: 520px; height: 360px; }
        .control { position: absolute; left: 16px; top: 16px; width: 72px; height: 34px; transform-origin: 12px 8px; transform: rotate(90deg); background-color: #00aa00; border-color: #001100; border-width: 2px; border-radius: 6px; z-index: 1; }
        .singular_pair { position: absolute; left: 120px; top: 16px; width: 72px; height: 34px; transform-origin: 12px 8px; transform: skew(45deg, 45deg); background-color: #aa0001; border-color: #220001; border-width: 3px; border-radius: 7px; z-index: 2; }
        .singular_x { position: absolute; left: 220px; top: 16px; width: 72px; height: 34px; transform-origin: 12px 8px; transform: skewX(90deg); background-color: #aa0002; border-color: #220002; border-width: 3px; border-radius: 7px; z-index: 3; }
        .singular_mixed { position: absolute; left: 320px; top: 16px; width: 72px; height: 34px; transform-origin: 12px 8px; transform: rotate(90deg) scale(0, 1); background-color: #aa0003; border-color: #220003; border-width: 3px; border-radius: 7px; z-index: 4; }
        .overflowed { position: absolute; left: 16px; top: 120px; width: 72px; height: 34px; transform-origin: 12px 8px; transform: scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) scale(1000000, 1000000) rotate(180deg); background-color: #aa0004; border-color: #220004; border-width: 3px; border-radius: 7px; z-index: 5; }
        .zero_width { position: absolute; left: 130px; top: 120px; width: 0px; height: 34px; transform-origin: 0px 8px; transform: rotate(180deg); background-color: #aa0005; border-color: #220005; border-width: 3px; border-radius: 7px; z-index: 6; }
        .zero_height { position: absolute; left: 240px; top: 120px; width: 72px; height: 0px; transform-origin: 12px 0px; transform: skew(45deg, -45deg); background-color: #aa0006; border-color: #220006; border-width: 3px; border-radius: 7px; z-index: 7; }
        .zero_both { position: absolute; left: 360px; top: 120px; width: 0px; height: 0px; transform-origin: 0px 0px; transform: skewX(45deg); background-color: #aa0007; border-color: #220007; border-width: 3px; border-radius: 7px; z-index: 8; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Panel id="control" class="control" />
            <Panel id="singular_pair" class="singular_pair" />
            <Panel id="singular_x" class="singular_x" />
            <Panel id="singular_mixed" class="singular_mixed" />
            <Panel id="overflowed" class="overflowed" />
            <Panel id="zero_width" class="zero_width" />
            <Panel id="zero_height" class="zero_height" />
            <Panel id="zero_both" class="zero_both" />
        </Row>
    };
    let target = RenderTarget::new(520, 360);
    let units = compute_layout(&view_node, &unit_sheet, target);
    let degs = compute_layout(&view_node, &deg_sheet, target);
    assert_display_lists_equal(&units, &degs);
    for id in [
        "singular_pair",
        "singular_x",
        "singular_mixed",
        "overflowed",
    ] {
        let node = node_by_id(&units, id);
        assert_eq!(node.local_to_final.inverse(), None, "{id}");
        assert!(!node.visible, "{id}");
    }
    for id in ["zero_width", "zero_height", "zero_both"] {
        let node = node_by_id(&units, id);
        assert!(!node.visible, "{id}");
    }
    assert_eq!(node_by_id(&units, "zero_width").local_border_box.width, 0.0);
    assert_eq!(
        node_by_id(&units, "zero_height").local_border_box.height,
        0.0
    );
    assert_eq!(node_by_id(&units, "zero_both").local_border_box.width, 0.0);
    assert_eq!(node_by_id(&units, "zero_both").local_border_box.height, 0.0);

    let commands = units.display_list().commands;
    assert_eq!(commands.len(), 2);
    match (&commands[0], &commands[1]) {
        (DrawCommand::FillRect(fill), DrawCommand::StrokeRect(stroke)) => {
            assert_eq!(fill.color, Color::rgb(0, 170, 0));
            assert_eq!(stroke.color, Color::rgb(0, 17, 0));
        }
        other => panic!("expected only the control node commands, got {other:?}"),
    }
    let invalid_colors = [
        Color::rgb(170, 0, 1),
        Color::rgb(170, 0, 2),
        Color::rgb(170, 0, 3),
        Color::rgb(170, 0, 4),
        Color::rgb(170, 0, 5),
        Color::rgb(170, 0, 6),
        Color::rgb(170, 0, 7),
    ];
    assert!(commands.iter().all(|command| match command {
        DrawCommand::FillRect(fill) => !invalid_colors.contains(&fill.color),
        DrawCommand::StrokeRect(stroke) => !invalid_colors.contains(&stroke.color),
    }));
}
