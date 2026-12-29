use rgui_lang::{
    style, AlignItems, FlexBasis, JustifyContent, Selector, SelectorPart, Style, StyleQuery,
    StyleRule, StyleSheet, Tag,
};

#[test]
fn style_macro_builds_ordered_typed_rules() {
    let sheet = style! { "
        .rgui-button { width: 180px; height: 44px; background-color: #2563eb; border-radius: 8px; }
        #primary { background-color: #16a34a; }
        Column .rgui-button-active { border-width: 2px; border-color: #ffffff; }
    " };
    assert_eq!(sheet.rules().len(), 3);
    let rule = &sheet.rules()[0];
    assert_eq!(
        rule.selector.segments[0][0],
        rgui_lang::SelectorPart::Class("rgui-button".into())
    );
    assert_eq!(rule.style.width, Some(180.0));
    assert_eq!(
        rule.style.background_color,
        Some(rgui_graphics_core::Color::rgb(37, 99, 235))
    );
    assert_eq!(rule.style.border_radius, Some(8.0));
}

#[test]
fn later_matching_rule_overrides_earlier_fields() {
    let a = style! { ".base { width: 10px; height: 20px; background-color: #112233; }" };
    let b = style! { ".active { background-color: #445566; }" };
    let merged = StyleSheet::merge([a, b]);
    let resolved = merged.resolve(&rgui_lang::StyleQuery {
        tag: rgui_lang::Tag::Button,
        id: None,
        classes: &["base", "active"],
        ancestors: &[],
    });
    assert_eq!(resolved.width, Some(10.0));
    assert_eq!(resolved.height, Some(20.0));
    assert_eq!(
        resolved.background_color,
        Some(rgui_graphics_core::Color::rgb(68, 85, 102))
    );
}

#[test]
fn descendant_selector_matches_ancestor_chain() {
    let sheet = style! { "Column .active { background-color: #16a34a; }" };
    let matched = sheet.resolve(&rgui_lang::StyleQuery {
        tag: rgui_lang::Tag::Button,
        id: None,
        classes: &["active"],
        ancestors: &[rgui_lang::AncestorQuery {
            tag: rgui_lang::Tag::Column,
            id: None,
            classes: &[],
        }],
    });
    assert_eq!(
        matched.background_color,
        Some(rgui_graphics_core::Color::rgb(22, 163, 74))
    );

    let unmatched = sheet.resolve(&rgui_lang::StyleQuery {
        tag: rgui_lang::Tag::Button,
        id: None,
        classes: &["active"],
        ancestors: &[],
    });
    assert_eq!(unmatched.background_color, None);
}

#[test]
fn descendant_selector_can_skip_intermediate_ancestors() {
    let sheet = style! { "Column .active { background-color: #16a34a; }" };
    let matched = sheet.resolve(&rgui_lang::StyleQuery {
        tag: rgui_lang::Tag::Button,
        id: None,
        classes: &["active"],
        ancestors: &[
            rgui_lang::AncestorQuery {
                tag: rgui_lang::Tag::Column,
                id: None,
                classes: &[],
            },
            rgui_lang::AncestorQuery {
                tag: rgui_lang::Tag::Panel,
                id: None,
                classes: &[],
            },
        ],
    });
    assert_eq!(
        matched.background_color,
        Some(rgui_graphics_core::Color::rgb(22, 163, 74))
    );

    let ordered = style! { "Panel Column .active { background-color: #2563eb; }" };
    let wrong_order = ordered.resolve(&rgui_lang::StyleQuery {
        tag: rgui_lang::Tag::Button,
        id: None,
        classes: &["active"],
        ancestors: &[
            rgui_lang::AncestorQuery {
                tag: rgui_lang::Tag::Column,
                id: None,
                classes: &[],
            },
            rgui_lang::AncestorQuery {
                tag: rgui_lang::Tag::Panel,
                id: None,
                classes: &[],
            },
        ],
    });
    assert_eq!(wrong_order.background_color, None);

    let right_order = ordered.resolve(&rgui_lang::StyleQuery {
        tag: rgui_lang::Tag::Button,
        id: None,
        classes: &["active"],
        ancestors: &[
            rgui_lang::AncestorQuery {
                tag: rgui_lang::Tag::Panel,
                id: None,
                classes: &[],
            },
            rgui_lang::AncestorQuery {
                tag: rgui_lang::Tag::Column,
                id: None,
                classes: &[],
            },
        ],
    });
    assert_eq!(
        right_order.background_color,
        Some(rgui_graphics_core::Color::rgb(37, 99, 235))
    );
}

#[test]
fn style_defaults_keep_existing_compatibility() {
    let style = Style::default();
    assert_eq!(style.margin, None);
    assert_eq!(style.min_width, None);
    assert_eq!(style.max_width, None);
    assert_eq!(style.min_height, None);
    assert_eq!(style.max_height, None);
    assert_eq!(style.flex_grow, None);
    assert_eq!(style.flex_shrink, None);
    assert_eq!(style.flex_basis, None);
    assert_eq!(style.justify_content, None);
    assert_eq!(style.align_items, None);
    assert_eq!(JustifyContent::FlexStart, JustifyContent::FlexStart);
    assert_eq!(JustifyContent::FlexEnd, JustifyContent::FlexEnd);
    assert_eq!(JustifyContent::Center, JustifyContent::Center);
    assert_eq!(JustifyContent::SpaceBetween, JustifyContent::SpaceBetween);
    assert_eq!(JustifyContent::SpaceAround, JustifyContent::SpaceAround);
    assert_eq!(JustifyContent::SpaceEvenly, JustifyContent::SpaceEvenly);
    assert_eq!(AlignItems::Stretch, AlignItems::Stretch);
    assert_eq!(AlignItems::FlexStart, AlignItems::FlexStart);
    assert_eq!(AlignItems::FlexEnd, AlignItems::FlexEnd);
    assert_eq!(AlignItems::Center, AlignItems::Center);
    assert_eq!(FlexBasis::Auto, FlexBasis::Auto);
    assert_eq!(FlexBasis::Px(12.0), FlexBasis::Px(12.0));
}

#[test]
fn apply_over_cascades_new_fields_and_auto_overrides_px() {
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Class("base".to_owned())]],
            },
            style: Style {
                margin: Some(4.0),
                min_width: Some(10.0),
                max_width: Some(200.0),
                min_height: Some(20.0),
                max_height: Some(300.0),
                flex_grow: Some(1.0),
                flex_shrink: Some(2.0),
                flex_basis: Some(FlexBasis::Px(120.0)),
                justify_content: Some(JustifyContent::Center),
                align_items: Some(AlignItems::FlexEnd),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Class("override".to_owned())]],
            },
            style: Style {
                margin: Some(8.0),
                flex_basis: Some(FlexBasis::Auto),
                align_items: Some(AlignItems::Stretch),
                ..Style::default()
            },
        },
    ]);
    let resolved = sheet.resolve(&StyleQuery {
        tag: Tag::Button,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    });
    assert_eq!(resolved.margin, Some(8.0));
    assert_eq!(resolved.min_width, Some(10.0));
    assert_eq!(resolved.max_width, Some(200.0));
    assert_eq!(resolved.min_height, Some(20.0));
    assert_eq!(resolved.max_height, Some(300.0));
    assert_eq!(resolved.flex_grow, Some(1.0));
    assert_eq!(resolved.flex_shrink, Some(2.0));
    assert_eq!(resolved.flex_basis, Some(FlexBasis::Auto));
    assert_eq!(resolved.justify_content, Some(JustifyContent::Center));
    assert_eq!(resolved.align_items, Some(AlignItems::Stretch));
}

#[test]
fn style_macro_parses_layout_constraints_and_flex_declarations() {
    let sheet = style! { "
        .box {
            margin: 8px;
            min-width: 20px; max-width: 200px;
            min-height: 10; max-height: 100px;
            flex-grow: 1; flex-shrink: 0.5;
            flex-basis: 120px;
            justify-content: space-between;
            align-items: center;
        }
        .repeat { margin: 1px; margin: 9px; }
        .auto { flex-basis: auto; }
        .start { justify-content: flex-start; align-items: flex-start; }
        .end { justify-content: flex-end; align-items: flex-end; }
        .center { justify-content: center; align-items: center; }
        .around { justify-content: space-around; align-items: stretch; }
        .evenly { justify-content: space-evenly; }
    " };

    let base = &sheet.rules()[0].style;
    assert_eq!(base.margin, Some(8.0));
    assert_eq!(base.min_width, Some(20.0));
    assert_eq!(base.max_width, Some(200.0));
    assert_eq!(base.min_height, Some(10.0));
    assert_eq!(base.max_height, Some(100.0));
    assert_eq!(base.flex_grow, Some(1.0));
    assert_eq!(base.flex_shrink, Some(0.5));
    assert_eq!(base.flex_basis, Some(FlexBasis::Px(120.0)));
    assert_eq!(base.justify_content, Some(JustifyContent::SpaceBetween));
    assert_eq!(base.align_items, Some(AlignItems::Center));

    assert_eq!(sheet.rules()[1].style.margin, Some(9.0));
    assert_eq!(sheet.rules()[2].style.flex_basis, Some(FlexBasis::Auto));
    assert_eq!(
        sheet.rules()[3].style.justify_content,
        Some(JustifyContent::FlexStart)
    );
    assert_eq!(
        sheet.rules()[3].style.align_items,
        Some(AlignItems::FlexStart)
    );
    assert_eq!(
        sheet.rules()[4].style.justify_content,
        Some(JustifyContent::FlexEnd)
    );
    assert_eq!(
        sheet.rules()[4].style.align_items,
        Some(AlignItems::FlexEnd)
    );
    assert_eq!(
        sheet.rules()[5].style.justify_content,
        Some(JustifyContent::Center)
    );
    assert_eq!(sheet.rules()[5].style.align_items, Some(AlignItems::Center));
    assert_eq!(
        sheet.rules()[6].style.justify_content,
        Some(JustifyContent::SpaceAround)
    );
    assert_eq!(
        sheet.rules()[6].style.align_items,
        Some(AlignItems::Stretch)
    );
    assert_eq!(
        sheet.rules()[7].style.justify_content,
        Some(JustifyContent::SpaceEvenly)
    );
}
