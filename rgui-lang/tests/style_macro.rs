use rgui_lang::{style, StyleSheet};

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
