use rgui_graphics_core::Color;

use crate::{FlexDirection, StyleQuery, Tag};

pub const MAX_TRANSFORM_FUNCTIONS: usize = 8;

const MAX_TRANSFORM_TRANSLATE_COMPONENT: f32 = f32::MAX / 4.0;
const MAX_TRANSFORM_SCALE_COMPONENT: f32 = 1_000_000.0;

pub(crate) fn normalize_transform_translate_component(value: f32) -> f32 {
    if value.is_finite() {
        let clamped = value.clamp(
            -MAX_TRANSFORM_TRANSLATE_COMPONENT,
            MAX_TRANSFORM_TRANSLATE_COMPONENT,
        );
        if clamped == 0.0 {
            0.0
        } else {
            clamped
        }
    } else {
        0.0
    }
}

pub(crate) fn normalize_signed_length(value: Length) -> Length {
    match value {
        Length::Px(value) => Length::Px(normalize_transform_translate_component(value)),
        Length::Percent(value) => Length::Percent(normalize_transform_translate_component(value)),
    }
}

pub(crate) fn normalize_transform_matrix_component(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        let clamped = value.clamp(
            -MAX_TRANSFORM_TRANSLATE_COMPONENT,
            MAX_TRANSFORM_TRANSLATE_COMPONENT,
        );
        if clamped == 0.0 {
            0.0
        } else {
            clamped
        }
    } else {
        fallback
    }
}

pub(crate) fn normalize_transform_scale_component(value: f32) -> f32 {
    if value.is_finite() {
        let clamped = value.clamp(
            -MAX_TRANSFORM_SCALE_COMPONENT,
            MAX_TRANSFORM_SCALE_COMPONENT,
        );
        if clamped == 0.0 {
            0.0
        } else {
            clamped
        }
    } else {
        1.0
    }
}

pub(crate) fn normalize_transform_rotation_degrees(degrees: f32) -> f32 {
    if !degrees.is_finite() {
        return 0.0;
    }
    let remaining = f64::from(degrees).rem_euclid(360.0);
    let normalized = if remaining > 180.0 {
        remaining - 360.0
    } else {
        remaining
    };
    let value = normalized as f32;
    if value == 0.0 {
        0.0
    } else {
        value
    }
}

pub(crate) fn normalize_transform_skew_degrees(degrees: f32) -> f32 {
    normalize_transform_translate_component(degrees)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectorPart {
    Tag(Tag),
    Id(String),
    Class(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JustifyContent {
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignItems {
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexWrap {
    Nowrap,
    Wrap,
    WrapReverse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignContent {
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignSelf {
    Auto,
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FlexBasis {
    Auto,
    Px(f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Length {
    Px(f32),
    Percent(f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformOrigin {
    pub x: Length,
    pub y: Length,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxSizing {
    BorderBox,
    ContentBox,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    Clip,
    Hidden,
    Scroll,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScrollOffset {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZIndex {
    Auto,
    Integer(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Inset {
    Auto,
    Px(f32),
    Percent(f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum Transform {
    Translate {
        x: Length,
        y: Length,
    },
    Scale {
        x: f32,
        y: f32,
    },
    Rotate {
        degrees: f32,
    },
    Skew {
        x_degrees: f32,
        y_degrees: f32,
    },
    Matrix {
        a: f32,
        b: f32,
        c: f32,
        d: f32,
        tx: f32,
        ty: f32,
    },
    List(TransformList),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransformFunction {
    Translate {
        x: Length,
        y: Length,
    },
    Scale {
        x: f32,
        y: f32,
    },
    Rotate {
        degrees: f32,
    },
    Skew {
        x_degrees: f32,
        y_degrees: f32,
    },
    Matrix {
        a: f32,
        b: f32,
        c: f32,
        d: f32,
        tx: f32,
        ty: f32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformList {
    functions: [TransformFunction; MAX_TRANSFORM_FUNCTIONS],
    len: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformListError {
    Empty,
    TooMany,
}

const EMPTY_TRANSFORM_FUNCTION: TransformFunction = TransformFunction::Translate {
    x: Length::Px(0.0),
    y: Length::Px(0.0),
};

fn normalize_transform_translate_length(value: Length) -> Length {
    match value {
        Length::Px(value) => Length::Px(normalize_transform_translate_component(value)),
        Length::Percent(value) => Length::Percent(normalize_transform_translate_component(value)),
    }
}

fn normalize_transform_function(function: TransformFunction) -> TransformFunction {
    match function {
        TransformFunction::Translate { x, y } => TransformFunction::Translate {
            x: normalize_transform_translate_length(x),
            y: normalize_transform_translate_length(y),
        },
        TransformFunction::Scale { x, y } => TransformFunction::Scale {
            x: normalize_transform_scale_component(x),
            y: normalize_transform_scale_component(y),
        },
        TransformFunction::Rotate { degrees } => TransformFunction::Rotate {
            degrees: normalize_transform_rotation_degrees(degrees),
        },
        TransformFunction::Skew {
            x_degrees,
            y_degrees,
        } => TransformFunction::Skew {
            x_degrees: normalize_transform_skew_degrees(x_degrees),
            y_degrees: normalize_transform_skew_degrees(y_degrees),
        },
        TransformFunction::Matrix { a, b, c, d, tx, ty } => TransformFunction::Matrix {
            a: normalize_transform_matrix_component(a, 1.0),
            b: normalize_transform_matrix_component(b, 0.0),
            c: normalize_transform_matrix_component(c, 0.0),
            d: normalize_transform_matrix_component(d, 1.0),
            tx: normalize_transform_matrix_component(tx, 0.0),
            ty: normalize_transform_matrix_component(ty, 0.0),
        },
    }
}

impl TransformList {
    pub fn new(functions: &[TransformFunction]) -> Result<Self, TransformListError> {
        if functions.is_empty() {
            return Err(TransformListError::Empty);
        }
        if functions.len() > MAX_TRANSFORM_FUNCTIONS {
            return Err(TransformListError::TooMany);
        }
        let normalized = std::array::from_fn(|index| {
            functions
                .get(index)
                .copied()
                .map(normalize_transform_function)
                .unwrap_or(EMPTY_TRANSFORM_FUNCTION)
        });
        Ok(Self {
            functions: normalized,
            len: functions.len(),
        })
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[must_use]
    pub fn as_slice(&self) -> &[TransformFunction] {
        &self.functions[..self.len]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    pub segments: Vec<Vec<SelectorPart>>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Style {
    pub display_flex: Option<bool>,
    pub flex_direction: Option<FlexDirection>,
    pub gap: Option<Length>,
    pub row_gap: Option<Length>,
    pub column_gap: Option<Length>,
    pub padding: Option<f32>,
    pub width: Option<Length>,
    pub height: Option<Length>,
    pub margin: Option<f32>,
    pub min_width: Option<Length>,
    pub max_width: Option<Length>,
    pub min_height: Option<Length>,
    pub max_height: Option<Length>,
    pub box_sizing: Option<BoxSizing>,
    pub overflow: Option<Overflow>,
    pub overflow_x: Option<Overflow>,
    pub overflow_y: Option<Overflow>,
    pub overflow_clip_margin: Option<f32>,
    pub flex_grow: Option<f32>,
    pub flex_shrink: Option<f32>,
    pub flex_basis: Option<FlexBasis>,
    pub justify_content: Option<JustifyContent>,
    pub align_items: Option<AlignItems>,
    pub flex_wrap: Option<FlexWrap>,
    pub align_content: Option<AlignContent>,
    pub align_self: Option<AlignSelf>,
    pub order: Option<i32>,
    pub z_index: Option<ZIndex>,
    pub position: Option<Position>,
    pub top: Option<Inset>,
    pub right: Option<Inset>,
    pub bottom: Option<Inset>,
    pub left: Option<Inset>,
    pub transform: Option<Transform>,
    pub transform_origin: Option<TransformOrigin>,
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
        self.row_gap = other.row_gap.or(self.row_gap);
        self.column_gap = other.column_gap.or(self.column_gap);
        self.padding = other.padding.or(self.padding);
        self.width = other.width.or(self.width);
        self.height = other.height.or(self.height);
        self.margin = other.margin.or(self.margin);
        self.min_width = other.min_width.or(self.min_width);
        self.max_width = other.max_width.or(self.max_width);
        self.min_height = other.min_height.or(self.min_height);
        self.max_height = other.max_height.or(self.max_height);
        self.box_sizing = other.box_sizing.or(self.box_sizing);
        if let Some(shorthand) = other.overflow {
            self.overflow = Some(shorthand);
            self.overflow_x = other.overflow_x;
            self.overflow_y = other.overflow_y;
        } else {
            self.overflow_x = other.overflow_x.or(self.overflow_x);
            self.overflow_y = other.overflow_y.or(self.overflow_y);
        }
        self.overflow_clip_margin = other.overflow_clip_margin.or(self.overflow_clip_margin);
        self.flex_grow = other.flex_grow.or(self.flex_grow);
        self.flex_shrink = other.flex_shrink.or(self.flex_shrink);
        self.flex_basis = other.flex_basis.or(self.flex_basis);
        self.justify_content = other.justify_content.or(self.justify_content);
        self.align_items = other.align_items.or(self.align_items);
        self.flex_wrap = other.flex_wrap.or(self.flex_wrap);
        self.align_content = other.align_content.or(self.align_content);
        self.align_self = other.align_self.or(self.align_self);
        self.order = other.order.or(self.order);
        self.z_index = other.z_index.or(self.z_index);
        self.position = other.position.or(self.position);
        self.top = other.top.or(self.top);
        self.right = other.right.or(self.right);
        self.bottom = other.bottom.or(self.bottom);
        self.left = other.left.or(self.left);
        self.transform = other.transform.or(self.transform);
        self.transform_origin = other.transform_origin.or(self.transform_origin);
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
