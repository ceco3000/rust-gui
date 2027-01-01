use rgui_lang::{
    BoxSizing, Inset, Length, Overflow, Position, ScrollOffset, Selector, SelectorPart, Style,
    StyleQuery, StyleRule, StyleSheet, Tag, Transform, ZIndex,
};

fn class_selector(name: &str) -> Selector {
    Selector {
        segments: vec![vec![SelectorPart::Class(name.to_string())]],
    }
}

#[test]
fn public_length_and_box_sizing_types_are_reexported_and_default_to_none() {
    assert_eq!(Length::Px(12.5), Length::Px(12.5));
    assert_eq!(Length::Percent(50.0), Length::Percent(50.0));
    assert_eq!(BoxSizing::BorderBox, BoxSizing::BorderBox);
    assert_eq!(BoxSizing::ContentBox, BoxSizing::ContentBox);

    let style = Style::default();
    assert_eq!(style.gap, None);
    assert_eq!(style.row_gap, None);
    assert_eq!(style.column_gap, None);
    assert_eq!(style.box_sizing, None);
    assert_eq!(style.width, None);
    assert_eq!(style.height, None);
    assert_eq!(style.min_width, None);
    assert_eq!(style.max_width, None);
    assert_eq!(style.min_height, None);
    assert_eq!(style.max_height, None);
}

#[test]
fn apply_over_cascades_explicit_zero_and_content_box_without_clearing_specific_gaps() {
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                gap: Some(Length::Px(12.0)),
                row_gap: Some(Length::Px(20.0)),
                width: Some(Length::Px(100.0)),
                box_sizing: Some(BoxSizing::ContentBox),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                gap: Some(Length::Px(0.0)),
                width: Some(Length::Percent(0.0)),
                box_sizing: Some(BoxSizing::BorderBox),
                ..Style::default()
            },
        },
    ]);
    let resolved = sheet.resolve(&StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    });
    assert_eq!(resolved.gap, Some(Length::Px(0.0)));
    assert_eq!(resolved.row_gap, Some(Length::Px(20.0)));
    assert_eq!(resolved.column_gap, None);
    assert_eq!(resolved.width, Some(Length::Percent(0.0)));
    assert_eq!(resolved.box_sizing, Some(BoxSizing::BorderBox));
}

#[test]
fn gap_fields_cascade_independently() {
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                gap: Some(Length::Px(12.0)),
                row_gap: Some(Length::Percent(4.0)),
                column_gap: Some(Length::Px(8.0)),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                row_gap: Some(Length::Px(0.0)),
                ..Style::default()
            },
        },
    ]);
    let resolved = sheet.resolve(&StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    });
    assert_eq!(resolved.gap, Some(Length::Px(12.0)));
    assert_eq!(resolved.row_gap, Some(Length::Px(0.0)));
    assert_eq!(resolved.column_gap, Some(Length::Px(8.0)));
}

fn assert_overflow_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq>() {}
fn assert_scroll_offset_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Default>() {}

#[test]
fn overflow_is_public_reexported_and_defaults_to_none() {
    assert_overflow_traits::<Overflow>();
    assert_eq!(Overflow::Visible, Overflow::Visible);
    assert_eq!(Overflow::Clip, Overflow::Clip);
    assert_eq!(Overflow::Hidden, Overflow::Hidden);
    assert_eq!(Overflow::Scroll, Overflow::Scroll);
    assert_eq!(Overflow::Auto, Overflow::Auto);
    assert_ne!(Overflow::Visible, Overflow::Hidden);
    assert_ne!(Overflow::Clip, Overflow::Hidden);
    assert_ne!(Overflow::Scroll, Overflow::Auto);
    assert_eq!(Style::default().overflow, None);
    assert_eq!(Style::default().overflow_clip_margin, None);
}

#[test]
fn overflow_and_scroll_offset_are_public_typed_values() {
    assert_overflow_traits::<Overflow>();
    assert_scroll_offset_traits::<ScrollOffset>();
    assert_eq!(ScrollOffset::default(), ScrollOffset { x: 0.0, y: 0.0 });
    let offset = ScrollOffset { x: 12.5, y: 40.0 };
    assert_eq!(offset, ScrollOffset { x: 12.5, y: 40.0 });
    assert_eq!(Style::default().overflow, None);
    assert_eq!(Style::default().overflow_clip_margin, None);
    for variant in [
        Overflow::Visible,
        Overflow::Clip,
        Overflow::Hidden,
        Overflow::Scroll,
        Overflow::Auto,
    ] {
        let base = StyleSheet::new(vec![StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Class("base".into())]],
            },
            style: Style {
                overflow: Some(Overflow::Hidden),
                ..Style::default()
            },
        }]);
        let over = StyleSheet::new(vec![StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Class("base".into())]],
            },
            style: Style {
                overflow: Some(variant),
                ..Style::default()
            },
        }]);
        let merged = StyleSheet::merge([base, over]).resolve(&StyleQuery {
            tag: Tag::Panel,
            id: None,
            classes: &["base"],
            ancestors: &[],
        });
        assert_eq!(merged.overflow, Some(variant));
    }
}

#[test]
fn overflow_clip_margin_defaults_and_cascades_independently() {
    assert_overflow_traits::<Overflow>();
    assert_eq!(Style::default().overflow_clip_margin, None);

    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base"],
        ancestors: &[],
    };
    let base = StyleSheet::new(vec![StyleRule {
        selector: class_selector("base"),
        style: Style {
            overflow: Some(Overflow::Hidden),
            overflow_clip_margin: Some(12.0),
            ..Style::default()
        },
    }]);
    let overflow_override = StyleSheet::new(vec![StyleRule {
        selector: class_selector("base"),
        style: Style {
            overflow: Some(Overflow::Visible),
            overflow_x: Some(Overflow::Clip),
            ..Style::default()
        },
    }]);
    let merged_overflow = StyleSheet::merge([base.clone(), overflow_override]).resolve(&query);
    assert_eq!(merged_overflow.overflow, Some(Overflow::Visible));
    assert_eq!(merged_overflow.overflow_x, Some(Overflow::Clip));
    assert_eq!(merged_overflow.overflow_y, None);
    assert_eq!(merged_overflow.overflow_clip_margin, Some(12.0));

    let margin_override = StyleSheet::new(vec![StyleRule {
        selector: class_selector("base"),
        style: Style {
            overflow_clip_margin: Some(4.0),
            ..Style::default()
        },
    }]);
    let merged_margin = StyleSheet::merge([base, margin_override]).resolve(&query);
    assert_eq!(merged_margin.overflow, Some(Overflow::Hidden));
    assert_eq!(merged_margin.overflow_clip_margin, Some(4.0));
}

#[test]
fn apply_over_overwrites_overflow_when_present_and_preserves_it_when_none() {
    let hidden_base = StyleRule {
        selector: class_selector("base"),
        style: Style {
            overflow: Some(Overflow::Hidden),
            ..Style::default()
        },
    };
    let visible_override = StyleRule {
        selector: class_selector("override"),
        style: Style {
            overflow: Some(Overflow::Visible),
            ..Style::default()
        },
    };
    let none_override = StyleRule {
        selector: class_selector("override"),
        style: Style::default(),
    };
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    };

    let overwritten = StyleSheet::new(vec![hidden_base.clone(), visible_override]).resolve(&query);
    assert_eq!(overwritten.overflow, Some(Overflow::Visible));

    let preserved = StyleSheet::new(vec![hidden_base, none_override]).resolve(&query);
    assert_eq!(preserved.overflow, Some(Overflow::Hidden));
}

fn assert_z_index_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq>() {}

#[test]
fn z_index_is_public_reexported_and_defaults_to_none() {
    assert_z_index_traits::<ZIndex>();
    assert_eq!(ZIndex::Auto, ZIndex::Auto);
    assert_eq!(ZIndex::Integer(-1), ZIndex::Integer(-1));
    assert_eq!(ZIndex::Integer(0), ZIndex::Integer(0));
    assert_eq!(ZIndex::Integer(1), ZIndex::Integer(1));
    assert_eq!(ZIndex::Integer(i32::MIN), ZIndex::Integer(i32::MIN));
    assert_eq!(ZIndex::Integer(i32::MAX), ZIndex::Integer(i32::MAX));
    assert_ne!(ZIndex::Auto, ZIndex::Integer(0));
    assert_eq!(Style::default().z_index, None);
}

#[test]
fn apply_over_cascades_z_index_with_explicit_auto_and_none() {
    let integer_base = StyleRule {
        selector: class_selector("base"),
        style: Style {
            width: Some(Length::Px(40.0)),
            z_index: Some(ZIndex::Integer(3)),
            ..Style::default()
        },
    };
    let auto_override = StyleRule {
        selector: class_selector("override"),
        style: Style {
            z_index: Some(ZIndex::Auto),
            ..Style::default()
        },
    };
    let negative_override = StyleRule {
        selector: class_selector("override"),
        style: Style {
            z_index: Some(ZIndex::Integer(-2)),
            ..Style::default()
        },
    };
    let none_override = StyleRule {
        selector: class_selector("override"),
        style: Style::default(),
    };
    let integer_override = StyleRule {
        selector: class_selector("override"),
        style: Style {
            z_index: Some(ZIndex::Integer(5)),
            ..Style::default()
        },
    };
    let auto_base = StyleRule {
        selector: class_selector("base"),
        style: Style {
            width: Some(Length::Px(40.0)),
            z_index: Some(ZIndex::Auto),
            ..Style::default()
        },
    };
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    };

    let overwritten_by_auto =
        StyleSheet::new(vec![integer_base.clone(), auto_override]).resolve(&query);
    assert_eq!(overwritten_by_auto.z_index, Some(ZIndex::Auto));
    assert_eq!(overwritten_by_auto.width, Some(Length::Px(40.0)));

    let overwritten_by_integer =
        StyleSheet::new(vec![integer_base.clone(), negative_override]).resolve(&query);
    assert_eq!(overwritten_by_integer.z_index, Some(ZIndex::Integer(-2)));
    assert_eq!(overwritten_by_integer.width, Some(Length::Px(40.0)));

    let preserved = StyleSheet::new(vec![integer_base.clone(), none_override]).resolve(&query);
    assert_eq!(preserved.z_index, Some(ZIndex::Integer(3)));
    assert_eq!(preserved.width, Some(Length::Px(40.0)));

    let overwritten_auto =
        StyleSheet::new(vec![auto_base, integer_override.clone()]).resolve(&query);
    assert_eq!(overwritten_auto.z_index, Some(ZIndex::Integer(5)));
    assert_eq!(overwritten_auto.width, Some(Length::Px(40.0)));

    let explicit_zero = StyleSheet::new(vec![
        integer_base,
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                z_index: Some(ZIndex::Integer(0)),
                ..Style::default()
            },
        },
    ])
    .resolve(&query);
    assert_eq!(explicit_zero.z_index, Some(ZIndex::Integer(0)));
}

fn assert_position_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq>() {}
fn assert_inset_traits<T: std::fmt::Debug + Clone + Copy + PartialEq>() {}

#[test]
fn position_and_inset_are_public_reexported_and_default_to_none() {
    assert_position_traits::<Position>();
    assert_inset_traits::<Inset>();
    assert_eq!(Position::Static, Position::Static);
    assert_eq!(Position::Relative, Position::Relative);
    assert_ne!(Position::Static, Position::Relative);
    assert_eq!(Inset::Auto, Inset::Auto);
    assert_eq!(Inset::Px(-4.5), Inset::Px(-4.5));
    assert_eq!(Inset::Percent(25.0), Inset::Percent(25.0));
    assert_ne!(Inset::Px(0.0), Inset::Auto);
    assert_ne!(Inset::Px(25.0), Inset::Percent(25.0));
    let copied_position = Position::Relative;
    let copied_inset = Inset::Px(12.0);
    assert_eq!(copied_position, Position::Relative);
    assert_eq!(copied_inset, Inset::Px(12.0));
    assert_eq!(Length::Px(-1.0), Length::Px(-1.0));

    let style = Style::default();
    assert_eq!(style.position, None);
    assert_eq!(style.top, None);
    assert_eq!(style.right, None);
    assert_eq!(style.bottom, None);
    assert_eq!(style.left, None);
}

#[test]
fn apply_over_cascades_position_and_all_four_insets_independently() {
    let base = StyleRule {
        selector: class_selector("base"),
        style: Style {
            position: Some(Position::Relative),
            top: Some(Inset::Px(10.0)),
            right: Some(Inset::Percent(5.0)),
            bottom: Some(Inset::Px(-3.0)),
            left: Some(Inset::Px(7.0)),
            width: Some(Length::Px(40.0)),
            ..Style::default()
        },
    };
    let preserve = StyleRule {
        selector: class_selector("override"),
        style: Style::default(),
    };
    let replace = StyleRule {
        selector: class_selector("override"),
        style: Style {
            position: Some(Position::Static),
            top: Some(Inset::Auto),
            right: Some(Inset::Px(20.0)),
            bottom: None,
            left: Some(Inset::Percent(12.5)),
            ..Style::default()
        },
    };
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    };

    let preserved = StyleSheet::new(vec![base.clone(), preserve]).resolve(&query);
    assert_eq!(preserved.position, Some(Position::Relative));
    assert_eq!(preserved.top, Some(Inset::Px(10.0)));
    assert_eq!(preserved.right, Some(Inset::Percent(5.0)));
    assert_eq!(preserved.bottom, Some(Inset::Px(-3.0)));
    assert_eq!(preserved.left, Some(Inset::Px(7.0)));
    assert_eq!(preserved.width, Some(Length::Px(40.0)));

    let replaced = StyleSheet::new(vec![base, replace]).resolve(&query);
    assert_eq!(replaced.position, Some(Position::Static));
    assert_eq!(replaced.top, Some(Inset::Auto));
    assert_eq!(replaced.right, Some(Inset::Px(20.0)));
    assert_eq!(replaced.bottom, Some(Inset::Px(-3.0)));
    assert_eq!(replaced.left, Some(Inset::Percent(12.5)));
    assert_eq!(replaced.width, Some(Length::Px(40.0)));
}

#[test]
fn apply_over_explicit_auto_overrides_inset_while_none_keeps_each_edge() {
    let base = StyleRule {
        selector: class_selector("base"),
        style: Style {
            position: Some(Position::Relative),
            top: Some(Inset::Px(1.0)),
            right: Some(Inset::Px(2.0)),
            bottom: Some(Inset::Percent(3.0)),
            left: Some(Inset::Px(4.0)),
            ..Style::default()
        },
    };
    let auto_edges = StyleRule {
        selector: class_selector("override"),
        style: Style {
            top: Some(Inset::Auto),
            right: Some(Inset::Auto),
            bottom: Some(Inset::Auto),
            left: Some(Inset::Auto),
            ..Style::default()
        },
    };
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    };
    let resolved = StyleSheet::new(vec![base, auto_edges]).resolve(&query);
    assert_eq!(resolved.position, Some(Position::Relative));
    assert_eq!(resolved.top, Some(Inset::Auto));
    assert_eq!(resolved.right, Some(Inset::Auto));
    assert_eq!(resolved.bottom, Some(Inset::Auto));
    assert_eq!(resolved.left, Some(Inset::Auto));
}

#[test]
fn absolute_position_is_public_reexported_and_matches_all_variants() {
    assert_position_traits::<Position>();
    let value = Position::Absolute;
    let copied = value;
    assert_eq!(value, copied);
    assert_ne!(value, Position::Static);
    assert_ne!(value, Position::Relative);
    let label = match copied {
        Position::Static => "static",
        Position::Relative => "relative",
        Position::Absolute => "absolute",
        Position::Fixed => "fixed",
        Position::Sticky => "sticky",
    };
    assert_eq!(label, "absolute");
    assert_eq!(Style::default().position, None);
    assert_eq!(Style::default().top, None);
    assert_eq!(Style::default().right, None);
    assert_eq!(Style::default().bottom, None);
    assert_eq!(Style::default().left, None);
}

#[test]
fn apply_over_absolute_and_none_preserve_independent_inset_fields() {
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    };
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                position: Some(Position::Relative),
                top: Some(Inset::Px(1.0)),
                right: Some(Inset::Px(2.0)),
                bottom: Some(Inset::Px(3.0)),
                left: Some(Inset::Px(4.0)),
                width: Some(Length::Px(40.0)),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                position: Some(Position::Absolute),
                top: Some(Inset::Auto),
                bottom: Some(Inset::Percent(5.0)),
                ..Style::default()
            },
        },
    ]);
    let resolved = sheet.resolve(&query);
    assert_eq!(resolved.position, Some(Position::Absolute));
    assert_eq!(resolved.top, Some(Inset::Auto));
    assert_eq!(resolved.right, Some(Inset::Px(2.0)));
    assert_eq!(resolved.bottom, Some(Inset::Percent(5.0)));
    assert_eq!(resolved.left, Some(Inset::Px(4.0)));
    assert_eq!(resolved.width, Some(Length::Px(40.0)));
}

#[test]
fn fixed_position_is_public_reexported_and_cascades_independently() {
    assert_position_traits::<Position>();
    let fixed = Position::Fixed;
    let copied = fixed;
    assert_eq!(fixed, copied);
    assert_ne!(fixed, Position::Static);
    assert_ne!(fixed, Position::Relative);
    assert_ne!(fixed, Position::Absolute);
    let label = match copied {
        Position::Static => "static",
        Position::Relative => "relative",
        Position::Absolute => "absolute",
        Position::Fixed => "fixed",
        Position::Sticky => "sticky",
    };
    assert_eq!(label, "fixed");

    let defaults = Style::default();
    assert_eq!(defaults.position, None);
    assert_eq!(defaults.top, None);
    assert_eq!(defaults.right, None);
    assert_eq!(defaults.bottom, None);
    assert_eq!(defaults.left, None);

    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    };
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                position: Some(Position::Relative),
                top: Some(Inset::Px(1.0)),
                right: Some(Inset::Px(2.0)),
                bottom: Some(Inset::Auto),
                left: Some(Inset::Percent(25.0)),
                width: Some(Length::Px(40.0)),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                position: Some(Position::Fixed),
                top: Some(Inset::Auto),
                left: Some(Inset::Px(-3.0)),
                ..Style::default()
            },
        },
    ]);
    let resolved = sheet.resolve(&query);
    assert_eq!(resolved.position, Some(Position::Fixed));
    assert_eq!(resolved.top, Some(Inset::Auto));
    assert_eq!(resolved.right, Some(Inset::Px(2.0)));
    assert_eq!(resolved.bottom, Some(Inset::Auto));
    assert_eq!(resolved.left, Some(Inset::Px(-3.0)));
    assert_eq!(resolved.width, Some(Length::Px(40.0)));
}

#[test]
fn position_sticky_is_public_copyable_and_matchable() {
    let variants = [
        Position::Static,
        Position::Relative,
        Position::Absolute,
        Position::Fixed,
        Position::Sticky,
    ];
    for (index, value) in variants.iter().copied().enumerate() {
        let copied = value;
        assert_eq!(value, copied);
        assert_eq!(variants[index], value);
        let matched = match value {
            Position::Static => "static",
            Position::Relative => "relative",
            Position::Absolute => "absolute",
            Position::Fixed => "fixed",
            Position::Sticky => "sticky",
        };
        assert!(!matched.is_empty());
    }
    assert_eq!(Inset::Auto, Inset::Auto);
    assert_eq!(Inset::Px(-4.5), Inset::Px(-4.5));
    assert_eq!(Inset::Percent(25.0), Inset::Percent(25.0));
    assert_eq!(Style::default().position, None);
    assert_eq!(Style::default().top, None);
    assert_eq!(Style::default().right, None);
    assert_eq!(Style::default().bottom, None);
    assert_eq!(Style::default().left, None);
    assert_eq!(Length::Px(-1.0), Length::Px(-1.0));
}

#[test]
fn sticky_overrides_position_without_disturbing_other_insets() {
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    };
    let base = StyleRule {
        selector: class_selector("base"),
        style: Style {
            position: Some(Position::Relative),
            top: Some(Inset::Px(1.0)),
            right: Some(Inset::Percent(25.0)),
            bottom: Some(Inset::Px(3.0)),
            left: Some(Inset::Auto),
            ..Style::default()
        },
    };
    let over = StyleRule {
        selector: class_selector("override"),
        style: Style {
            position: Some(Position::Sticky),
            top: None,
            right: Some(Inset::Px(7.0)),
            bottom: None,
            left: Some(Inset::Px(9.0)),
            ..Style::default()
        },
    };
    let merged = StyleSheet::new(vec![base, over]).resolve(&query);
    assert_eq!(merged.position, Some(Position::Sticky));
    assert_eq!(merged.top, Some(Inset::Px(1.0)));
    assert_eq!(merged.right, Some(Inset::Px(7.0)));
    assert_eq!(merged.bottom, Some(Inset::Px(3.0)));
    assert_eq!(merged.left, Some(Inset::Px(9.0)));
}

#[test]
fn overflow_axis_fields_default_and_cascade_without_cross_axis_leakage() {
    let defaults = Style::default();
    assert_eq!(defaults.overflow, None);
    assert_eq!(defaults.overflow_x, None);
    assert_eq!(defaults.overflow_y, None);

    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    };
    let long_only = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                overflow_x: Some(Overflow::Scroll),
                overflow_y: Some(Overflow::Hidden),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                overflow_x: Some(Overflow::Auto),
                ..Style::default()
            },
        },
    ])
    .resolve(&query);
    assert_eq!(long_only.overflow_x, Some(Overflow::Auto));
    assert_eq!(long_only.overflow_y, Some(Overflow::Hidden));

    let shorthand_reset = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                overflow_x: Some(Overflow::Scroll),
                overflow_y: Some(Overflow::Hidden),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                overflow: Some(Overflow::Visible),
                ..Style::default()
            },
        },
    ])
    .resolve(&query);
    assert_eq!(shorthand_reset.overflow, Some(Overflow::Visible));
    assert_eq!(shorthand_reset.overflow_x, None);
    assert_eq!(shorthand_reset.overflow_y, None);

    let shorthand_with_axis = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                overflow_x: Some(Overflow::Scroll),
                overflow_y: Some(Overflow::Hidden),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                overflow: Some(Overflow::Visible),
                overflow_y: Some(Overflow::Hidden),
                ..Style::default()
            },
        },
    ])
    .resolve(&query);
    assert_eq!(shorthand_with_axis.overflow, Some(Overflow::Visible));
    assert_eq!(shorthand_with_axis.overflow_x, None);
    assert_eq!(shorthand_with_axis.overflow_y, Some(Overflow::Hidden));
}

#[test]
fn rotate_defaults_and_cascades_independently_from_transform_origin() {
    let defaults = Style::default();
    assert_eq!(defaults.transform, None);
    assert_eq!(defaults.transform_origin, None);

    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "rotate", "origin"],
        ancestors: &[],
    };
    let resolved = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                transform: Some(Transform::Translate {
                    x: Length::Px(4.0),
                    y: Length::Px(5.0),
                }),
                transform_origin: Some(rgui_lang::TransformOrigin {
                    x: rgui_lang::Length::Px(1.0),
                    y: rgui_lang::Length::Px(2.0),
                }),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("rotate"),
            style: Style {
                transform: Some(Transform::Rotate { degrees: -45.0 }),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("origin"),
            style: Style {
                transform_origin: Some(rgui_lang::TransformOrigin {
                    x: rgui_lang::Length::Px(8.0),
                    y: rgui_lang::Length::Px(9.0),
                }),
                ..Style::default()
            },
        },
    ])
    .resolve(&query);
    assert_eq!(
        resolved.transform,
        Some(Transform::Rotate { degrees: -45.0 })
    );
    assert_eq!(
        resolved.transform_origin,
        Some(rgui_lang::TransformOrigin {
            x: rgui_lang::Length::Px(8.0),
            y: rgui_lang::Length::Px(9.0),
        })
    );
}
