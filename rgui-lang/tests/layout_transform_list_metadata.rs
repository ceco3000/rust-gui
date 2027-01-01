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
fn single_functions_publish_legacy_values_and_programmatic_singleton_defaults_them() {
    let sheet = style! { "
        .root { width: 260px; height: 180px; align-items: flex-start; }
        .translate_node { position: absolute; left: 10px; top: 10px; width: 40px; height: 30px; transform: translate(7px, -3px); }
        .scale_node { position: absolute; left: 10px; top: 50px; width: 40px; height: 30px; transform: scale(2, -3); }
        .rotate_node { position: absolute; left: 10px; top: 90px; width: 40px; height: 30px; transform: rotate(-181deg); }
        .skew_node { position: absolute; left: 10px; top: 130px; width: 40px; height: 30px; transform: skew(10deg, -20deg); }
    " };
    let singleton = TransformList::new(&[TransformFunction::Translate {
        x: Length::Px(4.0),
        y: Length::Px(6.0),
    }])
    .unwrap();
    let sheet = StyleSheet::merge([
        sheet,
        StyleSheet::new(vec![class_rule(
            "programmatic",
            Style {
                transform: Some(Transform::List(singleton)),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(3.0),
                    y: Length::Px(5.0),
                }),
                ..Style::default()
            },
        )]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="translate" class="translate_node" />
            <Panel id="scale" class="scale_node" />
            <Panel id="rotate" class="rotate_node" />
            <Panel id="skew" class="skew_node" />
            <Panel id="programmatic" class="programmatic" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(260, 180));

    let translate = node_by_id(&tree, "translate");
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

    let scale = node_by_id(&tree, "scale");
    assert_eq!(
        scale.transform_list.unwrap().as_slice(),
        &[TransformFunction::Scale { x: 2.0, y: -3.0 }]
    );
    assert_eq!(scale.translate, Point::new(0.0, 0.0));
    assert_eq!(scale.scale, Point::new(2.0, -3.0));
    assert_eq!(scale.rotate, 0.0);

    let rotate = node_by_id(&tree, "rotate");
    assert_eq!(
        rotate.transform_list.unwrap().as_slice(),
        &[TransformFunction::Rotate { degrees: 179.0 }]
    );
    assert_eq!(rotate.rotate, 179.0);

    let skew = node_by_id(&tree, "skew");
    assert_eq!(
        skew.transform_list.unwrap().as_slice(),
        &[TransformFunction::Skew {
            x_degrees: 10.0,
            y_degrees: -20.0
        }]
    );
    assert_eq!((skew.skew_x_degrees, skew.skew_y_degrees), (10.0, -20.0));

    let programmatic = node_by_id(&tree, "programmatic");
    assert_eq!(programmatic.transform_list, Some(singleton));
    assert_legacy_defaults(programmatic);
    assert_eq!(programmatic.transform_origin, Point::new(3.0, 5.0));
    assert_eq!(programmatic.local_to_final, Affine2D::translation(4.0, 6.0));
}

#[test]
fn two_to_eight_item_lists_preserve_order_duplicates_units_and_default_projection() {
    let eight = [
        TransformFunction::Translate {
            x: Length::Px(1.0),
            y: Length::Px(2.0),
        },
        TransformFunction::Scale { x: 1.0, y: 1.0 },
        TransformFunction::Translate {
            x: Length::Px(1.0),
            y: Length::Px(2.0),
        },
        TransformFunction::Rotate { degrees: 0.0 },
        TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: 0.0,
        },
        TransformFunction::Scale { x: 2.0, y: 3.0 },
        TransformFunction::Rotate { degrees: -30.0 },
        TransformFunction::Translate {
            x: Length::Px(5.0),
            y: Length::Px(-6.0),
        },
    ];
    let list = TransformList::new(&eight).unwrap();
    let sheet = style! { "
        .root { width: 240px; height: 140px; align-items: flex-start; }
        .two { transform: scale(2, 3) rotate(30deg); }
    " };
    let sheet = StyleSheet::merge([
        sheet,
        StyleSheet::new(vec![class_rule(
            "eight",
            Style {
                transform: Some(Transform::List(list)),
                ..Style::default()
            },
        )]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="two" class="two" />
            <Panel id="eight" class="eight" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 140));
    let two = node_by_id(&tree, "two");
    let eight_node = node_by_id(&tree, "eight");

    assert_eq!(two.transform_list.unwrap().len(), 2);
    assert_eq!(
        two.transform_list.unwrap().as_slice(),
        &[
            TransformFunction::Scale { x: 2.0, y: 3.0 },
            TransformFunction::Rotate { degrees: 30.0 },
        ]
    );
    assert_legacy_defaults(two);

    assert_eq!(eight_node.transform_list, Some(list));
    assert_eq!(eight_node.transform_list.unwrap().as_slice(), &eight);
    assert_legacy_defaults(eight_node);
}

#[test]
fn explicit_unit_and_zero_lists_remain_present_with_identity_or_singular_matrix() {
    let unit_sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .unit { position: absolute; left: 20px; top: 30px; width: 40px; height: 25px; transform: translate(0px, 0px) rotate(0deg); }
        .zero { position: absolute; left: 20px; top: 70px; width: 40px; height: 25px; transform: translate(0px, 0px) rotate(0deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="unit" class="unit" />
            <Panel id="zero" class="zero" />
        </Row>
    };
    let unit_tree = compute_layout(&view_node, &unit_sheet, RenderTarget::new(200, 120));
    let unit = node_by_id(&unit_tree, "unit");
    assert_eq!(unit.transform_list.unwrap().len(), 2);
    assert_eq!(unit.local_to_final, Affine2D::translation(20.0, 30.0));
    assert_eq!(unit.border_polygon.bounds(), unit.border_box);
    assert!(unit.local_to_final.inverse().is_some());
    assert_legacy_defaults(unit);

    let zero_list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Scale { x: 0.0, y: 0.0 },
    ])
    .unwrap();
    let zero_sheet = StyleSheet::merge([
        style! { "
            .root { width: 200px; height: 120px; align-items: flex-start; }
            .zero { position: absolute; left: 20px; top: 70px; width: 40px; height: 25px; }
        " },
        StyleSheet::new(vec![class_rule(
            "zero",
            Style {
                transform: Some(Transform::List(zero_list)),
                ..Style::default()
            },
        )]),
    ]);
    let zero_tree = compute_layout(&view_node, &zero_sheet, RenderTarget::new(200, 120));
    let zero = node_by_id(&zero_tree, "zero");
    assert_eq!(zero.transform_list, Some(zero_list));
    assert!(zero.local_to_final.inverse().is_none());
    assert!(!zero.visible);
    assert_legacy_defaults(zero);
}

#[test]
fn ancestor_lists_are_not_accumulated_into_descendant_metadata() {
    let parent_list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(12.0),
            y: Length::Px(-4.0),
        },
        TransformFunction::Scale { x: 2.0, y: 0.5 },
    ])
    .unwrap();
    let own_list = TransformList::new(&[
        TransformFunction::Rotate { degrees: 15.0 },
        TransformFunction::Translate {
            x: Length::Px(3.0),
            y: Length::Px(4.0),
        },
    ])
    .unwrap();
    let sheet = StyleSheet::merge([
        style! { "
            .root { width: 240px; height: 140px; align-items: flex-start; }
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
                    transform: Some(Transform::List(own_list)),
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
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 140));
    let parent = node_by_id(&tree, "parent");
    let plain = node_by_id(&tree, "plain");
    let own = node_by_id(&tree, "own");

    assert_eq!(parent.transform_list, Some(parent_list));
    assert_eq!(plain.transform_list, None);
    assert_eq!(own.transform_list, Some(own_list));
    let inverse = own
        .local_to_final
        .inverse()
        .expect("invertible final affine");
    let local = Point::new(10.0, 5.0);
    let mapped = own
        .local_to_final
        .map_point(local)
        .expect("finite forward map");
    let recovered = inverse.map_point(mapped).expect("finite inverse map");
    assert!((recovered.x - local.x).abs() <= 1e-4);
    assert!((recovered.y - local.y).abs() <= 1e-4);
}

#[test]
fn repeated_list_layout_publishes_identical_metadata_and_geometry() {
    let sheet = style! { "
        .root { width: 260px; height: 160px; align-items: flex-start; }
        .target { position: absolute; left: 30px; top: 20px; width: 80px; height: 50px; transform: translate(8px, -5px) rotate(25deg) scale(1.5, 0.75) skew(8deg, -4deg); transform-origin: 10px 12px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="target" class="target" /></Row>
    };
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(260, 160));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(260, 160));
    let first_target = node_by_id(&first, "target");
    let second_target = node_by_id(&second, "target");

    assert_eq!(first.nodes(), second.nodes());
    assert_eq!(first_target.transform_list, second_target.transform_list);
    assert_eq!(first_target.transform_list.unwrap().len(), 4);
}
