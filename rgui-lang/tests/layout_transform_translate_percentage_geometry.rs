use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Length, TransformFunction, TransformList,
    ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn assert_point_close(actual: Point, expected: Point) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-4 && (actual.y - expected.y).abs() <= 1e-4,
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_affine_close(actual: Affine2D, expected: Affine2D) {
    for (name, actual, expected) in [
        ("a", actual.a, expected.a),
        ("b", actual.b, expected.b),
        ("c", actual.c, expected.c),
        ("d", actual.d, expected.d),
        ("tx", actual.tx, expected.tx),
        ("ty", actual.ty, expected.ty),
    ] {
        assert!(
            (actual - expected).abs() <= 1e-4,
            "{name}: expected {expected:?}, got {actual:?}"
        );
    }
}

fn list_affine(functions: &[TransformFunction], width: f32, height: f32) -> Affine2D {
    functions
        .iter()
        .copied()
        .fold(Affine2D::IDENTITY, |accumulator, function| {
            let next = match function {
                TransformFunction::Translate { x, y } => {
                    Affine2D::translation(resolve_translate(x, width), resolve_translate(y, height))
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

fn resolve_translate(value: Length, base: f32) -> f32 {
    match value {
        Length::Px(value) => value,
        Length::Percent(percent) => (f64::from(base) * f64::from(percent) / 100.0) as f32,
    }
}

fn with_origin(transform: Affine2D, origin: Point) -> Affine2D {
    Affine2D::translation(origin.x, origin.y)
        .after(transform)
        .after(Affine2D::translation(-origin.x, -origin.y))
}

#[test]
fn translate_percentages_use_the_final_local_border_box_for_direct_single_axis_and_zero_base_cases()
{
    let sheet = style! { "
        .root { width: 320px; height: 200px; }
        .padded { position: absolute; left: 40px; top: 30px; width: 80px; height: 40px; padding: 5px; transform-origin: 0px 0px; transform: translate(25%, -50%); }
        .single_axis { position: absolute; left: 20px; top: 100px; width: 100px; height: 20px; transform: translateX(-50%); }
        .axis_y { position: absolute; left: 150px; top: 100px; width: 40px; height: 80px; transform: translateY(25%); }
        .zero { position: absolute; left: 10px; top: 10px; width: 0px; height: 0px; transform: translate(50%, 50%); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="padded" class="padded" />
            <Panel id="single_axis" class="single_axis" />
            <Panel id="axis_y" class="axis_y" />
            <Panel id="zero" class="zero" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));

    let padded = node_by_id(&tree, "padded");
    assert_eq!(padded.local_border_box, Rect::new(0.0, 0.0, 80.0, 40.0));
    assert_eq!(padded.local_content_box, Rect::new(5.0, 5.0, 70.0, 30.0));
    assert_eq!(padded.translate, Point::new(20.0, -20.0));
    assert_eq!(padded.local_to_final, Affine2D::translation(60.0, 10.0));
    assert_eq!(padded.border_box, Rect::new(60.0, 10.0, 80.0, 40.0));
    assert_eq!(padded.content_box, Rect::new(65.0, 15.0, 70.0, 30.0));
    assert_eq!(
        padded.border_polygon,
        ConvexPolygon::from_rect(padded.local_border_box).transformed(padded.local_to_final)
    );
    assert_eq!(
        padded.content_polygon,
        ConvexPolygon::from_rect(padded.local_content_box).transformed(padded.local_to_final)
    );

    let single_axis = node_by_id(&tree, "single_axis");
    assert_eq!(single_axis.translate, Point::new(-50.0, 0.0));
    assert_eq!(
        single_axis.local_to_final,
        Affine2D::translation(-30.0, 100.0)
    );
    assert_eq!(
        single_axis.transform_list,
        Some(
            TransformList::new(&[TransformFunction::Translate {
                x: Length::Percent(-50.0),
                y: Length::Px(0.0),
            }])
            .expect("explicit single-axis zero")
        )
    );

    let axis_y = node_by_id(&tree, "axis_y");
    assert_eq!(axis_y.translate, Point::new(0.0, 20.0));
    assert_eq!(axis_y.local_to_final, Affine2D::translation(150.0, 120.0));

    let zero = node_by_id(&tree, "zero");
    assert_eq!(zero.local_border_box.width, 0.0);
    assert_eq!(zero.local_border_box.height, 0.0);
    assert_eq!(zero.translate, Point::new(0.0, 0.0));
    assert_eq!(zero.local_to_final, Affine2D::translation(10.0, 10.0));
    assert_eq!(zero.translate.x.to_bits(), 0.0_f32.to_bits());
    assert_eq!(zero.translate.y.to_bits(), 0.0_f32.to_bits());
}

#[test]
fn translate_percent_lists_keep_function_order_and_apply_origin_once() {
    let sheet = style! { "
        .root { width: 360px; height: 180px; }
        .percent { position: absolute; left: 140px; top: 30px; width: 100px; height: 50px; padding: 4px; transform-origin: 20px 10px; transform: translate(10%, 20%) rotate(30deg) scale(1.25, 0.8); }
        .pixel { position: absolute; left: 140px; top: 30px; width: 100px; height: 50px; padding: 4px; transform-origin: 20px 10px; transform: translate(10px, 10px) rotate(30deg) scale(1.25, 0.8); }
        .reversed_percent { position: absolute; left: 20px; top: 30px; width: 100px; height: 50px; transform-origin: 20px 10px; transform: rotate(30deg) scale(1.25, 0.8) translate(10%, 20%); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="percent" class="percent" />
            <Panel id="pixel" class="pixel" />
            <Panel id="reversed" class="reversed_percent" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(360, 180));
    let percent = node_by_id(&tree, "percent");
    let pixel = node_by_id(&tree, "pixel");
    let reversed = node_by_id(&tree, "reversed");
    let functions = [
        TransformFunction::Translate {
            x: Length::Percent(10.0),
            y: Length::Percent(20.0),
        },
        TransformFunction::Rotate { degrees: 30.0 },
        TransformFunction::Scale { x: 1.25, y: 0.8 },
    ];
    let expected = Affine2D::translation(140.0, 30.0).after(with_origin(
        list_affine(&functions, 100.0, 50.0),
        Point::new(20.0, 10.0),
    ));

    assert_eq!(
        percent.transform_list,
        Some(TransformList::new(&functions).unwrap())
    );
    assert_eq!(percent.local_to_final, expected);
    assert_eq!(pixel.local_to_final, expected);
    assert_eq!(percent.border_polygon, pixel.border_polygon);
    assert_eq!(percent.content_polygon, pixel.content_polygon);
    assert_eq!(
        percent.border_polygon,
        ConvexPolygon::from_rect(percent.local_border_box).transformed(expected)
    );
    assert_eq!(
        percent.content_polygon,
        ConvexPolygon::from_rect(percent.local_content_box).transformed(expected)
    );

    let reversed_expected = Affine2D::translation(20.0, 30.0).after(with_origin(
        list_affine(&[functions[1], functions[2], functions[0]], 100.0, 50.0),
        Point::new(20.0, 10.0),
    ));
    assert_affine_close(reversed.local_to_final, reversed_expected);
    assert_ne!(percent.local_to_final, reversed.local_to_final);
    assert_ne!(percent.border_polygon, reversed.border_polygon);
}

#[test]
fn ancestor_and_child_percentage_translates_compose_as_parent_after_own() {
    let sheet = style! { "
        .root { width: 340px; height: 220px; }
        .parent { position: absolute; left: 20px; top: 15px; width: 120px; height: 80px; transform-origin: 30px 20px; transform: translate(50%, 25%) rotate(20deg); }
        .parent_px { position: absolute; left: 20px; top: 15px; width: 120px; height: 80px; transform-origin: 30px 20px; transform: translate(60px, 20px) rotate(20deg); }
        .child { position: absolute; left: 10px; top: 5px; width: 40px; height: 20px; transform-origin: 10px 5px; transform: translateX(-50%) scale(1.5, 0.5); }
        .child_px { position: absolute; left: 10px; top: 5px; width: 40px; height: 20px; transform-origin: 10px 5px; transform: translateX(-20px) scale(1.5, 0.5); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
            <Column id="parent_px" class="parent_px"><Panel id="child_px" class="child_px" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(340, 220));
    let parent = node_by_id(&tree, "parent");
    let parent_px = node_by_id(&tree, "parent_px");
    let child = node_by_id(&tree, "child");
    let child_px = node_by_id(&tree, "child_px");

    let parent_functions = [
        TransformFunction::Translate {
            x: Length::Percent(50.0),
            y: Length::Percent(25.0),
        },
        TransformFunction::Rotate { degrees: 20.0 },
    ];
    let expected_parent = Affine2D::translation(20.0, 15.0).after(with_origin(
        list_affine(&parent_functions, 120.0, 80.0),
        Point::new(30.0, 20.0),
    ));
    assert_affine_close(parent.local_to_final, expected_parent);
    assert_eq!(parent.local_to_final, parent_px.local_to_final);
    assert_eq!(parent.border_polygon, parent_px.border_polygon);

    let child_functions = [
        TransformFunction::Translate {
            x: Length::Percent(-50.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Scale { x: 1.5, y: 0.5 },
    ];
    let expected_child = expected_parent
        .after(Affine2D::translation(10.0, 5.0))
        .after(with_origin(
            list_affine(&child_functions, 40.0, 20.0),
            Point::new(10.0, 5.0),
        ));
    assert_affine_close(child.local_to_final, expected_child);
    assert_eq!(child.local_to_final, child_px.local_to_final);
    assert_eq!(child.border_polygon, child_px.border_polygon);
    assert_eq!(child.content_polygon, child_px.content_polygon);
    assert_eq!(
        child.border_polygon,
        ConvexPolygon::from_rect(child.local_border_box).transformed(child.local_to_final)
    );
    assert_point_close(
        child
            .local_to_final
            .map_point(Point::new(20.0, 10.0))
            .expect("finite child center"),
        expected_child
            .map_point(Point::new(20.0, 10.0))
            .expect("finite expected center"),
    );
}
