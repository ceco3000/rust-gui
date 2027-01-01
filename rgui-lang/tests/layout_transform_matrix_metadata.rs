use rgui_graphics_core::{Affine2D, Point, RenderTarget};
use rgui_lang::Length;
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Selector, SelectorPart, Style, StyleRule,
    StyleSheet, Transform, TransformFunction, TransformList, TransformOrigin, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn matrix_function(a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32) -> TransformFunction {
    TransformFunction::Matrix { a, b, c, d, tx, ty }
}

fn assert_legacy_defaults(node: &LayoutNode) {
    assert_eq!(node.translate, Point::new(0.0, 0.0));
    assert_eq!(node.scale, Point::new(1.0, 1.0));
    assert_eq!(node.rotate, 0.0);
    assert_eq!(node.skew_x_degrees, 0.0);
    assert_eq!(node.skew_y_degrees, 0.0);
}

#[test]
fn absent_transform_and_origin_only_publish_none() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .plain { width: 50px; height: 30px; flex-shrink: 0; }
        .origin_only { width: 60px; height: 40px; flex-shrink: 0; transform-origin: 7px 9px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="plain" class="plain" />
            <Panel id="origin_only" class="origin_only" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let root = tree.node(tree.root()).expect("root node");
    let plain = node_by_id(&tree, "plain");
    let origin_only = node_by_id(&tree, "origin_only");

    assert_eq!(root.transform_list, None);
    assert_eq!(plain.transform_list, None);
    assert_eq!(origin_only.transform_list, None);
    assert_eq!(origin_only.transform_origin, Point::new(7.0, 9.0));
    assert_legacy_defaults(plain);
    assert_legacy_defaults(origin_only);
}

#[test]
fn single_matrix_lists_publish_matrix_items_and_default_legacy_fields() {
    let sheet = style! { "
        .root { width: 320px; height: 180px; align-items: flex-start; }
        .slot { position: absolute; left: 10px; top: 10px; width: 40px; height: 30px; }
        .nonunit { transform: matrix(2, 0.5, -0.25, 3, 10, -4.5); }
        .unit { transform: matrix(1, 0, 0, 1, 0, 0); }
        .zero { transform: matrix(0, 0, 0, 0, 0, 0); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="nonunit" class="slot nonunit" />
            <Panel id="unit" class="slot unit" />
            <Panel id="zero" class="slot zero" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 180));
    let nonunit = node_by_id(&tree, "nonunit");
    let unit = node_by_id(&tree, "unit");
    let zero = node_by_id(&tree, "zero");

    assert_eq!(
        nonunit.transform_list,
        Some(
            TransformList::new(&[matrix_function(2.0, 0.5, -0.25, 3.0, 10.0, -4.5)])
                .expect("single matrix")
        )
    );
    assert_eq!(
        unit.transform_list,
        Some(
            TransformList::new(&[matrix_function(1.0, 0.0, 0.0, 1.0, 0.0, 0.0)])
                .expect("unit matrix")
        )
    );
    assert_eq!(
        zero.transform_list,
        Some(
            TransformList::new(&[matrix_function(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)])
                .expect("zero matrix")
        )
    );
    assert!(unit.local_to_final.inverse().is_some());
    assert!(zero.local_to_final.inverse().is_none());
    assert_legacy_defaults(nonunit);
    assert_legacy_defaults(unit);
    assert_legacy_defaults(zero);
}

#[test]
fn matrix_lists_preserve_two_to_eight_items_order_duplicates_units_and_zero() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .slot { position: absolute; left: 10px; top: 10px; width: 40px; height: 30px; }
        .two { transform: matrix(1, 0, 0, 1, 4, 5) matrix(1, 0, 0, 1, 4, 5); }
        .three { transform: translate(3px, 4px) matrix(0, 1, -1, 0, 10, 20) rotate(15deg); }
        .eight { transform: matrix(1, 0, 0, 1, 0, 0) matrix(0, 0, 0, 0, 0, 0) translate(2px, 3px) rotate(5deg) scale(1.5, 0.5) skew(4deg, -3deg) matrix(2, 0.1, 0.2, 3, 6, 7) rotate(0deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="two" class="slot two" />
            <Panel id="three" class="slot three" />
            <Panel id="eight" class="slot eight" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let two = node_by_id(&tree, "two");
    let three = node_by_id(&tree, "three");
    let eight = node_by_id(&tree, "eight");
    let duplicate = matrix_function(1.0, 0.0, 0.0, 1.0, 4.0, 5.0);
    let three_items = [
        TransformFunction::Translate {
            x: Length::Px(3.0),
            y: Length::Px(4.0),
        },
        matrix_function(0.0, 1.0, -1.0, 0.0, 10.0, 20.0),
        TransformFunction::Rotate { degrees: 15.0 },
    ];
    let eight_items = [
        matrix_function(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
        matrix_function(0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        TransformFunction::Translate {
            x: Length::Px(2.0),
            y: Length::Px(3.0),
        },
        TransformFunction::Rotate { degrees: 5.0 },
        TransformFunction::Scale { x: 1.5, y: 0.5 },
        TransformFunction::Skew {
            x_degrees: 4.0,
            y_degrees: -3.0,
        },
        matrix_function(2.0, 0.1, 0.2, 3.0, 6.0, 7.0),
        TransformFunction::Rotate { degrees: 0.0 },
    ];

    assert_eq!(
        two.transform_list.unwrap().as_slice(),
        &[duplicate, duplicate]
    );
    assert_eq!(three.transform_list.unwrap().as_slice(), &three_items);
    assert_eq!(eight.transform_list.unwrap().len(), 8);
    assert_eq!(eight.transform_list.unwrap().as_slice(), &eight_items);
    assert_legacy_defaults(two);
    assert_legacy_defaults(three);
    assert_legacy_defaults(eight);

    let base = style! { "
        .root { width: 260px; height: 160px; align-items: flex-start; }
        .target { width: 40px; height: 30px; flex-shrink: 0; }
    " };
    let base_view: ViewNode<()> = view! {
        <Row class="root"><Panel id="target" class="target" /></Row>
    };
    for length in 2usize..=8 {
        let unit = matrix_function(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        let zero = matrix_function(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        let mut functions = Vec::with_capacity(length);
        functions.push(unit);
        functions.push(unit);
        if length > 2 {
            for index in 2..(length - 1) {
                functions.push(match index % 4 {
                    0 => TransformFunction::Translate {
                        x: Length::Px(2.0),
                        y: Length::Px(-3.0),
                    },
                    1 => TransformFunction::Scale { x: 1.5, y: 0.5 },
                    2 => TransformFunction::Rotate { degrees: 20.0 },
                    _ => matrix_function(2.0, 0.25, -0.5, 1.5, 4.0, -2.0),
                });
            }
            functions.push(zero);
        }
        let list = TransformList::new(&functions).expect("normalized matrix list");
        let sheet = StyleSheet::merge([
            base.clone(),
            StyleSheet::new(vec![class_rule(
                "target",
                Style {
                    transform: Some(Transform::List(list)),
                    ..Style::default()
                },
            )]),
        ]);
        let tree = compute_layout(&base_view, &sheet, RenderTarget::new(260, 160));
        let target = node_by_id(&tree, "target");
        assert_eq!(target.transform_list, Some(list));
        assert_eq!(target.transform_list.unwrap().len(), length);
        assert_eq!(target.transform_list.unwrap().as_slice(), &functions);
        assert_legacy_defaults(target);
    }
}

#[test]
fn programmatic_single_matrix_and_singleton_lists_default_legacy_fields() {
    let translate_singleton = TransformList::new(&[TransformFunction::Translate {
        x: Length::Px(4.0),
        y: Length::Px(6.0),
    }])
    .unwrap();
    let matrix_singleton =
        TransformList::new(&[matrix_function(2.0, 0.25, -0.5, 3.0, 7.0, -8.0)]).unwrap();
    let sheet = StyleSheet::merge([
        style! { "
            .root { width: 280px; height: 160px; align-items: flex-start; }
            .slot { position: absolute; left: 10px; top: 10px; width: 40px; height: 30px; }
        " },
        StyleSheet::new(vec![
            class_rule(
                "translate_list",
                Style {
                    transform: Some(Transform::List(translate_singleton)),
                    ..Style::default()
                },
            ),
            class_rule(
                "matrix_list",
                Style {
                    transform: Some(Transform::List(matrix_singleton)),
                    transform_origin: Some(TransformOrigin {
                        x: Length::Px(3.0),
                        y: Length::Px(5.0),
                    }),
                    ..Style::default()
                },
            ),
            class_rule(
                "matrix_direct",
                Style {
                    transform: Some(Transform::Matrix {
                        a: 2.0,
                        b: 0.25,
                        c: -0.5,
                        d: 3.0,
                        tx: 7.0,
                        ty: -8.0,
                    }),
                    ..Style::default()
                },
            ),
        ]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="translate_list" class="slot translate_list" />
            <Panel id="matrix_list" class="slot matrix_list" />
            <Panel id="matrix_direct" class="slot matrix_direct" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(280, 160));
    let translate_list = node_by_id(&tree, "translate_list");
    let matrix_list = node_by_id(&tree, "matrix_list");
    let matrix_direct = node_by_id(&tree, "matrix_direct");

    assert_eq!(translate_list.transform_list, Some(translate_singleton));
    assert_eq!(matrix_list.transform_list, Some(matrix_singleton));
    assert_eq!(matrix_direct.transform_list, Some(matrix_singleton));
    assert_eq!(matrix_list.transform_origin, Point::new(3.0, 5.0));
    assert_legacy_defaults(translate_list);
    assert_legacy_defaults(matrix_list);
    assert_legacy_defaults(matrix_direct);
    assert_eq!(
        translate_list.local_to_final,
        Affine2D::translation(14.0, 16.0)
    );
}

#[test]
fn legacy_single_functions_keep_one_eighteen_field_projection() {
    let sheet = style! { "
        .root { width: 280px; height: 180px; align-items: flex-start; }
        .slot { position: absolute; left: 10px; top: 10px; width: 40px; height: 30px; }
        .translate_node { transform: translate(7px, -3px); }
        .scale_node { transform: scale(2, -3); }
        .rotate_node { transform: rotate(-181deg); }
        .skew_node { transform: skew(10deg, -20deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="translate" class="slot translate_node" />
            <Panel id="scale" class="slot scale_node" />
            <Panel id="rotate" class="slot rotate_node" />
            <Panel id="skew" class="slot skew_node" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(280, 180));
    let translate = node_by_id(&tree, "translate");
    let scale = node_by_id(&tree, "scale");
    let rotate = node_by_id(&tree, "rotate");
    let skew = node_by_id(&tree, "skew");

    assert_eq!(
        translate.transform_list.unwrap().as_slice(),
        &[TransformFunction::Translate {
            x: Length::Px(7.0),
            y: Length::Px(-3.0)
        }]
    );
    assert_eq!(translate.translate, Point::new(7.0, -3.0));
    assert_eq!(translate.scale, Point::new(1.0, 1.0));
    assert_eq!(translate.rotate, 0.0);
    assert_eq!(
        (translate.skew_x_degrees, translate.skew_y_degrees),
        (0.0, 0.0)
    );

    assert_eq!(
        scale.transform_list.unwrap().as_slice(),
        &[TransformFunction::Scale { x: 2.0, y: -3.0 }]
    );
    assert_eq!(scale.translate, Point::new(0.0, 0.0));
    assert_eq!(scale.scale, Point::new(2.0, -3.0));
    assert_eq!(scale.rotate, 0.0);

    assert_eq!(
        rotate.transform_list.unwrap().as_slice(),
        &[TransformFunction::Rotate { degrees: 179.0 }]
    );
    assert_eq!(rotate.rotate, 179.0);

    assert_eq!(
        skew.transform_list.unwrap().as_slice(),
        &[TransformFunction::Skew {
            x_degrees: 10.0,
            y_degrees: -20.0,
        }]
    );
    assert_eq!((skew.skew_x_degrees, skew.skew_y_degrees), (10.0, -20.0));
}

#[test]
fn ancestor_matrix_lists_are_not_accumulated_into_descendant_metadata() {
    let parent_list = TransformList::new(&[
        matrix_function(2.0, 0.0, 0.0, 0.5, 12.0, -4.0),
        TransformFunction::Translate {
            x: Length::Px(3.0),
            y: Length::Px(2.0),
        },
    ])
    .unwrap();
    let own_list = TransformList::new(&[matrix_function(1.0, 0.25, -0.2, 1.0, 5.0, 6.0)]).unwrap();
    let sheet = StyleSheet::merge([
        style! { "
            .root { width: 260px; height: 160px; align-items: flex-start; }
            .child { width: 50px; height: 30px; flex-shrink: 0; }
        " },
        StyleSheet::new(vec![
            class_rule(
                "parent",
                Style {
                    transform: Some(Transform::List(parent_list)),
                    ..Style::default()
                },
            ),
            class_rule(
                "own",
                Style {
                    transform: Some(Transform::Matrix {
                        a: 1.0,
                        b: 0.25,
                        c: -0.2,
                        d: 1.0,
                        tx: 5.0,
                        ty: 6.0,
                    }),
                    ..Style::default()
                },
            ),
        ]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="parent" class="parent">
                <Panel id="plain" class="child" />
                <Panel id="own" class="own child" />
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(260, 160));
    let parent = node_by_id(&tree, "parent");
    let plain = node_by_id(&tree, "plain");
    let own = node_by_id(&tree, "own");

    assert_eq!(parent.transform_list, Some(parent_list));
    assert_eq!(plain.transform_list, None);
    assert_eq!(own.transform_list, Some(own_list));
    assert_legacy_defaults(parent);
    assert_legacy_defaults(plain);
    assert_legacy_defaults(own);
}
