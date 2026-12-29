use rgui_lang::{
    BoxSizing, Length, Overflow, Selector, SelectorPart, Style, StyleQuery, StyleRule, StyleSheet,
    Tag,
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

#[test]
fn overflow_is_public_reexported_and_defaults_to_none() {
    assert_overflow_traits::<Overflow>();
    assert_eq!(Overflow::Visible, Overflow::Visible);
    assert_eq!(Overflow::Hidden, Overflow::Hidden);
    assert_ne!(Overflow::Visible, Overflow::Hidden);
    assert_eq!(Style::default().overflow, None);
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
