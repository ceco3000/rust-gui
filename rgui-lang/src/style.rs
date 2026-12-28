use rgui_graphics_core::Color;

use crate::{FlexDirection, StyleQuery, Tag};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectorPart {
    Tag(Tag),
    Id(String),
    Class(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    pub segments: Vec<Vec<SelectorPart>>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Style {
    pub display_flex: Option<bool>,
    pub flex_direction: Option<FlexDirection>,
    pub gap: Option<f32>,
    pub padding: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub background_color: Option<Color>,
    pub border_color: Option<Color>,
    pub border_width: Option<f32>,
    pub border_radius: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StyleRule {
    pub selector: Selector,
    pub style: Style,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StyleSheet {
    rules: Vec<StyleRule>,
}

impl StyleSheet {
    #[must_use]
    pub fn new(rules: Vec<StyleRule>) -> Self {
        Self { rules }
    }

    #[must_use]
    pub fn rules(&self) -> &[StyleRule] {
        &self.rules
    }

    #[must_use]
    pub fn merge<I: IntoIterator<Item = Self>>(sheets: I) -> Self {
        Self {
            rules: sheets.into_iter().flat_map(|sheet| sheet.rules).collect(),
        }
    }

    #[must_use]
    pub fn resolve(&self, query: &StyleQuery<'_>) -> Style {
        let mut resolved = Style::default();
        for rule in &self.rules {
            if rule.selector.matches(query) {
                resolved.apply_over(&rule.style);
            }
        }
        resolved
    }
}

impl Style {
    fn apply_over(&mut self, other: &Self) {
        self.display_flex = other.display_flex.or(self.display_flex);
        self.flex_direction = other.flex_direction.or(self.flex_direction);
        self.gap = other.gap.or(self.gap);
        self.padding = other.padding.or(self.padding);
        self.width = other.width.or(self.width);
        self.height = other.height.or(self.height);
        self.background_color = other.background_color.or(self.background_color);
        self.border_color = other.border_color.or(self.border_color);
        self.border_width = other.border_width.or(self.border_width);
        self.border_radius = other.border_radius.or(self.border_radius);
    }
}

impl Selector {
    fn matches(&self, query: &StyleQuery<'_>) -> bool {
        let Some((current, ancestor_segments)) = self.segments.split_last() else {
            return false;
        };
        if !selector_segment_matches(current, query.tag, query.id, query.classes) {
            return false;
        }
        let mut nearest_to_farthest = query.ancestors.iter().rev();
        ancestor_segments.iter().rev().all(|segment| {
            nearest_to_farthest.by_ref().any(|ancestor| {
                selector_segment_matches(segment, ancestor.tag, ancestor.id, ancestor.classes)
            })
        })
    }
}

fn selector_segment_matches(
    parts: &[SelectorPart],
    tag: Tag,
    id: Option<&str>,
    classes: &[&str],
) -> bool {
    !parts.is_empty()
        && parts.iter().all(|part| match part {
            SelectorPart::Tag(expected) => *expected == tag,
            SelectorPart::Id(expected) => id == Some(expected.as_str()),
            SelectorPart::Class(expected) => classes.contains(&expected.as_str()),
        })
}
