use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, RenderTarget};
use rgui_lang::Length;
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, TransformFunction, TransformList, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn list_affine(functions: &[TransformFunction]) -> Affine2D {
    functions
        .iter()
        .copied()
        .fold(Affine2D::IDENTITY, |accumulator, function| {
            let next = match function {
                TransformFunction::Translate {
                    x: Length::Px(x),
                    y: Length::Px(y),
                } => Affine2D::translation(x, y),
                TransformFunction::Translate { .. } => {
                    panic!("legacy affine helper only accepts pixel translate")
                }
                TransformFunction::Scale { x, y } => Affine2D::scaling(x, y),
                TransformFunction::Rotate { degrees } => Affine2D::rotation_degrees(degrees),
                TransformFunction::Skew {
                    x_degrees,
                    y_degrees,
                } => Affine2D::skew_degrees(x_degrees, y_degrees),
                TransformFunction::Matrix { a, b, c, d, tx, ty } => Affine2D { a, b, c, d, tx, ty },
            };
            accumulator.after(next)
        })
}

fn own_affine(functions: &[TransformFunction], origin: Point) -> Affine2D {
    Affine2D::translation(origin.x, origin.y)
        .after(list_affine(functions))
        .after(Affine2D::translation(-origin.x, -origin.y))
}

#[test]
fn single_axis_matches_double_axis_exactly_in_layout_and_polygons() {
    let alias_sheet = style! { "
        .root { width: 280px; height: 180px; }
        .x { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: skewX(45deg); }
        .y { position: absolute; left: 60px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: skewY(-30.5deg); }
    " };
    let canonical_sheet = style! { "
        .root { width: 280px; height: 180px; }
        .x1 { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: skew(45deg); }
        .x2 { position: absolute; left: 10px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: skew(45deg, 0deg); }
        .y2 { position: absolute; left: 60px; top: 20px; width: 40px; height: 20px; transform-origin: 4px 3px; transform: skew(0deg, -30.5deg); }
    " };
    let alias_view: ViewNode<()> = view! { <Row class="root">
        <Panel id="x" class="x" /><Panel id="y" class="y" />
    </Row> };
    let canonical_view: ViewNode<()> = view! { <Row class="root">
        <Panel id="x1" class="x1" /><Panel id="x2" class="x2" /><Panel id="y2" class="y2" />
    </Row> };
    let alias_tree = compute_layout(&alias_view, &alias_sheet, RenderTarget::new(280, 180));
    let canonical_tree = compute_layout(
        &canonical_view,
        &canonical_sheet,
        RenderTarget::new(280, 180),
    );
    let x = node_by_id(&alias_tree, "x");
    let x1 = node_by_id(&canonical_tree, "x1");
    let x2 = node_by_id(&canonical_tree, "x2");
    let y = node_by_id(&alias_tree, "y");
    let y2 = node_by_id(&canonical_tree, "y2");
    assert_eq!(
        x.transform_list,
        Some(
            TransformList::new(&[TransformFunction::Skew {
                x_degrees: 45.0,
                y_degrees: 0.0,
            }])
            .expect("skewX alias")
        )
    );
    assert_eq!(
        y.transform_list,
        Some(
            TransformList::new(&[TransformFunction::Skew {
                x_degrees: 0.0,
                y_degrees: -30.5,
            }])
            .expect("skewY alias")
        )
    );
    for (alias, canonical) in [(x, x1), (x, x2), (y, y2)] {
        assert_eq!(alias.transform_list, canonical.transform_list);
        assert_eq!(alias.local_to_final, canonical.local_to_final);
        assert_eq!(alias.border_polygon, canonical.border_polygon);
        assert_eq!(alias.content_polygon, canonical.content_polygon);
        assert_eq!(alias.clip_polygon, canonical.clip_polygon);
        assert_eq!(
            alias.local_to_final.inverse().is_some(),
            canonical.local_to_final.inverse().is_some()
        );
        assert_eq!(
            (alias.border_box, alias.content_box),
            (canonical.border_box, canonical.content_box)
        );
        assert_eq!(alias.border_box, alias.border_polygon.bounds());
        assert_eq!(alias.clip_rect, alias.clip_polygon.bounds());
    }
    let expected = Affine2D::translation(10.0, 20.0)
        .after(Affine2D::translation(4.0, 3.0))
        .after(Affine2D::skew_degrees(45.0, 0.0))
        .after(Affine2D::translation(-4.0, -3.0));
    assert_eq!(x.local_to_final, expected);
    assert_eq!(
        x.border_polygon,
        ConvexPolygon::from_rect(x.local_border_box).transformed(expected)
    );
    assert_eq!(
        y.local_to_final,
        Affine2D::translation(60.0, 20.0)
            .after(Affine2D::translation(4.0, 3.0))
            .after(Affine2D::skew_degrees(0.0, -30.5))
            .after(Affine2D::translation(-4.0, -3.0))
    );
}

#[test]
fn lists_keep_order_apply_origin_once_and_propagate_parent_after_own() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; }
        .forward { position: absolute; left: 20px; top: 10px; width: 50px; height: 20px; transform-origin: 8px 4px; transform: skewX(20deg) translate(10px, 0px); }
        .reverse { position: absolute; left: 100px; top: 10px; width: 50px; height: 20px; transform-origin: 8px 4px; transform: translate(10px, 0px) skewX(20deg); }
        .parent { position: absolute; left: 20px; top: 80px; width: 100px; height: 60px; transform-origin: 10px 5px; transform: rotate(30deg) skewX(15deg); }
        .child { position: absolute; left: 5px; top: 2px; width: 8px; height: 6px; transform-origin: 2px 1px; transform: skewY(-10deg) scale(2, 0.5); }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="forward" class="forward" /><Panel id="reverse" class="reverse" />
        <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let forward = node_by_id(&tree, "forward");
    let reverse = node_by_id(&tree, "reverse");
    let parent = node_by_id(&tree, "parent");
    let child = node_by_id(&tree, "child");
    let expected_forward = Affine2D::translation(20.0, 10.0)
        .after(Affine2D::translation(8.0, 4.0))
        .after(Affine2D::skew_degrees(20.0, 0.0))
        .after(Affine2D::translation(10.0, 0.0))
        .after(Affine2D::translation(-8.0, -4.0));
    let expected_reverse = Affine2D::translation(100.0, 10.0)
        .after(Affine2D::translation(8.0, 4.0))
        .after(Affine2D::translation(10.0, 0.0))
        .after(Affine2D::skew_degrees(20.0, 0.0))
        .after(Affine2D::translation(-8.0, -4.0));
    assert_eq!(forward.local_to_final, expected_forward);
    assert_eq!(reverse.local_to_final, expected_reverse);
    assert_ne!(forward.local_to_final, reverse.local_to_final);
    let parent_list = Affine2D::rotation_degrees(30.0).after(Affine2D::skew_degrees(15.0, 0.0));
    let expected_parent = Affine2D::translation(20.0, 80.0)
        .after(Affine2D::translation(10.0, 5.0))
        .after(parent_list)
        .after(Affine2D::translation(-10.0, -5.0));
    let child_list = Affine2D::skew_degrees(0.0, -10.0).after(Affine2D::scaling(2.0, 0.5));
    let expected_child = expected_parent
        .after(Affine2D::translation(5.0, 2.0))
        .after(Affine2D::translation(2.0, 1.0))
        .after(child_list)
        .after(Affine2D::translation(-2.0, -1.0));
    assert_eq!(parent.local_to_final, expected_parent);
    assert_eq!(child.local_to_final, expected_child);
}

#[test]
fn axis_angles_at_default_and_explicit_origins_match_shared_skew_affine() {
    let sheet = style! { "
        .root { width: 400px; height: 200px; }
        .slot { position: absolute; left: 12px; top: 8px; width: 40px; height: 20px; }
        .x_0 { transform: skewX(0deg); }
        .x_45 { transform: skewX(45deg); }
        .x_135 { transform: skewX(135deg); }
        .x_225 { transform: skewX(225deg); }
        .x_pos { transform: skewX(+15deg); }
        .x_neg { transform: skewX(-30.5deg); }
        .y_0 { transform: skewY(0deg); }
        .y_45 { transform: skewY(45deg); }
        .y_135 { transform: skewY(135deg); }
        .y_225 { transform: skewY(225deg); }
        .y_pos { transform: skewY(+15deg); }
        .y_neg { transform: skewY(-30.5deg); }
        .xe_0 { transform-origin: 4px 3px; transform: skewX(0deg); }
        .xe_45 { transform-origin: 4px 3px; transform: skewX(45deg); }
        .xe_135 { transform-origin: 4px 3px; transform: skewX(135deg); }
        .xe_225 { transform-origin: 4px 3px; transform: skewX(225deg); }
        .xe_pos { transform-origin: 4px 3px; transform: skewX(+15deg); }
        .xe_neg { transform-origin: 4px 3px; transform: skewX(-30.5deg); }
        .ye_0 { transform-origin: 4px 3px; transform: skewY(0deg); }
        .ye_45 { transform-origin: 4px 3px; transform: skewY(45deg); }
        .ye_135 { transform-origin: 4px 3px; transform: skewY(135deg); }
        .ye_225 { transform-origin: 4px 3px; transform: skewY(225deg); }
        .ye_pos { transform-origin: 4px 3px; transform: skewY(+15deg); }
        .ye_neg { transform-origin: 4px 3px; transform: skewY(-30.5deg); }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="x_0" class="slot x_0" /><Panel id="x_45" class="slot x_45" />
        <Panel id="x_135" class="slot x_135" /><Panel id="x_225" class="slot x_225" />
        <Panel id="x_pos" class="slot x_pos" /><Panel id="x_neg" class="slot x_neg" />
        <Panel id="y_0" class="slot y_0" /><Panel id="y_45" class="slot y_45" />
        <Panel id="y_135" class="slot y_135" /><Panel id="y_225" class="slot y_225" />
        <Panel id="y_pos" class="slot y_pos" /><Panel id="y_neg" class="slot y_neg" />
        <Panel id="xe_0" class="slot xe_0" /><Panel id="xe_45" class="slot xe_45" />
        <Panel id="xe_135" class="slot xe_135" /><Panel id="xe_225" class="slot xe_225" />
        <Panel id="xe_pos" class="slot xe_pos" /><Panel id="xe_neg" class="slot xe_neg" />
        <Panel id="ye_0" class="slot ye_0" /><Panel id="ye_45" class="slot ye_45" />
        <Panel id="ye_135" class="slot ye_135" /><Panel id="ye_225" class="slot ye_225" />
        <Panel id="ye_pos" class="slot ye_pos" /><Panel id="ye_neg" class="slot ye_neg" />
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(400, 200));
    let default_origin = Point::new(20.0, 10.0);
    let explicit_origin = Point::new(4.0, 3.0);
    let cases = [
        ("x_0", 0.0_f32, 0.0_f32, default_origin),
        ("x_45", 45.0, 0.0, default_origin),
        ("x_135", 135.0, 0.0, default_origin),
        ("x_225", 225.0, 0.0, default_origin),
        ("x_pos", 15.0, 0.0, default_origin),
        ("x_neg", -30.5, 0.0, default_origin),
        ("y_0", 0.0, 0.0, default_origin),
        ("y_45", 0.0, 45.0, default_origin),
        ("y_135", 0.0, 135.0, default_origin),
        ("y_225", 0.0, 225.0, default_origin),
        ("y_pos", 0.0, 15.0, default_origin),
        ("y_neg", 0.0, -30.5, default_origin),
        ("xe_0", 0.0, 0.0, explicit_origin),
        ("xe_45", 45.0, 0.0, explicit_origin),
        ("xe_135", 135.0, 0.0, explicit_origin),
        ("xe_225", 225.0, 0.0, explicit_origin),
        ("xe_pos", 15.0, 0.0, explicit_origin),
        ("xe_neg", -30.5, 0.0, explicit_origin),
        ("ye_0", 0.0, 0.0, explicit_origin),
        ("ye_45", 0.0, 45.0, explicit_origin),
        ("ye_135", 0.0, 135.0, explicit_origin),
        ("ye_225", 0.0, 225.0, explicit_origin),
        ("ye_pos", 0.0, 15.0, explicit_origin),
        ("ye_neg", 0.0, -30.5, explicit_origin),
    ];
    for (id, x_degrees, y_degrees, origin) in cases {
        let node = node_by_id(&tree, id);
        let expected_functions = [TransformFunction::Skew {
            x_degrees,
            y_degrees,
        }];
        let expected =
            Affine2D::translation(12.0, 8.0).after(own_affine(&expected_functions, origin));
        assert_eq!(node.local_to_final, expected, "{id}");
        assert_eq!(
            node.transform_list,
            Some(TransformList::new(&expected_functions).expect("single axis skew")),
            "{id}"
        );
        assert_eq!(node.transform_origin, origin, "{id}");
        assert_eq!(node.border_box, node.border_polygon.bounds(), "{id}");
        assert_eq!(node.clip_rect, node.clip_polygon.bounds(), "{id}");
        assert!(node.local_to_final.inverse().is_some(), "{id}");
    }
}

#[test]
fn lists_place_axis_skews_first_middle_and_last_with_eight_item_capacity() {
    let sheet = style! { "
        .root { width: 360px; height: 220px; }
        .slot { position: absolute; width: 40px; height: 20px; transform-origin: 4px 3px; }
        .first { left: 10px; top: 10px; transform: skewX(20deg) translate(10px, 0px); }
        .middle { left: 70px; top: 10px; transform: translate(5px, 2px) skewX(-15deg) skewY(10deg) rotate(30deg); }
        .last { left: 130px; top: 10px; transform: rotate(30deg) translate(10px, 0px) skewY(-30.5deg); }
        .eight { left: 190px; top: 10px; transform: translate(1px, 2px) skewX(10deg) rotate(30deg) skew(5deg, -4deg) scale(2, 3) skewY(-15deg) matrix(1, 0, 0, 1, 4, 5) skewY(2deg); }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="first" class="slot first" /><Panel id="middle" class="slot middle" />
        <Panel id="last" class="slot last" /><Panel id="eight" class="slot eight" />
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(360, 220));
    let origin = Point::new(4.0, 3.0);
    let first_functions = [
        TransformFunction::Skew {
            x_degrees: 20.0,
            y_degrees: 0.0,
        },
        TransformFunction::Translate {
            x: Length::Px(10.0),
            y: Length::Px(0.0),
        },
    ];
    let middle_functions = [
        TransformFunction::Translate {
            x: Length::Px(5.0),
            y: Length::Px(2.0),
        },
        TransformFunction::Skew {
            x_degrees: -15.0,
            y_degrees: 0.0,
        },
        TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: 10.0,
        },
        TransformFunction::Rotate { degrees: 30.0 },
    ];
    let last_functions = [
        TransformFunction::Rotate { degrees: 30.0 },
        TransformFunction::Translate {
            x: Length::Px(10.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: -30.5,
        },
    ];
    let eight_functions = [
        TransformFunction::Translate {
            x: Length::Px(1.0),
            y: Length::Px(2.0),
        },
        TransformFunction::Skew {
            x_degrees: 10.0,
            y_degrees: 0.0,
        },
        TransformFunction::Rotate { degrees: 30.0 },
        TransformFunction::Skew {
            x_degrees: 5.0,
            y_degrees: -4.0,
        },
        TransformFunction::Scale { x: 2.0, y: 3.0 },
        TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: -15.0,
        },
        TransformFunction::Matrix {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 4.0,
            ty: 5.0,
        },
        TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: 2.0,
        },
    ];
    for (id, left, functions) in [
        ("first", 10.0, &first_functions[..]),
        ("middle", 70.0, &middle_functions[..]),
        ("last", 130.0, &last_functions[..]),
        ("eight", 190.0, &eight_functions[..]),
    ] {
        let node = node_by_id(&tree, id);
        assert_eq!(
            node.transform_list,
            Some(TransformList::new(functions).expect("valid axis skew list")),
            "{id}"
        );
        assert_eq!(
            node.local_to_final,
            Affine2D::translation(left, 10.0).after(own_affine(functions, origin)),
            "{id}"
        );
    }
    let eight = node_by_id(&tree, "eight");
    assert_eq!(eight.transform_list.expect("eight item list").len(), 8);
}
