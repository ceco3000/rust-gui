use rgui_lang::{
    style, AlignContent, AlignItems, AlignSelf, BoxSizing, FlexBasis, FlexWrap, Inset,
    JustifyContent, Length, Overflow, Position, Selector, SelectorPart, Style, StyleQuery,
    StyleRule, StyleSheet, Tag, ZIndex,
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
    assert_eq!(rule.style.width, Some(Length::Px(180.0)));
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
    assert_eq!(resolved.width, Some(Length::Px(10.0)));
    assert_eq!(resolved.height, Some(Length::Px(20.0)));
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
                min_width: Some(Length::Px(10.0)),
                max_width: Some(Length::Px(200.0)),
                min_height: Some(Length::Px(20.0)),
                max_height: Some(Length::Px(300.0)),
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
    assert_eq!(resolved.min_width, Some(Length::Px(10.0)));
    assert_eq!(resolved.max_width, Some(Length::Px(200.0)));
    assert_eq!(resolved.min_height, Some(Length::Px(20.0)));
    assert_eq!(resolved.max_height, Some(Length::Px(300.0)));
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
    assert_eq!(base.min_width, Some(Length::Px(20.0)));
    assert_eq!(base.max_width, Some(Length::Px(200.0)));
    assert_eq!(base.min_height, Some(Length::Px(10.0)));
    assert_eq!(base.max_height, Some(Length::Px(100.0)));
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

#[test]
fn multi_line_style_defaults_and_enums_are_public() {
    let style = Style::default();
    assert_eq!(style.flex_wrap, None);
    assert_eq!(style.align_content, None);
    assert_eq!(style.align_self, None);
    assert_eq!(style.order, None);
    assert_eq!(FlexWrap::Nowrap, FlexWrap::Nowrap);
    assert_eq!(FlexWrap::Wrap, FlexWrap::Wrap);
    assert_eq!(FlexWrap::WrapReverse, FlexWrap::WrapReverse);
    assert_eq!(AlignContent::Stretch, AlignContent::Stretch);
    assert_eq!(AlignContent::FlexStart, AlignContent::FlexStart);
    assert_eq!(AlignContent::FlexEnd, AlignContent::FlexEnd);
    assert_eq!(AlignContent::Center, AlignContent::Center);
    assert_eq!(AlignContent::SpaceBetween, AlignContent::SpaceBetween);
    assert_eq!(AlignContent::SpaceAround, AlignContent::SpaceAround);
    assert_eq!(AlignContent::SpaceEvenly, AlignContent::SpaceEvenly);
    assert_eq!(AlignSelf::Auto, AlignSelf::Auto);
    assert_eq!(AlignSelf::Stretch, AlignSelf::Stretch);
    assert_eq!(AlignSelf::FlexStart, AlignSelf::FlexStart);
    assert_eq!(AlignSelf::FlexEnd, AlignSelf::FlexEnd);
    assert_eq!(AlignSelf::Center, AlignSelf::Center);
}

#[test]
fn apply_over_cascades_multi_line_fields_and_resets_are_explicit() {
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Class("base".into())]],
            },
            style: Style {
                flex_wrap: Some(FlexWrap::Wrap),
                align_content: Some(AlignContent::SpaceBetween),
                align_self: Some(AlignSelf::FlexEnd),
                order: Some(5),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Class("override".into())]],
            },
            style: Style {
                align_self: Some(AlignSelf::Auto),
                order: Some(0),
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
    assert_eq!(resolved.flex_wrap, Some(FlexWrap::Wrap));
    assert_eq!(resolved.align_content, Some(AlignContent::SpaceBetween));
    assert_eq!(resolved.align_self, Some(AlignSelf::Auto));
    assert_eq!(resolved.order, Some(0));
}

#[test]
fn style_macro_parses_multi_line_flex_declarations() {
    let sheet = style! { "
        .nowrap { flex-wrap: nowrap; align-content: stretch; align-self: auto; order: -2147483648; }
        .wrap { flex-wrap: wrap; align-content: space-between; align-self: stretch; order: +2147483647; }
        .reverse { flex-wrap: wrap-reverse; align-content: space-evenly; align-self: center; order: 0; }
        .override { flex-wrap: wrap; flex-wrap: nowrap; order: 3; order: -7; }
    " };
    let nowrap = &sheet.rules()[0].style;
    assert_eq!(nowrap.flex_wrap, Some(FlexWrap::Nowrap));
    assert_eq!(nowrap.align_content, Some(AlignContent::Stretch));
    assert_eq!(nowrap.align_self, Some(AlignSelf::Auto));
    assert_eq!(nowrap.order, Some(i32::MIN));
    let wrap = &sheet.rules()[1].style;
    assert_eq!(wrap.flex_wrap, Some(FlexWrap::Wrap));
    assert_eq!(wrap.align_content, Some(AlignContent::SpaceBetween));
    assert_eq!(wrap.align_self, Some(AlignSelf::Stretch));
    assert_eq!(wrap.order, Some(i32::MAX));
    let reverse = &sheet.rules()[2].style;
    assert_eq!(reverse.flex_wrap, Some(FlexWrap::WrapReverse));
    assert_eq!(reverse.align_content, Some(AlignContent::SpaceEvenly));
    assert_eq!(reverse.align_self, Some(AlignSelf::Center));
    assert_eq!(reverse.order, Some(0));
    assert_eq!(sheet.rules()[3].style.flex_wrap, Some(FlexWrap::Nowrap));
    assert_eq!(sheet.rules()[3].style.order, Some(-7));
}

#[test]
fn style_macro_remains_static_for_all_align_content_and_align_self_values() {
    let sheet = style! { "
        .a { align-content: flex-start; align-self: flex-start; }
        .b { align-content: flex-end; align-self: flex-end; }
        .c { align-content: center; align-self: auto; }
        .d { align-content: space-around; }
        .e { align-content: space-evenly; }
    " };
    assert_eq!(
        sheet.rules()[0].style.align_content,
        Some(AlignContent::FlexStart)
    );
    assert_eq!(
        sheet.rules()[0].style.align_self,
        Some(AlignSelf::FlexStart)
    );
    assert_eq!(
        sheet.rules()[1].style.align_content,
        Some(AlignContent::FlexEnd)
    );
    assert_eq!(sheet.rules()[1].style.align_self, Some(AlignSelf::FlexEnd));
    assert_eq!(
        sheet.rules()[2].style.align_content,
        Some(AlignContent::Center)
    );
    assert_eq!(sheet.rules()[2].style.align_self, Some(AlignSelf::Auto));
    assert_eq!(
        sheet.rules()[3].style.align_content,
        Some(AlignContent::SpaceAround)
    );
    assert_eq!(
        sheet.rules()[4].style.align_content,
        Some(AlignContent::SpaceEvenly)
    );
}

#[test]
fn style_macro_parses_percent_lengths_specific_gaps_and_box_sizing() {
    let sheet = style! { "
        .content {
            box-sizing: content-box;
            width: 50%;
            height: 120px;
            min-width: 40;
            max-width: 90%;
            min-height: 10%;
            max-height: 80px;
            gap: 10px;
            row-gap: 5%;
            column-gap: 2.5%;
        }
        .override {
            box-sizing: border-box;
            width: 10px;
            width: 20%;
            gap: 3px;
            gap: 0%;
            row-gap: 7px;
            row-gap: 5%;
            column-gap: 8px;
            column-gap: 6%;
        }
    " };
    let content = &sheet.rules()[0].style;
    assert_eq!(content.box_sizing, Some(BoxSizing::ContentBox));
    assert_eq!(content.width, Some(Length::Percent(50.0)));
    assert_eq!(content.height, Some(Length::Px(120.0)));
    assert_eq!(content.min_width, Some(Length::Px(40.0)));
    assert_eq!(content.max_width, Some(Length::Percent(90.0)));
    assert_eq!(content.min_height, Some(Length::Percent(10.0)));
    assert_eq!(content.max_height, Some(Length::Px(80.0)));
    assert_eq!(content.gap, Some(Length::Px(10.0)));
    assert_eq!(content.row_gap, Some(Length::Percent(5.0)));
    assert_eq!(content.column_gap, Some(Length::Percent(2.5)));

    let override_style = &sheet.rules()[1].style;
    assert_eq!(override_style.box_sizing, Some(BoxSizing::BorderBox));
    assert_eq!(override_style.width, Some(Length::Percent(20.0)));
    assert_eq!(override_style.gap, Some(Length::Percent(0.0)));
    assert_eq!(override_style.row_gap, Some(Length::Percent(5.0)));
    assert_eq!(override_style.column_gap, Some(Length::Percent(6.0)));
}

#[test]
fn style_macro_parses_overflow_keywords_and_last_declaration_wins() {
    let sheet = style! { "
        .visible { overflow: visible; }
        .hidden { overflow: hidden; }
        .override { overflow: visible; overflow: hidden; overflow: visible; }
    " };
    assert_eq!(sheet.rules()[0].style.overflow, Some(Overflow::Visible));
    assert_eq!(sheet.rules()[1].style.overflow, Some(Overflow::Hidden));
    assert_eq!(sheet.rules()[2].style.overflow, Some(Overflow::Visible));
}

#[test]
fn style_macro_expands_scroll_and_auto_overflows() {
    let sheet = style! { "
        .scroll { overflow: scroll; }
        .auto { overflow: auto; }
        .override { overflow: visible; overflow: hidden; overflow: scroll; overflow: auto; }
    " };
    assert_eq!(sheet.rules()[0].style.overflow, Some(Overflow::Scroll));
    assert_eq!(sheet.rules()[1].style.overflow, Some(Overflow::Auto));
    assert_eq!(sheet.rules()[2].style.overflow, Some(Overflow::Auto));
}

#[test]
fn style_macro_parses_z_index_keywords_and_integers() {
    let sheet = style! { "
        .auto { z-index: auto; }
        .negative { z-index: -1; }
        .zero { z-index: 0; }
        .plus { z-index: +10; }
        .plus-zero { z-index: +0; }
        .minus-zero { z-index: -0; }
        .leading { z-index: 007; }
        .min { z-index: -2147483648; }
        .max { z-index: 2147483647; }
        .override { width: 12px; background-color: #010203; z-index: 3; z-index: auto; }
    " };

    assert_eq!(sheet.rules()[0].style.z_index, Some(ZIndex::Auto));
    assert_eq!(sheet.rules()[1].style.z_index, Some(ZIndex::Integer(-1)));
    assert_eq!(sheet.rules()[2].style.z_index, Some(ZIndex::Integer(0)));
    assert_eq!(sheet.rules()[3].style.z_index, Some(ZIndex::Integer(10)));
    assert_eq!(sheet.rules()[4].style.z_index, Some(ZIndex::Integer(0)));
    assert_eq!(sheet.rules()[5].style.z_index, Some(ZIndex::Integer(0)));
    assert_eq!(sheet.rules()[6].style.z_index, Some(ZIndex::Integer(7)));
    assert_eq!(
        sheet.rules()[7].style.z_index,
        Some(ZIndex::Integer(i32::MIN))
    );
    assert_eq!(
        sheet.rules()[8].style.z_index,
        Some(ZIndex::Integer(i32::MAX))
    );
    let override_style = &sheet.rules()[9].style;
    assert_eq!(override_style.z_index, Some(ZIndex::Auto));
    assert_eq!(override_style.width, Some(Length::Px(12.0)));
    assert_eq!(
        override_style.background_color,
        Some(rgui_graphics_core::Color::rgb(1, 2, 3))
    );
}

#[test]
fn style_macro_parses_position_and_signed_insets_into_typed_literals() {
    let sheet = style! { "
        .static { position: static; }
        .relative { position: relative; }
        .edges {
            top: auto;
            right: +12px;
            bottom: -1.5;
            left: -25%;
        }
        .normalized {
            top: 007px;
            right: .5%;
            bottom: +0;
            left: -0.0%;
        }
        .override {
            position: relative;
            top: 10px;
            right: 20%;
            bottom: 30;
            left: auto;
            position: static;
            top: auto;
            right: -4px;
            bottom: +5.5%;
            left: 6;
        }
    " };

    assert_eq!(sheet.rules()[0].style.position, Some(Position::Static));
    assert_eq!(sheet.rules()[1].style.position, Some(Position::Relative));

    let edges = &sheet.rules()[2].style;
    assert_eq!(edges.top, Some(Inset::Auto));
    assert_eq!(edges.right, Some(Inset::Px(12.0)));
    assert_eq!(edges.bottom, Some(Inset::Px(-1.5)));
    assert_eq!(edges.left, Some(Inset::Percent(-25.0)));

    let normalized = &sheet.rules()[3].style;
    assert_eq!(normalized.top, Some(Inset::Px(7.0)));
    assert_eq!(normalized.right, Some(Inset::Percent(0.5)));
    assert_eq!(normalized.bottom, Some(Inset::Px(0.0)));
    assert_eq!(normalized.left, Some(Inset::Percent(-0.0)));
    let Inset::Px(bottom_zero) = normalized.bottom.unwrap() else {
        panic!("expected normalized pixel zero");
    };
    assert!(bottom_zero.is_sign_positive());
    let Inset::Percent(left_zero) = normalized.left.unwrap() else {
        panic!("expected normalized percent zero");
    };
    assert!(left_zero.is_sign_positive());

    let overridden = &sheet.rules()[4].style;
    assert_eq!(overridden.position, Some(Position::Static));
    assert_eq!(overridden.top, Some(Inset::Auto));
    assert_eq!(overridden.right, Some(Inset::Px(-4.0)));
    assert_eq!(overridden.bottom, Some(Inset::Percent(5.5)));
    assert_eq!(overridden.left, Some(Inset::Px(6.0)));
}

#[test]
fn style_macro_expands_absolute_and_last_position_wins() {
    let sheet = style! { "
        .item {
            position: relative;
            top: -1.5;
            right: +12px;
            bottom: auto;
            left: -25%;
            position: absolute;
        }
    " };
    let style = &sheet.rules()[0].style;
    assert_eq!(style.position, Some(Position::Absolute));
    assert_eq!(style.top, Some(Inset::Px(-1.5)));
    assert_eq!(style.right, Some(Inset::Px(12.0)));
    assert_eq!(style.bottom, Some(Inset::Auto));
    assert_eq!(style.left, Some(Inset::Percent(-25.0)));
}

#[test]
fn style_macro_expands_fixed_and_last_position_wins() {
    let sheet = style! { "
        .item {
            position: relative;
            top: -1.5;
            right: +12px;
            bottom: auto;
            left: -25%;
            position: absolute;
            position: fixed;
        }
    " };
    let style = &sheet.rules()[0].style;
    assert_eq!(style.position, Some(Position::Fixed));
    assert_eq!(style.top, Some(Inset::Px(-1.5)));
    assert_eq!(style.right, Some(Inset::Px(12.0)));
    assert_eq!(style.bottom, Some(Inset::Auto));
    assert_eq!(style.left, Some(Inset::Percent(-25.0)));
}

#[test]
fn style_macro_expands_sticky_and_last_position_wins() {
    let sheet = style! { "
        .sticky {
            position: relative;
            top: +8px;
            right: auto;
            bottom: -25%;
            left: 10px;
            position: sticky;
        }
        .final_fixed {
            position: relative;
            position: sticky;
            position: fixed;
        }
    " };
    let sticky = &sheet.rules()[0].style;
    assert_eq!(sticky.position, Some(Position::Sticky));
    assert_eq!(sticky.top, Some(Inset::Px(8.0)));
    assert_eq!(sticky.right, Some(Inset::Auto));
    assert_eq!(sticky.bottom, Some(Inset::Percent(-25.0)));
    assert_eq!(sticky.left, Some(Inset::Px(10.0)));
    assert_eq!(sheet.rules()[1].style.position, Some(Position::Fixed));
}

#[test]
fn style_macro_folds_per_axis_overflow_in_source_order() {
    let sheet = style! { "
        .shorthand_then_axis { overflow: hidden; overflow-x: visible; }
        .axis_then_shorthand { overflow-x: visible; overflow: hidden; }
        .independent_axes { overflow-x: scroll; overflow-y: auto; }
        .repeated_longhands { overflow-x: auto; overflow-y: hidden; overflow-x: scroll; }
    " };

    let shorthand_then_axis = &sheet.rules()[0].style;
    assert_eq!(shorthand_then_axis.overflow, Some(Overflow::Hidden));
    assert_eq!(shorthand_then_axis.overflow_x, Some(Overflow::Visible));
    assert_eq!(shorthand_then_axis.overflow_y, Some(Overflow::Hidden));

    let axis_then_shorthand = &sheet.rules()[1].style;
    assert_eq!(axis_then_shorthand.overflow, Some(Overflow::Hidden));
    assert_eq!(axis_then_shorthand.overflow_x, Some(Overflow::Hidden));
    assert_eq!(axis_then_shorthand.overflow_y, Some(Overflow::Hidden));

    let independent_axes = &sheet.rules()[2].style;
    assert_eq!(independent_axes.overflow, None);
    assert_eq!(independent_axes.overflow_x, Some(Overflow::Scroll));
    assert_eq!(independent_axes.overflow_y, Some(Overflow::Auto));

    let repeated_longhands = &sheet.rules()[3].style;
    assert_eq!(repeated_longhands.overflow_x, Some(Overflow::Scroll));
    assert_eq!(repeated_longhands.overflow_y, Some(Overflow::Hidden));
}

#[test]
fn style_macro_expands_clip_and_clip_margin_in_source_order() {
    let sheet = style! { "
        .shorthand { overflow: clip; overflow-clip-margin: 12.5px; }
        .axes { overflow-x: clip; overflow-y: clip; overflow-clip-margin: 4; }
        .zero { overflow-clip-margin: 0; }
        .fold { overflow: auto; overflow-y: clip; overflow: visible; overflow-x: clip; }
        .repeated { overflow-clip-margin: 3; overflow-clip-margin: 7.5px; }
    " };

    assert_eq!(sheet.rules()[0].style.overflow, Some(Overflow::Clip));
    assert_eq!(sheet.rules()[0].style.overflow_clip_margin, Some(12.5));
    assert_eq!(sheet.rules()[1].style.overflow_x, Some(Overflow::Clip));
    assert_eq!(sheet.rules()[1].style.overflow_y, Some(Overflow::Clip));
    assert_eq!(sheet.rules()[1].style.overflow_clip_margin, Some(4.0));
    assert_eq!(sheet.rules()[2].style.overflow_clip_margin, Some(0.0));
    assert_eq!(sheet.rules()[3].style.overflow, Some(Overflow::Visible));
    assert_eq!(sheet.rules()[3].style.overflow_x, Some(Overflow::Clip));
    assert_eq!(sheet.rules()[3].style.overflow_y, Some(Overflow::Visible));
    assert_eq!(sheet.rules()[4].style.overflow_clip_margin, Some(7.5));
}
