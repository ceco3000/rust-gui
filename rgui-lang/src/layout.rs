use std::collections::BTreeMap;

use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, Point, Rect, RenderTarget,
};

use crate::style::normalize_signed_length;
use crate::{
    AlignContent, AlignItems, AlignSelf, AncestorQuery, BoxSizing, FlexBasis, FlexDirection,
    FlexWrap, Inset, JustifyContent, Length, Overflow, Position, ScrollOffset, Style, StyleQuery,
    StyleSheet, Tag, Transform, TransformFunction, TransformList, TransformOrigin, ViewNode,
    ZIndex,
};

const MAX_LAYOUT_EXTENT: f32 = f32::MAX / 4.0;

fn normalize_length(value: f32) -> f32 {
    if value.is_finite() && value >= 0.0 {
        let clamped = value.min(MAX_LAYOUT_EXTENT);
        if clamped == 0.0 {
            0.0
        } else {
            clamped
        }
    } else {
        0.0
    }
}

fn normalized_length(value: Option<f32>) -> f32 {
    value.map_or(0.0, normalize_length)
}

fn normalize_optional_length(value: Option<Length>) -> Option<Length> {
    value.map(|length| match length {
        Length::Px(value) => Length::Px(normalize_length(value)),
        Length::Percent(value) => Length::Percent(normalize_length(value)),
    })
}

fn normalize_signed(value: f32) -> f32 {
    if value.is_finite() {
        let clamped = value.clamp(-MAX_LAYOUT_EXTENT, MAX_LAYOUT_EXTENT);
        if clamped == 0.0 {
            0.0
        } else {
            clamped
        }
    } else {
        0.0
    }
}

fn normalized_transform_list(value: Option<Transform>) -> Option<TransformList> {
    match value {
        None => None,
        Some(Transform::List(list)) => Some(list),
        Some(Transform::Translate { x, y }) => {
            TransformList::new(&[TransformFunction::Translate { x, y }]).ok()
        }
        Some(Transform::Scale { x, y }) => {
            TransformList::new(&[TransformFunction::Scale { x, y }]).ok()
        }
        Some(Transform::Rotate { degrees }) => {
            TransformList::new(&[TransformFunction::Rotate { degrees }]).ok()
        }
        Some(Transform::Skew {
            x_degrees,
            y_degrees,
        }) => TransformList::new(&[TransformFunction::Skew {
            x_degrees,
            y_degrees,
        }])
        .ok(),
        Some(Transform::Matrix { a, b, c, d, tx, ty }) => {
            TransformList::new(&[TransformFunction::Matrix { a, b, c, d, tx, ty }]).ok()
        }
    }
}

fn single_transform_function(transform: Option<Transform>) -> Option<TransformFunction> {
    match transform? {
        Transform::List(_) | Transform::Matrix { .. } => None,
        single => normalized_transform_list(Some(single))
            .and_then(|list| list.as_slice().first().copied()),
    }
}

fn resolve_translate_component(value: Length, base: f32) -> f32 {
    match value {
        Length::Px(value) => normalize_signed(value),
        Length::Percent(percent) => {
            let resolved = f64::from(normalize_length(base)) * f64::from(percent) / 100.0;
            if !resolved.is_finite() {
                0.0
            } else {
                let clamped = resolved
                    .clamp(-f64::from(MAX_LAYOUT_EXTENT), f64::from(MAX_LAYOUT_EXTENT))
                    as f32;
                if clamped == 0.0 {
                    0.0
                } else {
                    clamped
                }
            }
        }
    }
}

fn legacy_transform_fields(
    transform: Option<Transform>,
    width: f32,
    height: f32,
) -> (Point, Point, f32, f32, f32) {
    let defaults = (Point::new(0.0, 0.0), Point::new(1.0, 1.0), 0.0, 0.0, 0.0);
    let Some(function) = single_transform_function(transform) else {
        return defaults;
    };
    match function {
        TransformFunction::Translate { x, y } => (
            Point::new(
                resolve_translate_component(x, width),
                resolve_translate_component(y, height),
            ),
            Point::new(1.0, 1.0),
            0.0,
            0.0,
            0.0,
        ),
        TransformFunction::Scale { x, y } => {
            (Point::new(0.0, 0.0), Point::new(x, y), 0.0, 0.0, 0.0)
        }
        TransformFunction::Rotate { degrees } => (
            Point::new(0.0, 0.0),
            Point::new(1.0, 1.0),
            degrees,
            0.0,
            0.0,
        ),
        TransformFunction::Skew {
            x_degrees,
            y_degrees,
        } => (
            Point::new(0.0, 0.0),
            Point::new(1.0, 1.0),
            0.0,
            x_degrees,
            y_degrees,
        ),
        TransformFunction::Matrix { .. } => defaults,
    }
}

fn transform_function_affine(function: TransformFunction, width: f32, height: f32) -> Affine2D {
    match function {
        TransformFunction::Translate { x, y } => Affine2D::translation(
            resolve_translate_component(x, width),
            resolve_translate_component(y, height),
        ),
        TransformFunction::Scale { x, y } => Affine2D::scaling(x, y),
        TransformFunction::Rotate { degrees } => Affine2D::rotation_degrees(degrees),
        TransformFunction::Skew {
            x_degrees,
            y_degrees,
        } => Affine2D::skew_degrees(x_degrees, y_degrees),
        TransformFunction::Matrix { a, b, c, d, tx, ty } => Affine2D { a, b, c, d, tx, ty },
    }
}

fn transform_list_affine(list: TransformList, width: f32, height: f32) -> Affine2D {
    list.as_slice()
        .iter()
        .copied()
        .fold(Affine2D::IDENTITY, |acc, function| {
            acc.after(transform_function_affine(function, width, height))
        })
}

fn resolve_origin_axis(value: Length, base: f32) -> f32 {
    match value {
        Length::Px(value) => normalize_signed(value),
        Length::Percent(percent) => {
            let resolved =
                f64::from(normalize_length(base)) * f64::from(normalize_signed(percent)) / 100.0;
            if !resolved.is_finite() {
                0.0
            } else {
                let clamped = resolved
                    .clamp(-f64::from(MAX_LAYOUT_EXTENT), f64::from(MAX_LAYOUT_EXTENT))
                    as f32;
                if clamped == 0.0 {
                    0.0
                } else {
                    clamped
                }
            }
        }
    }
}

fn resolve_transform_origin(value: Option<TransformOrigin>, width: f32, height: f32) -> Point {
    match value {
        Some(origin) => Point::new(
            resolve_origin_axis(origin.x, width),
            resolve_origin_axis(origin.y, height),
        ),
        None => Point::new(
            normalize_length(width) / 2.0,
            normalize_length(height) / 2.0,
        ),
    }
}

fn own_visual_affine(
    transform: Option<Transform>,
    origin: Point,
    width: f32,
    height: f32,
) -> Affine2D {
    match transform {
        None => Affine2D::IDENTITY,
        Some(Transform::Translate { .. }) => single_transform_function(transform)
            .map_or(Affine2D::IDENTITY, |function| {
                transform_function_affine(function, width, height)
            }),
        Some(transform) => {
            normalized_transform_list(Some(transform)).map_or(Affine2D::IDENTITY, |list| {
                Affine2D::translation(origin.x, origin.y)
                    .after(transform_list_affine(list, width, height))
                    .after(Affine2D::translation(-origin.x, -origin.y))
            })
        }
    }
}

fn normalize_inset(value: Option<Inset>) -> Option<Inset> {
    value.map(|inset| match inset {
        Inset::Auto => Inset::Auto,
        Inset::Px(value) => Inset::Px(normalize_signed(value)),
        Inset::Percent(value) => Inset::Percent(normalize_signed(value)),
    })
}

fn inset_is_specified(inset: Option<Inset>) -> bool {
    matches!(inset, Some(Inset::Px(_) | Inset::Percent(_)))
}

fn resolve_inset_distance(inset: Option<Inset>, containing_extent: f32) -> Option<f64> {
    match inset? {
        Inset::Auto => None,
        Inset::Px(value) => Some(f64::from(value)),
        Inset::Percent(value) => {
            let base = f64::from(normalize_length(containing_extent));
            Some(base * f64::from(value) / 100.0)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum ResolvedLength {
    Specified(f32),
    UnresolvedPercent,
}

fn resolve_length(length: Length, containing_size: Option<f32>) -> ResolvedLength {
    match length {
        Length::Px(value) => ResolvedLength::Specified(normalize_length(value)),
        Length::Percent(percent) => {
            let Some(containing_size) = containing_size else {
                return ResolvedLength::UnresolvedPercent;
            };
            let base = f64::from(normalize_length(containing_size));
            let percent = f64::from(normalize_length(percent));
            ResolvedLength::Specified(clamped_extent(base * percent / 100.0))
        }
    }
}

fn resolve_effective_gap(
    specific: Option<Length>,
    fallback: Option<Length>,
    containing_size: Option<f32>,
) -> f32 {
    match specific.or(fallback) {
        None => 0.0,
        Some(length) => match resolve_length(length, containing_size) {
            ResolvedLength::Specified(value) => value,
            ResolvedLength::UnresolvedPercent => 0.0,
        },
    }
}

fn apply_border_constraints(candidate: f32, min: Option<f32>, max: Option<f32>) -> f32 {
    let candidate = normalize_length(candidate);
    let min = min.map_or(0.0, normalize_length);
    let mut max = max.map_or(MAX_LAYOUT_EXTENT, normalize_length);
    if max < min {
        max = min;
    }
    candidate.max(min).min(max).min(MAX_LAYOUT_EXTENT)
}

fn resolve_min_length(length: Option<Length>, containing_size: Option<f32>) -> Option<f32> {
    length.map(|length| match resolve_length(length, containing_size) {
        ResolvedLength::Specified(value) => value,
        ResolvedLength::UnresolvedPercent => 0.0,
    })
}

fn resolve_max_length(length: Option<Length>, containing_size: Option<f32>) -> Option<f32> {
    match length {
        None => None,
        Some(length) => match resolve_length(length, containing_size) {
            ResolvedLength::Specified(value) => Some(value),
            ResolvedLength::UnresolvedPercent => None,
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn resolve_axis_border_size(
    explicit: Option<Length>,
    auto_border: f32,
    containing_size: Option<f32>,
    padding: f32,
    box_sizing: BoxSizing,
    min: Option<Length>,
    max: Option<Length>,
) -> f32 {
    let candidate = match explicit.map(|length| resolve_length(length, containing_size)) {
        Some(ResolvedLength::Specified(value)) if box_sizing == BoxSizing::ContentBox => {
            clamped_add(value, clamped_add(padding, padding))
        }
        Some(ResolvedLength::Specified(value)) => value,
        Some(ResolvedLength::UnresolvedPercent) | None => normalize_length(auto_border),
    };
    apply_border_constraints(
        candidate,
        resolve_min_length(min, containing_size),
        resolve_max_length(max, containing_size),
    )
}

#[derive(Debug, Clone, Copy)]
struct AbsoluteAxisSolution {
    origin: f32,
    size: f32,
}

#[allow(clippy::too_many_arguments)]
fn resolve_absolute_axis(
    containing_start: f32,
    containing_size: f32,
    start: Option<Inset>,
    end: Option<Inset>,
    explicit: Option<Length>,
    intrinsic_border_size: f32,
    margin: f32,
    padding: f32,
    box_sizing: BoxSizing,
    min: Option<Length>,
    max: Option<Length>,
) -> AbsoluteAxisSolution {
    let cb_start = f64::from(clamped_coordinate(f64::from(containing_start)));
    let cb_size = normalize_length(containing_size);
    let containing = Some(cb_size);
    let start_specified = inset_is_specified(start);
    let end_specified = inset_is_specified(end);
    let margin = f64::from(normalize_length(margin));

    let size = if explicit.is_some() {
        resolve_axis_border_size(explicit, 0.0, containing, padding, box_sizing, min, max)
    } else if start_specified && end_specified {
        let start_distance = resolve_inset_distance(start, cb_size).unwrap_or(0.0);
        let end_distance = resolve_inset_distance(end, cb_size).unwrap_or(0.0);
        let stretch = (f64::from(cb_size) - start_distance - end_distance - 2.0 * margin).max(0.0);
        apply_border_constraints(
            clamped_extent(stretch),
            resolve_min_length(min, containing),
            resolve_max_length(max, containing),
        )
    } else {
        apply_border_constraints(
            normalize_length(intrinsic_border_size),
            resolve_min_length(min, containing),
            resolve_max_length(max, containing),
        )
    };

    let origin = if start_specified {
        cb_start + resolve_inset_distance(start, cb_size).unwrap_or(0.0) + margin
    } else if end_specified {
        cb_start + f64::from(cb_size)
            - resolve_inset_distance(end, cb_size).unwrap_or(0.0)
            - margin
            - f64::from(size)
    } else {
        cb_start + margin
    };

    AbsoluteAxisSolution {
        origin: clamped_coordinate(origin),
        size,
    }
}

fn normalize_basis(value: Option<FlexBasis>) -> FlexBasis {
    match value {
        Some(FlexBasis::Px(length)) => FlexBasis::Px(normalize_length(length)),
        _ => FlexBasis::Auto,
    }
}

fn normalize_weight(value: Option<f32>) -> f32 {
    normalized_length(value)
}

fn clamped_extent(value: f64) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        let clamped = value.clamp(0.0, f64::from(MAX_LAYOUT_EXTENT)) as f32;
        if clamped == 0.0 {
            0.0
        } else {
            clamped
        }
    }
}

fn clamped_coordinate(value: f64) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        let clamped =
            value.clamp(-f64::from(MAX_LAYOUT_EXTENT), f64::from(MAX_LAYOUT_EXTENT)) as f32;
        if clamped == 0.0 {
            0.0
        } else {
            clamped
        }
    }
}

fn clamped_add(left: f32, right: f32) -> f32 {
    clamped_extent(f64::from(left) + f64::from(right))
}

fn clamped_mul(left: f32, count: usize) -> f32 {
    clamped_extent(f64::from(left) * count as f64)
}

fn clamped_content_box(border_box: Rect, padding: f32) -> Rect {
    let padding = f64::from(normalize_length(padding));
    let width = f64::from(border_box.width);
    let height = f64::from(border_box.height);
    let left = f64::from(border_box.x) + padding.min(width);
    let top = f64::from(border_box.y) + padding.min(height);
    let inner_width = (width - 2.0 * padding).max(0.0);
    let inner_height = (height - 2.0 * padding).max(0.0);
    Rect::new(
        clamped_coordinate(left),
        clamped_coordinate(top),
        clamped_extent(inner_width),
        clamped_extent(inner_height),
    )
}

fn normalize_clip_rect(rect: Rect) -> Rect {
    if rect.x.is_finite()
        && rect.y.is_finite()
        && rect.width.is_finite()
        && rect.height.is_finite()
        && rect.width > 0.0
        && rect.height > 0.0
        && rect.right().is_finite()
        && rect.bottom().is_finite()
    {
        rect
    } else {
        Rect::new(0.0, 0.0, 0.0, 0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ClipInterval {
    start: f64,
    end: f64,
}

impl ClipInterval {
    fn empty() -> Self {
        Self {
            start: 0.0,
            end: 0.0,
        }
    }

    fn from_axis(start: f32, extent: f32) -> Self {
        let start = f64::from(start);
        let extent = f64::from(normalize_length(extent));
        let end = start + extent;
        if start.is_finite() && end.is_finite() && extent > 0.0 {
            Self { start, end }
        } else {
            Self::empty()
        }
    }

    fn intersect(self, other: Self) -> Self {
        Self {
            start: self.start.max(other.start),
            end: self.end.min(other.end),
        }
    }

    fn expanded_by(self, margin: f64) -> Self {
        if !self.is_positive() || !margin.is_finite() || margin <= 0.0 {
            return self;
        }
        let margin = margin.min(f64::from(MAX_LAYOUT_EXTENT));
        let start = self.start - margin;
        let end = self.end + margin;
        if start.is_finite() && end.is_finite() && end > start {
            Self { start, end }
        } else {
            Self::empty()
        }
    }

    fn is_positive(self) -> bool {
        self.start.is_finite() && self.end.is_finite() && self.end > self.start
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ClipAxes {
    x: ClipInterval,
    y: ClipInterval,
}

impl ClipAxes {
    fn from_rect(rect: Rect) -> Self {
        let rect = normalize_clip_rect(rect);
        Self {
            x: ClipInterval::from_axis(rect.x, rect.width),
            y: ClipInterval::from_axis(rect.y, rect.height),
        }
    }

    fn clipped_by(
        self,
        border_box: Rect,
        overflow_x: Overflow,
        overflow_y: Overflow,
        overflow_clip_margin: f32,
    ) -> Self {
        let mut clipped = self;
        let margin = f64::from(normalize_length(overflow_clip_margin));
        let apply_axis =
            |inherited: ClipInterval, border: ClipInterval, overflow: Overflow| match overflow {
                Overflow::Visible => inherited,
                Overflow::Clip => inherited.intersect(border.expanded_by(margin)),
                Overflow::Hidden | Overflow::Scroll | Overflow::Auto => inherited.intersect(border),
            };
        clipped.x = apply_axis(
            clipped.x,
            ClipInterval::from_axis(border_box.x, border_box.width),
            overflow_x,
        );
        clipped.y = apply_axis(
            clipped.y,
            ClipInterval::from_axis(border_box.y, border_box.height),
            overflow_y,
        );
        clipped
    }

    fn is_positive(self) -> bool {
        self.x.is_positive() && self.y.is_positive()
    }

    fn to_rect(self) -> Rect {
        if !self.is_positive() {
            return Rect::new(0.0, 0.0, 0.0, 0.0);
        }
        normalize_clip_rect(Rect::new(
            self.x.start as f32,
            self.y.start as f32,
            (self.x.end - self.x.start) as f32,
            (self.y.end - self.y.start) as f32,
        ))
    }
}

fn normalize_containing_block(rect: Rect) -> Rect {
    Rect::new(
        clamped_coordinate(f64::from(rect.x)),
        clamped_coordinate(f64::from(rect.y)),
        normalize_length(rect.width),
        normalize_length(rect.height),
    )
}

fn descendant_absolute_containing_block(
    position: Position,
    has_transform: bool,
    content_box: Rect,
    inherited: Rect,
) -> Rect {
    if position != Position::Static || has_transform {
        normalize_containing_block(content_box)
    } else {
        inherited
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Axis {
    Width,
    Height,
}

impl Axis {
    fn cross(self) -> Self {
        match self {
            Self::Width => Self::Height,
            Self::Height => Self::Width,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct AxisPair<T> {
    width: T,
    height: T,
}

impl<T: Copy> AxisPair<T> {
    fn get(&self, axis: Axis) -> T {
        match axis {
            Axis::Width => self.width,
            Axis::Height => self.height,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct NormalizedStyle {
    padding: f32,
    gap: Option<Length>,
    row_gap: Option<Length>,
    column_gap: Option<Length>,
    margin: f32,
    width: Option<Length>,
    height: Option<Length>,
    min: AxisPair<Option<Length>>,
    max: AxisPair<Option<Length>>,
    box_sizing: BoxSizing,
    overflow_x: Overflow,
    overflow_y: Overflow,
    overflow_clip_margin: f32,
    flex_grow: f32,
    flex_shrink: f32,
    flex_basis: FlexBasis,
    justify_content: JustifyContent,
    align_items: AlignItems,
    flex_direction: Option<FlexDirection>,
    flex_wrap: FlexWrap,
    align_content: AlignContent,
    align_self: AlignSelf,
    order: i32,
    z_index: ZIndex,
    position: Position,
    top: Option<Inset>,
    right: Option<Inset>,
    bottom: Option<Inset>,
    left: Option<Inset>,
    transform: Option<TransformList>,
    transform_source: Option<Transform>,
    transform_origin: Option<TransformOrigin>,
    has_transform: bool,
}

impl NormalizedStyle {
    fn from_style(style: &Style) -> Self {
        let transform = normalized_transform_list(style.transform);
        let transform_source = style.transform;
        Self {
            padding: normalized_length(style.padding),
            gap: normalize_optional_length(style.gap),
            row_gap: normalize_optional_length(style.row_gap),
            column_gap: normalize_optional_length(style.column_gap),
            margin: normalized_length(style.margin),
            width: normalize_optional_length(style.width),
            height: normalize_optional_length(style.height),
            min: AxisPair {
                width: normalize_optional_length(style.min_width),
                height: normalize_optional_length(style.min_height),
            },
            max: AxisPair {
                width: normalize_optional_length(style.max_width),
                height: normalize_optional_length(style.max_height),
            },
            box_sizing: style.box_sizing.unwrap_or(BoxSizing::BorderBox),
            overflow_x: style
                .overflow_x
                .or(style.overflow)
                .unwrap_or(Overflow::Visible),
            overflow_y: style
                .overflow_y
                .or(style.overflow)
                .unwrap_or(Overflow::Visible),
            overflow_clip_margin: normalized_length(style.overflow_clip_margin),
            flex_grow: normalize_weight(style.flex_grow),
            flex_shrink: normalize_weight(style.flex_shrink),
            flex_basis: normalize_basis(style.flex_basis),
            justify_content: style.justify_content.unwrap_or(JustifyContent::FlexStart),
            align_items: style.align_items.unwrap_or(AlignItems::Stretch),
            flex_direction: style.flex_direction,
            flex_wrap: style.flex_wrap.unwrap_or(FlexWrap::Nowrap),
            align_content: style.align_content.unwrap_or(AlignContent::Stretch),
            align_self: style.align_self.unwrap_or(AlignSelf::Auto),
            order: style.order.unwrap_or(0),
            z_index: style.z_index.unwrap_or(ZIndex::Auto),
            position: style.position.unwrap_or(Position::Static),
            top: normalize_inset(style.top),
            right: normalize_inset(style.right),
            bottom: normalize_inset(style.bottom),
            left: normalize_inset(style.left),
            transform,
            transform_source,
            transform_origin: style.transform_origin.map(|origin| TransformOrigin {
                x: normalize_signed_length(origin.x),
                y: normalize_signed_length(origin.y),
            }),
            has_transform: style.transform.is_some(),
        }
    }

    fn size(&self, axis: Axis) -> Option<Length> {
        match axis {
            Axis::Width => self.width,
            Axis::Height => self.height,
        }
    }

    fn min(&self, axis: Axis) -> Option<Length> {
        self.min.get(axis)
    }

    fn max(&self, axis: Axis) -> Option<Length> {
        self.max.get(axis)
    }

    fn constrain(&self, axis: Axis, value: f32, containing_size: Option<f32>) -> f32 {
        apply_border_constraints(
            value,
            resolve_min_length(self.min(axis), containing_size),
            resolve_max_length(self.max(axis), containing_size),
        )
    }

    fn overflow(&self) -> Overflow {
        aggregate_overflow(self.overflow_x, self.overflow_y)
    }

    fn resolve_border_size(
        &self,
        axis: Axis,
        auto_border: f32,
        containing_size: Option<f32>,
    ) -> f32 {
        resolve_axis_border_size(
            self.size(axis),
            auto_border,
            containing_size,
            self.padding,
            self.box_sizing,
            self.min(axis),
            self.max(axis),
        )
    }

    fn direction(&self, tag: Tag) -> FlexDirection {
        self.flex_direction
            .unwrap_or_else(|| tag.default_flex_direction())
    }

    fn relative_offset(&self, containing_width: f32, containing_height: f32) -> Point {
        if self.position != Position::Relative {
            return Point::new(0.0, 0.0);
        }
        let x = if let Some(value) = resolve_inset_distance(self.left, containing_width) {
            value
        } else if let Some(value) = resolve_inset_distance(self.right, containing_width) {
            -value
        } else {
            0.0
        };
        let y = if let Some(value) = resolve_inset_distance(self.top, containing_height) {
            value
        } else if let Some(value) = resolve_inset_distance(self.bottom, containing_height) {
            -value
        } else {
            0.0
        };
        Point::new(clamped_coordinate(x), clamped_coordinate(y))
    }
}

#[derive(Debug, Clone, Copy)]
struct FlexItem {
    initial_main: f32,
    margin: f32,
    grow: f32,
    shrink: f32,
    min_main: f32,
    max_main: Option<f32>,
}

impl FlexItem {
    fn bounds(&self) -> (f64, f64) {
        let min = f64::from(normalize_length(self.min_main));
        let max = self.max_main.map_or(f64::from(MAX_LAYOUT_EXTENT), |value| {
            f64::from(normalize_length(value)).max(min)
        });
        (min, max)
    }
}

struct MainSolution {
    sizes: Vec<f32>,
    free: f64,
}

fn flex_main_free_space(items: &[FlexItem], sizes: &[f64], container_main: f64, gap: f64) -> f64 {
    let gap_total = if items.is_empty() {
        0.0
    } else {
        gap * (items.len() - 1) as f64
    };
    let outer_total: f64 = items
        .iter()
        .zip(sizes)
        .map(|(item, size)| *size + 2.0 * f64::from(item.margin))
        .sum();
    container_main - gap_total - outer_total
}

fn resolve_flex_main(items: &[FlexItem], container_main: f64, gap: f64) -> MainSolution {
    let count = items.len();
    if count == 0 {
        return MainSolution {
            sizes: Vec::new(),
            free: 0.0,
        };
    }

    let mut sizes: Vec<f64> = items
        .iter()
        .map(|item| f64::from(normalize_length(item.initial_main)))
        .collect();
    let mut free = flex_main_free_space(items, &sizes, container_main, gap);

    if free > 0.0 {
        let mut frozen = vec![false; count];
        for _ in 0..count {
            if free <= 0.0 {
                break;
            }
            let total_grow: f64 = items
                .iter()
                .zip(&frozen)
                .filter(|(_, is_frozen)| !**is_frozen)
                .map(|(item, _)| f64::from(item.grow))
                .sum();
            if total_grow <= 0.0 {
                break;
            }

            let mut proposed_sizes = vec![0.0; count];
            let mut violations = Vec::new();
            for (index, (item, size)) in items.iter().zip(&sizes).enumerate() {
                if frozen[index] {
                    continue;
                }
                let weight = f64::from(item.grow);
                if weight <= 0.0 {
                    continue;
                }
                let proposed = size + free * (weight / total_grow);
                let (min, max) = item.bounds();
                if proposed > max {
                    violations.push((index, max));
                } else if proposed < min {
                    violations.push((index, min));
                } else {
                    proposed_sizes[index] = proposed;
                }
            }

            if violations.is_empty() {
                for index in 0..count {
                    if !frozen[index] && items[index].grow > 0.0 {
                        sizes[index] = proposed_sizes[index];
                    }
                }
                break;
            }
            for (index, value) in violations {
                sizes[index] = value;
                frozen[index] = true;
            }
            free = flex_main_free_space(items, &sizes, container_main, gap);
        }
    } else if free < 0.0 {
        let mut frozen: Vec<bool> = items
            .iter()
            .map(|item| f64::from(item.shrink) * f64::from(item.initial_main) <= 0.0)
            .collect();
        for _ in 0..count {
            if free >= 0.0 {
                break;
            }
            let total_weight: f64 = items
                .iter()
                .zip(&frozen)
                .filter(|(_, is_frozen)| !**is_frozen)
                .map(|(item, _)| f64::from(item.shrink) * f64::from(item.initial_main))
                .sum();
            if total_weight <= 0.0 {
                break;
            }

            let overflow = -free;
            let mut proposed_sizes = vec![0.0; count];
            let mut violations = Vec::new();
            for (index, (item, size)) in items.iter().zip(&sizes).enumerate() {
                if frozen[index] {
                    continue;
                }
                let weight = f64::from(item.shrink) * f64::from(item.initial_main);
                if weight <= 0.0 {
                    continue;
                }
                let proposed = size - overflow * (weight / total_weight);
                let (min, max) = item.bounds();
                if proposed < min {
                    violations.push((index, min));
                } else if proposed > max {
                    violations.push((index, max));
                } else {
                    proposed_sizes[index] = proposed;
                }
            }

            if violations.is_empty() {
                for index in 0..count {
                    if !frozen[index] {
                        sizes[index] = proposed_sizes[index];
                    }
                }
                break;
            }
            for (index, value) in violations {
                sizes[index] = value;
                frozen[index] = true;
            }
            free = flex_main_free_space(items, &sizes, container_main, gap);
        }
    }

    free = flex_main_free_space(items, &sizes, container_main, gap);
    MainSolution {
        sizes: sizes.into_iter().map(clamped_extent).collect(),
        free,
    }
}

fn justify_offsets(justify: JustifyContent, free: f64, count: usize) -> (f64, f64) {
    if count == 0 {
        return (0.0, 0.0);
    }
    let n = count as f64;
    if free > 0.0 {
        match justify {
            JustifyContent::FlexStart => (0.0, 0.0),
            JustifyContent::FlexEnd => (free, 0.0),
            JustifyContent::Center => (free * 0.5, 0.0),
            JustifyContent::SpaceBetween => {
                if count == 1 {
                    (0.0, 0.0)
                } else {
                    (0.0, free / (n - 1.0))
                }
            }
            JustifyContent::SpaceAround => (free / (2.0 * n), free / n),
            JustifyContent::SpaceEvenly => {
                let extra = free / (n + 1.0);
                (extra, extra)
            }
        }
    } else {
        match justify {
            JustifyContent::FlexStart | JustifyContent::SpaceBetween => (0.0, 0.0),
            JustifyContent::FlexEnd => (free, 0.0),
            JustifyContent::Center | JustifyContent::SpaceAround | JustifyContent::SpaceEvenly => {
                (free * 0.5, 0.0)
            }
        }
    }
}

fn build_flex_lines(
    positioning_order: &[usize],
    outer_main: &[f64],
    container_main: f64,
    gap: f64,
    flex_wrap: FlexWrap,
) -> Vec<Vec<usize>> {
    let mut lines = Vec::new();
    if positioning_order.is_empty() {
        return lines;
    }
    if flex_wrap == FlexWrap::Nowrap {
        lines.push(positioning_order.to_vec());
        return lines;
    }

    let mut current_line = Vec::new();
    let mut used = 0.0_f64;
    for &index in positioning_order {
        let outer = outer_main.get(index).copied().unwrap_or(0.0);
        if current_line.is_empty() {
            current_line.push(index);
            used = outer;
            continue;
        }
        let next_used = used + gap + outer;
        if next_used <= container_main {
            current_line.push(index);
            used = next_used;
        } else {
            lines.push(std::mem::take(&mut current_line));
            current_line.push(index);
            used = outer;
        }
    }
    if !current_line.is_empty() {
        lines.push(current_line);
    }
    lines
}

fn align_content_offsets(align_content: AlignContent, free: f64, count: usize) -> (f64, f64) {
    if count == 0 {
        return (0.0, 0.0);
    }
    let n = count as f64;
    if free > 0.0 {
        match align_content {
            AlignContent::Stretch | AlignContent::FlexStart => (0.0, 0.0),
            AlignContent::FlexEnd => (free, 0.0),
            AlignContent::Center => (free * 0.5, 0.0),
            AlignContent::SpaceBetween => {
                if count == 1 {
                    (0.0, 0.0)
                } else {
                    (0.0, free / (n - 1.0))
                }
            }
            AlignContent::SpaceAround => (free / (2.0 * n), free / n),
            AlignContent::SpaceEvenly => {
                let extra = free / (n + 1.0);
                (extra, extra)
            }
        }
    } else {
        match align_content {
            AlignContent::Stretch | AlignContent::FlexStart | AlignContent::SpaceBetween => {
                (0.0, 0.0)
            }
            AlignContent::FlexEnd => (free, 0.0),
            AlignContent::Center | AlignContent::SpaceAround | AlignContent::SpaceEvenly => {
                (free * 0.5, 0.0)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayoutNodeId(u32);

impl LayoutNodeId {
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
struct LayoutPaint {
    background_color: Option<Color>,
    border_color: Option<Color>,
    border_width: f32,
    border_radius: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutNode {
    pub id: LayoutNodeId,
    pub parent: Option<LayoutNodeId>,
    pub children: Vec<LayoutNodeId>,
    pub tag: Tag,
    pub source_id: Option<String>,
    pub source_path: Vec<usize>,
    pub position: Position,
    pub overflow: Overflow,
    pub overflow_x: Overflow,
    pub overflow_y: Overflow,
    pub overflow_clip_margin: f32,
    pub relative_offset: Point,
    pub translate: Point,
    pub scale: Point,
    pub rotate: f32,
    pub skew_x_degrees: f32,
    pub skew_y_degrees: f32,
    pub transform_list: Option<TransformList>,
    pub transform_origin: Point,
    pub local_border_box: Rect,
    pub local_content_box: Rect,
    pub local_to_final: Affine2D,
    pub border_polygon: ConvexPolygon,
    pub content_polygon: ConvexPolygon,
    pub clip_polygon: ConvexPolygon,
    pub border_box: Rect,
    pub content_box: Rect,
    pub clip_rect: Rect,
    pub visible: bool,
    pub stacking_order: u32,
    pub z_index: ZIndex,
    pub stacking_context: bool,
    paint: LayoutPaint,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutTree {
    target: RenderTarget,
    root: LayoutNodeId,
    nodes: Vec<LayoutNode>,
    applied_scroll_offsets: BTreeMap<Vec<usize>, ScrollOffset>,
    fixed_viewport_isolated: Vec<bool>,
}

impl LayoutTree {
    #[must_use]
    pub fn target(&self) -> RenderTarget {
        self.target
    }

    #[must_use]
    pub fn root(&self) -> LayoutNodeId {
        self.root
    }

    #[must_use]
    pub fn nodes(&self) -> &[LayoutNode] {
        &self.nodes
    }

    #[must_use]
    pub fn node(&self, id: LayoutNodeId) -> Option<&LayoutNode> {
        self.nodes.get(id.index()).filter(|node| node.id == id)
    }

    #[must_use]
    pub fn parent(&self, id: LayoutNodeId) -> Option<LayoutNodeId> {
        self.node(id).and_then(|node| node.parent)
    }

    #[must_use]
    pub fn children(&self, id: LayoutNodeId) -> Option<&[LayoutNodeId]> {
        self.node(id).map(|node| node.children.as_slice())
    }

    #[must_use]
    pub fn applied_scroll_offset(&self, source_path: &[usize]) -> Option<ScrollOffset> {
        let node = self
            .nodes
            .iter()
            .find(|node| node.source_path.as_slice() == source_path)?;
        if !is_scrollable_overflow(node.overflow_x) && !is_scrollable_overflow(node.overflow_y) {
            return None;
        }
        Some(
            self.applied_scroll_offsets
                .get(source_path)
                .copied()
                .unwrap_or_default(),
        )
    }

    #[must_use]
    pub fn is_fixed_viewport_isolated(&self, id: LayoutNodeId) -> bool {
        self.node(id).is_some()
            && self
                .fixed_viewport_isolated
                .get(id.index())
                .copied()
                .unwrap_or(false)
    }

    #[must_use]
    pub fn display_list(&self) -> DisplayList {
        let mut list = DisplayList::new(self.target, Color::TRANSPARENT);
        let mut ordered: Vec<&LayoutNode> = self.nodes.iter().collect();
        ordered.sort_by_key(|node| node.stacking_order);
        for node in ordered {
            if !node.visible || node.local_to_final.inverse().is_none() {
                continue;
            }
            let rect = node.local_border_box;
            let clip = Some(Clip::from_polygon(
                node.clip_rect,
                node.clip_polygon.clone(),
            ));
            if let Some(color) = node.paint.background_color {
                list.fill_rect_with_affine(
                    rect,
                    color,
                    node.paint.border_radius,
                    clip.clone(),
                    node.local_to_final,
                );
            }
            if node.paint.border_width > 0.0 {
                if let Some(color) = node.paint.border_color {
                    list.stroke_rect_with_affine(
                        rect,
                        color,
                        node.paint.border_width,
                        node.paint.border_radius,
                        clip,
                        node.local_to_final,
                    );
                }
            }
        }
        list
    }

    #[must_use]
    pub fn hit_test(&self, point: Point) -> Option<LayoutNodeId> {
        if !point.is_finite() {
            return None;
        }
        let mut ordered: Vec<&LayoutNode> = self.nodes.iter().filter(|node| node.visible).collect();
        ordered.sort_by_key(|node| std::cmp::Reverse(node.stacking_order));
        ordered
            .into_iter()
            .find(|node| {
                node.clip_polygon.contains(point)
                    && node
                        .local_to_final
                        .inverse()
                        .and_then(|inverse| inverse.map_point(point))
                        .is_some_and(|local| node.local_border_box.contains(local))
            })
            .map(|node| node.id)
    }
}

#[must_use]
pub fn compute_layout<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
) -> LayoutTree {
    compute_layout_with_scroll_offsets(root, sheet, target, &BTreeMap::new())
}

#[must_use]
pub fn compute_layout_with_scroll_offsets<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
    scroll_offsets: &BTreeMap<Vec<usize>, ScrollOffset>,
) -> LayoutTree {
    let root_style = resolve_style(root, sheet, &[]);
    let root_norm = NormalizedStyle::from_style(&root_style);
    let target_width = target.size.width as f32;
    let target_height = target.size.height as f32;
    let margin = root_norm.margin;
    let containing_width = Some(normalize_length(target_width));
    let containing_height = Some(normalize_length(target_height));
    let viewport = Rect::new(0.0, 0.0, target_width, target_height);
    let root_box = if matches!(root_norm.position, Position::Absolute | Position::Fixed) {
        let horizontal = resolve_absolute_axis(
            0.0,
            target_width,
            root_norm.left,
            root_norm.right,
            root_norm.width,
            intrinsic_size(root, &root_style, sheet, &[], Axis::Width),
            margin,
            root_norm.padding,
            root_norm.box_sizing,
            root_norm.min(Axis::Width),
            root_norm.max(Axis::Width),
        );
        let vertical = resolve_absolute_axis(
            0.0,
            target_height,
            root_norm.top,
            root_norm.bottom,
            root_norm.height,
            intrinsic_size(root, &root_style, sheet, &[], Axis::Height),
            margin,
            root_norm.padding,
            root_norm.box_sizing,
            root_norm.min(Axis::Height),
            root_norm.max(Axis::Height),
        );
        Rect::new(
            horizontal.origin,
            vertical.origin,
            horizontal.size,
            vertical.size,
        )
    } else {
        let available_width = clamped_extent(f64::from(target_width) - 2.0 * f64::from(margin));
        let available_height = clamped_extent(f64::from(target_height) - 2.0 * f64::from(margin));
        let width = root_norm.resolve_border_size(Axis::Width, available_width, containing_width);
        let height =
            root_norm.resolve_border_size(Axis::Height, available_height, containing_height);
        let origin = clamped_coordinate(f64::from(margin));
        Rect::new(origin, origin, width, height)
    };
    let mut builder = LayoutBuilder {
        sheet,
        nodes: Vec::new(),
        visual_meta: Vec::new(),
    };
    let root_id = builder.build_node(
        root,
        root_box,
        &root_style,
        TraversalContext {
            parent: None,
            source_path: Vec::new(),
            ancestors: &[],
            ancestor_clip: ClipAxes::from_rect(viewport),
            absolute_containing_block: viewport,
            nearest_transform_block: None,
            viewport_rect: normalize_containing_block(viewport),
            containing_width: target_width,
            containing_height: target_height,
        },
    );
    let nodes = builder.nodes;
    let visual_meta = builder.visual_meta;
    let fixed_viewport_isolated = nodes
        .iter()
        .zip(&visual_meta)
        .map(|(node, meta)| {
            node.position == Position::Fixed && meta.nearest_transform_block.is_none()
        })
        .collect();
    let mut tree = LayoutTree {
        target,
        root: root_id,
        nodes,
        applied_scroll_offsets: BTreeMap::new(),
        fixed_viewport_isolated,
    };
    tree.applied_scroll_offsets = compute_applied_scroll_offsets(&tree, scroll_offsets);
    let scrolled_base =
        compute_scrolled_base_borders(&tree, &visual_meta, &tree.applied_scroll_offsets);
    let sticky_displacements = precompute_sticky_displacements(
        &tree,
        &visual_meta,
        normalize_containing_block(viewport),
        &scrolled_base,
    );
    apply_visual_geometry(
        &mut tree,
        &visual_meta,
        viewport,
        &scrolled_base,
        &sticky_displacements,
    );
    apply_stacking_order(&mut tree);
    tree
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct ScrollMetrics {
    x: f64,
    y: f64,
}

fn normalize_scroll_axis(value: f32, max_scroll: f64) -> f32 {
    if !value.is_finite() || value <= 0.0 {
        return 0.0;
    }
    let extent = f64::from(MAX_LAYOUT_EXTENT);
    let limit = if max_scroll.is_finite() {
        max_scroll.clamp(0.0, extent)
    } else {
        0.0
    };
    let safe = f64::from(value).min(extent).min(limit);
    if safe.is_finite() {
        safe as f32
    } else {
        0.0
    }
}

fn normalize_scroll_offset(raw: ScrollOffset, metrics: ScrollMetrics) -> ScrollOffset {
    ScrollOffset {
        x: normalize_scroll_axis(raw.x, metrics.x),
        y: normalize_scroll_axis(raw.y, metrics.y),
    }
}

fn is_scrollable_overflow(overflow: Overflow) -> bool {
    matches!(overflow, Overflow::Scroll | Overflow::Auto)
}

fn compute_scroll_metrics(tree: &LayoutTree, index: usize) -> ScrollMetrics {
    if tree.target.size.width == 0 || tree.target.size.height == 0 {
        return ScrollMetrics::default();
    }
    let Some(container) = tree.nodes.get(index) else {
        return ScrollMetrics::default();
    };
    let container_box = container.border_box;
    let container_right = f64::from(container_box.x) + f64::from(container_box.width);
    let container_bottom = f64::from(container_box.y) + f64::from(container_box.height);
    let scrolls_x = is_scrollable_overflow(container.overflow_x);
    let scrolls_y = is_scrollable_overflow(container.overflow_y);
    if !scrolls_x && !scrolls_y {
        return ScrollMetrics::default();
    }
    let mut max_x = 0.0_f64;
    let mut max_y = 0.0_f64;
    let mut pending: Vec<usize> = container
        .children
        .iter()
        .rev()
        .map(|child| child.index())
        .collect();
    while let Some(child_index) = pending.pop() {
        let Some(child) = tree.nodes.get(child_index) else {
            continue;
        };
        if matches!(child.position, Position::Absolute | Position::Fixed) {
            continue;
        }
        let child_right = f64::from(child.border_box.x) + f64::from(child.border_box.width);
        let child_bottom = f64::from(child.border_box.y) + f64::from(child.border_box.height);
        if scrolls_x {
            max_x = max_x.max(child_right - container_right);
        }
        if scrolls_y {
            max_y = max_y.max(child_bottom - container_bottom);
        }
        for grandchild in child.children.iter().rev() {
            pending.push(grandchild.index());
        }
    }
    let extent = f64::from(MAX_LAYOUT_EXTENT);
    ScrollMetrics {
        x: if scrolls_x && max_x.is_finite() {
            max_x.clamp(0.0, extent)
        } else {
            0.0
        },
        y: if scrolls_y && max_y.is_finite() {
            max_y.clamp(0.0, extent)
        } else {
            0.0
        },
    }
}

fn compute_applied_scroll_offsets(
    tree: &LayoutTree,
    requested: &BTreeMap<Vec<usize>, ScrollOffset>,
) -> BTreeMap<Vec<usize>, ScrollOffset> {
    let mut applied = BTreeMap::new();
    for (index, node) in tree.nodes.iter().enumerate() {
        if !is_scrollable_overflow(node.overflow_x) && !is_scrollable_overflow(node.overflow_y) {
            continue;
        }
        let metrics = compute_scroll_metrics(tree, index);
        let raw = requested
            .get(&node.source_path)
            .copied()
            .unwrap_or_default();
        applied.insert(
            node.source_path.clone(),
            normalize_scroll_offset(raw, metrics),
        );
    }
    applied
}

#[derive(Debug, Clone, Copy, Default)]
struct ScrollAccumulation {
    x: f64,
    y: f64,
}

fn compute_scrolled_base_borders(
    tree: &LayoutTree,
    visual_meta: &[NodeVisualMeta],
    scroll_offsets: &BTreeMap<Vec<usize>, ScrollOffset>,
) -> Vec<Rect> {
    let mut bases = vec![Rect::new(0.0, 0.0, 0.0, 0.0); tree.nodes.len()];
    let root_index = tree.root.index();
    if root_index >= tree.nodes.len() {
        return bases;
    }

    let mut pending = vec![(root_index, ScrollAccumulation::default())];
    while let Some((index, inherited)) = pending.pop() {
        let Some(node) = tree.nodes.get(index) else {
            continue;
        };
        let accumulation = if node.position == Position::Fixed
            && visual_meta
                .get(index)
                .and_then(|meta| meta.nearest_transform_block)
                .is_none()
        {
            ScrollAccumulation::default()
        } else {
            inherited
        };
        bases[index] = Rect::new(
            clamped_coordinate(f64::from(node.border_box.x) + accumulation.x),
            clamped_coordinate(f64::from(node.border_box.y) + accumulation.y),
            normalize_length(node.border_box.width),
            normalize_length(node.border_box.height),
        );

        let (overflow_x, overflow_y) = visual_meta
            .get(index)
            .map_or((node.overflow_x, node.overflow_y), |meta| {
                (meta.overflow_x, meta.overflow_y)
            });
        let mut child_accumulation = accumulation;
        let offset = scroll_offsets
            .get(&node.source_path)
            .copied()
            .unwrap_or_default();
        if is_scrollable_overflow(overflow_x) {
            child_accumulation.x -= f64::from(offset.x);
        }
        if is_scrollable_overflow(overflow_y) {
            child_accumulation.y -= f64::from(offset.y);
        }
        for child in node.children.iter().rev() {
            pending.push((child.index(), child_accumulation));
        }
    }
    bases
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct VisualDisplacement {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StickySide {
    Start,
    End,
}

fn sticky_active_inset(
    start: Option<Inset>,
    end: Option<Inset>,
    viewport_extent: f64,
) -> Option<(StickySide, f64)> {
    let extent = f64::from(normalize_length(viewport_extent as f32));
    if inset_is_specified(start) {
        resolve_inset_distance(start, extent as f32)
            .filter(|value| value.is_finite())
            .map(|value| (StickySide::Start, value))
    } else if inset_is_specified(end) {
        resolve_inset_distance(end, extent as f32)
            .filter(|value| value.is_finite())
            .map(|value| (StickySide::End, value))
    } else {
        None
    }
}

fn solve_sticky_axis(
    viewport_start: f64,
    viewport_size: f64,
    parent_start: f64,
    parent_size: f64,
    normal_start: f64,
    normal_size: f64,
    active_inset: Option<(StickySide, f64)>,
) -> f64 {
    let Some((side, inset)) = active_inset else {
        return 0.0;
    };
    if ![
        viewport_start,
        viewport_size,
        parent_start,
        parent_size,
        normal_start,
        normal_size,
        inset,
    ]
    .into_iter()
    .all(f64::is_finite)
    {
        return 0.0;
    }

    let viewport_start = f64::from(clamped_coordinate(viewport_start));
    let viewport_size = f64::from(clamped_extent(viewport_size));
    let parent_start = f64::from(clamped_coordinate(parent_start));
    let parent_size = f64::from(clamped_extent(parent_size));
    let normal_start = f64::from(clamped_coordinate(normal_start));
    let normal_size = f64::from(clamped_extent(normal_size));
    let inset = inset.clamp(-f64::from(MAX_LAYOUT_EXTENT), f64::from(MAX_LAYOUT_EXTENT));
    let parent_end = parent_start + parent_size;
    let viewport_end = viewport_start + viewport_size;
    let contained_end = parent_end - normal_size;
    let (lower, upper) = match side {
        StickySide::Start => ((parent_start.max(viewport_start + inset)), contained_end),
        StickySide::End => {
            let viewport_bound = viewport_end - inset - normal_size;
            (parent_start, contained_end.min(viewport_bound))
        }
    };
    if lower > upper {
        return 0.0;
    }
    let displacement = normal_start.clamp(lower, upper) - normal_start;
    if displacement.is_finite() {
        displacement.clamp(-f64::from(MAX_LAYOUT_EXTENT), f64::from(MAX_LAYOUT_EXTENT))
    } else {
        0.0
    }
}

fn precompute_sticky_displacements(
    tree: &LayoutTree,
    visual_meta: &[NodeVisualMeta],
    viewport: Rect,
    scrolled_base: &[Rect],
) -> Vec<VisualDisplacement> {
    let mut displacements = vec![VisualDisplacement::default(); tree.nodes.len()];
    let fallback_viewport = normalize_containing_block(viewport);
    for (index, node) in tree.nodes.iter().enumerate() {
        let Some(meta) = visual_meta.get(index) else {
            continue;
        };
        if meta.position != Position::Sticky {
            continue;
        }
        let x_container = nearest_scroll_ancestor_for_axis(tree, visual_meta, node, Axis::Width);
        let y_container = nearest_scroll_ancestor_for_axis(tree, visual_meta, node, Axis::Height);
        let node_border = scrolled_base.get(index).copied().unwrap_or(node.border_box);
        let parent_content = node.parent.map_or(fallback_viewport, |parent| {
            let parent_index = parent.index();
            let parent_border = scrolled_base.get(parent_index).copied().unwrap_or_else(|| {
                tree.nodes
                    .get(parent_index)
                    .map_or(fallback_viewport, |parent_node| parent_node.content_box)
            });
            clamped_content_box(
                parent_border,
                visual_meta
                    .get(parent_index)
                    .map_or(0.0, |meta| meta.padding),
            )
        });
        let x_viewport = x_container
            .and_then(|container_index| scrolled_base.get(container_index))
            .copied()
            .unwrap_or(fallback_viewport);
        let y_viewport = y_container
            .and_then(|container_index| scrolled_base.get(container_index))
            .copied()
            .unwrap_or(fallback_viewport);
        let x = solve_sticky_axis(
            f64::from(x_viewport.x),
            f64::from(x_viewport.width),
            f64::from(parent_content.x),
            f64::from(parent_content.width),
            f64::from(node_border.x),
            f64::from(node_border.width),
            sticky_active_inset(meta.left, meta.right, f64::from(x_viewport.width)),
        );
        let y = solve_sticky_axis(
            f64::from(y_viewport.y),
            f64::from(y_viewport.height),
            f64::from(parent_content.y),
            f64::from(parent_content.height),
            f64::from(node_border.y),
            f64::from(node_border.height),
            sticky_active_inset(meta.top, meta.bottom, f64::from(y_viewport.height)),
        );
        displacements[index] = VisualDisplacement { x, y };
    }
    displacements
}

fn nearest_scroll_ancestor_for_axis(
    tree: &LayoutTree,
    visual_meta: &[NodeVisualMeta],
    node: &LayoutNode,
    axis: Axis,
) -> Option<usize> {
    let mut current = node.parent;
    while let Some(parent_id) = current {
        let parent_index = parent_id.index();
        let parent = tree.nodes.get(parent_index)?;
        let overflow = match axis {
            Axis::Width => parent.overflow_x,
            Axis::Height => parent.overflow_y,
        };
        if is_scrollable_overflow(overflow) {
            return Some(parent_id.index());
        }
        if parent.position == Position::Fixed
            && visual_meta
                .get(parent_index)
                .is_none_or(|meta| meta.nearest_transform_block.is_none())
        {
            return None;
        }
        current = parent.parent;
    }
    None
}

#[derive(Debug, Clone, Copy)]
struct NodeVisualMeta {
    padding: f32,
    overflow_x: Overflow,
    overflow_y: Overflow,
    overflow_clip_margin: f32,
    transform: Option<Transform>,
    position: Position,
    top: Option<Inset>,
    right: Option<Inset>,
    bottom: Option<Inset>,
    left: Option<Inset>,
    nearest_transform_block: Option<Rect>,
}

fn clip_node_to_local_axis(
    inherited: &ConvexPolygon,
    node: &LayoutNode,
    axis: Axis,
    overflow: Overflow,
    clip_margin: f32,
) -> ConvexPolygon {
    if overflow == Overflow::Visible || inherited.vertices().len() < 3 {
        return inherited.clone();
    }
    let Some(inverse) = node.local_to_final.inverse() else {
        return ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 0.0, 0.0));
    };
    let local_inherited = inherited.transformed(inverse);
    let local_bounds = local_inherited.bounds();
    let margin = if overflow == Overflow::Clip {
        f64::from(normalize_length(clip_margin))
    } else {
        0.0
    };
    let (lower, upper) = match axis {
        Axis::Width => (
            f64::from(node.local_border_box.x) - margin,
            f64::from(node.local_border_box.right()) + margin,
        ),
        Axis::Height => (
            f64::from(node.local_border_box.y) - margin,
            f64::from(node.local_border_box.bottom()) + margin,
        ),
    };
    if !lower.is_finite()
        || !upper.is_finite()
        || upper <= lower
        || !local_bounds.x.is_finite()
        || !local_bounds.y.is_finite()
        || !local_bounds.width.is_finite()
        || !local_bounds.height.is_finite()
    {
        return ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 0.0, 0.0));
    }
    let lower = clamped_coordinate(lower);
    let upper = clamped_coordinate(upper);
    if upper <= lower {
        return ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 0.0, 0.0));
    }
    let band = match axis {
        Axis::Width => Rect::new(lower, local_bounds.y, upper - lower, local_bounds.height),
        Axis::Height => Rect::new(local_bounds.x, lower, local_bounds.width, upper - lower),
    };
    local_inherited
        .intersection(&ConvexPolygon::from_rect(band))
        .transformed(node.local_to_final)
}

fn node_is_visibly_intersecting(node: &LayoutNode) -> bool {
    node.local_border_box.width > 0.0
        && node.local_border_box.height > 0.0
        && node.local_border_box.width.is_finite()
        && node.local_border_box.height.is_finite()
        && node.local_to_final.inverse().is_some()
        && node.local_content_box.width >= 0.0
        && node.local_content_box.height >= 0.0
        && node.local_content_box.width.is_finite()
        && node.local_content_box.height.is_finite()
        && node.border_polygon.intersection(&node.clip_polygon).area() > 0.0
}

fn map_local_geometry(
    local_border_box: Rect,
    local_content_box: Rect,
    affine: Affine2D,
) -> (Affine2D, ConvexPolygon, ConvexPolygon) {
    let local_border_polygon = ConvexPolygon::from_rect(local_border_box);
    let local_content_polygon = ConvexPolygon::from_rect(local_content_box);
    let border_polygon = local_border_polygon.transformed(affine);
    let content_polygon = local_content_polygon.transformed(affine);
    let mapping_overflow = local_border_polygon
        .vertices()
        .iter()
        .chain(local_content_polygon.vertices())
        .any(|&point| affine.map_point(point).is_none());
    let affine = if mapping_overflow {
        Affine2D::scaling(0.0, 0.0)
    } else {
        affine
    };
    (affine, border_polygon, content_polygon)
}

fn aggregate_overflow(overflow_x: Overflow, overflow_y: Overflow) -> Overflow {
    fn strength(overflow: Overflow) -> u8 {
        match overflow {
            Overflow::Visible => 0,
            Overflow::Clip => 1,
            Overflow::Hidden => 2,
            Overflow::Auto => 3,
            Overflow::Scroll => 4,
        }
    }

    if strength(overflow_x) >= strength(overflow_y) {
        overflow_x
    } else {
        overflow_y
    }
}

fn apply_visual_geometry(
    tree: &mut LayoutTree,
    visual_meta: &[NodeVisualMeta],
    viewport: Rect,
    scrolled_base: &[Rect],
    sticky_displacements: &[VisualDisplacement],
) {
    let node_count = tree.nodes.len();
    let root_index = tree.root.index();
    if node_count == 0 || root_index >= node_count {
        return;
    }

    let viewport_origin = Point::new(viewport.x, viewport.y);
    let viewport_clip = ConvexPolygon::from_rect(viewport);
    let mut pending = vec![(
        root_index,
        Affine2D::IDENTITY,
        viewport_origin,
        viewport_clip.clone(),
    )];
    while let Some((index, parent_affine, parent_scrolled_origin, inherited_clip)) = pending.pop() {
        if index >= node_count {
            continue;
        }
        let Some(meta) = visual_meta.get(index) else {
            continue;
        };
        let node = &tree.nodes[index];
        let scrolled = scrolled_base.get(index).copied().unwrap_or(node.border_box);
        let viewport_isolated =
            node.position == Position::Fixed && meta.nearest_transform_block.is_none();
        let parent_affine = if viewport_isolated {
            Affine2D::IDENTITY
        } else {
            parent_affine
        };
        let parent_scrolled_origin = if viewport_isolated {
            viewport_origin
        } else {
            parent_scrolled_origin
        };
        let effective_clip = if viewport_isolated {
            viewport_clip.clone()
        } else {
            inherited_clip
        };
        let sticky = sticky_displacements.get(index).copied().unwrap_or_default();
        let displacement = if viewport_isolated {
            Point::new(0.0, 0.0)
        } else {
            Point::new(
                clamped_coordinate(f64::from(node.relative_offset.x) + sticky.x),
                clamped_coordinate(f64::from(node.relative_offset.y) + sticky.y),
            )
        };
        let base_translation = Point::new(
            clamped_coordinate(
                f64::from(scrolled.x) - f64::from(parent_scrolled_origin.x)
                    + f64::from(displacement.x),
            ),
            clamped_coordinate(
                f64::from(scrolled.y) - f64::from(parent_scrolled_origin.y)
                    + f64::from(displacement.y),
            ),
        );
        let own_affine = own_visual_affine(
            meta.transform,
            node.transform_origin,
            node.local_border_box.width,
            node.local_border_box.height,
        );
        let candidate_affine = parent_affine
            .after(Affine2D::translation(
                base_translation.x,
                base_translation.y,
            ))
            .after(own_affine);
        let local_border_box = node.local_border_box;
        let local_content_box = clamped_content_box(local_border_box, meta.padding);
        let (local_to_final, border_polygon, content_polygon) =
            map_local_geometry(local_border_box, local_content_box, candidate_affine);
        let border_box = border_polygon.bounds();
        let content_box = content_polygon.bounds();
        let clip_polygon = effective_clip.clone();
        let clip_rect = clip_polygon.bounds();

        let node = &mut tree.nodes[index];
        node.local_border_box = local_border_box;
        node.local_content_box = local_content_box;
        node.local_to_final = local_to_final;
        node.border_polygon = border_polygon;
        node.content_polygon = content_polygon;
        node.clip_polygon = clip_polygon;
        node.border_box = border_box;
        node.content_box = content_box;
        node.clip_rect = clip_rect;
        node.visible = node_is_visibly_intersecting(node);
        let child_clip = clip_node_to_local_axis(
            &effective_clip,
            node,
            Axis::Width,
            meta.overflow_x,
            meta.overflow_clip_margin,
        );
        let child_clip = clip_node_to_local_axis(
            &child_clip,
            node,
            Axis::Height,
            meta.overflow_y,
            meta.overflow_clip_margin,
        );
        let child_scrolled_origin = Point::new(scrolled.x, scrolled.y);
        for child in node.children.iter().rev() {
            pending.push((
                child.index(),
                local_to_final,
                child_scrolled_origin,
                child_clip.clone(),
            ));
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum StackingTask {
    EmitNode(usize),
    EmitContext(usize),
}

fn apply_stacking_order(tree: &mut LayoutTree) {
    let count = tree.nodes.len();
    let root_index = tree.root.index();
    if count == 0 || root_index >= count {
        return;
    }

    let mut preorder = Vec::with_capacity(count);
    let mut preorder_rank = vec![usize::MAX; count];
    let mut pending = vec![root_index];
    while let Some(index) = pending.pop() {
        if index >= count || preorder_rank[index] != usize::MAX {
            continue;
        }
        preorder_rank[index] = preorder.len();
        preorder.push(index);
        for child in tree.nodes[index].children.iter().rev() {
            let child_index = child.index();
            if child_index < count && preorder_rank[child_index] == usize::MAX {
                pending.push(child_index);
            }
        }
    }
    for (index, rank) in preorder_rank.iter_mut().enumerate() {
        if *rank == usize::MAX {
            *rank = preorder.len();
            preorder.push(index);
        }
    }

    let mut emitted = vec![false; count];
    let mut output = Vec::with_capacity(count);
    let mut tasks = vec![StackingTask::EmitContext(root_index)];
    while let Some(task) = tasks.pop() {
        match task {
            StackingTask::EmitNode(index) => {
                if !emitted[index] {
                    emitted[index] = true;
                    output.push(index);
                }
            }
            StackingTask::EmitContext(context_index) => {
                if emitted[context_index] {
                    continue;
                }
                emitted[context_index] = true;
                output.push(context_index);

                let mut negative = Vec::new();
                let mut normal = Vec::new();
                let mut positive = Vec::new();
                let mut descendants = Vec::new();
                for child in tree.nodes[context_index].children.iter().rev() {
                    descendants.push(child.index());
                }

                while let Some(index) = descendants.pop() {
                    let node = &tree.nodes[index];
                    if node.stacking_context && index != context_index {
                        match node.z_index {
                            ZIndex::Auto => {
                                normal.push((preorder_rank[index], index, true));
                            }
                            ZIndex::Integer(value) if value < 0 => {
                                negative.push((value, preorder_rank[index], index));
                            }
                            ZIndex::Integer(0) => {
                                normal.push((preorder_rank[index], index, true));
                            }
                            ZIndex::Integer(value) => {
                                positive.push((value, preorder_rank[index], index));
                            }
                        }
                        continue;
                    }
                    normal.push((preorder_rank[index], index, false));
                    for child in node.children.iter().rev() {
                        descendants.push(child.index());
                    }
                }

                negative.sort_by_key(|(value, rank, _)| (*value, *rank));
                normal.sort_by_key(|(rank, _, _)| *rank);
                positive.sort_by_key(|(value, rank, _)| (*value, *rank));

                let mut sequence =
                    Vec::with_capacity(negative.len() + normal.len() + positive.len());
                for (_, _, index) in negative {
                    sequence.push(StackingTask::EmitContext(index));
                }
                for (_, index, is_context) in normal {
                    if is_context {
                        sequence.push(StackingTask::EmitContext(index));
                    } else {
                        sequence.push(StackingTask::EmitNode(index));
                    }
                }
                for (_, _, index) in positive {
                    sequence.push(StackingTask::EmitContext(index));
                }
                for task in sequence.into_iter().rev() {
                    tasks.push(task);
                }
            }
        }
    }

    for index in preorder {
        if !emitted[index] {
            emitted[index] = true;
            output.push(index);
        }
    }
    for (order, index) in output.into_iter().enumerate() {
        tree.nodes[index].stacking_order = u32::try_from(order).unwrap_or(u32::MAX);
    }
}

struct LayoutBuilder<'a> {
    sheet: &'a StyleSheet,
    nodes: Vec<LayoutNode>,
    visual_meta: Vec<NodeVisualMeta>,
}

struct TraversalContext<'a, 'b> {
    parent: Option<LayoutNodeId>,
    source_path: Vec<usize>,
    ancestors: &'a [AncestorQuery<'b>],
    ancestor_clip: ClipAxes,
    absolute_containing_block: Rect,
    nearest_transform_block: Option<Rect>,
    viewport_rect: Rect,
    containing_width: f32,
    containing_height: f32,
}

struct AppendNodeContext<'a> {
    parent: Option<LayoutNodeId>,
    source_path: Vec<usize>,
    style: &'a Style,
    norm: &'a NormalizedStyle,
    clip_rect: Rect,
    relative_offset: Point,
    nearest_transform_block: Option<Rect>,
}

impl LayoutBuilder<'_> {
    fn append_node<M>(
        &mut self,
        node: &ViewNode<M>,
        border_box: Rect,
        context: AppendNodeContext<'_>,
    ) -> LayoutNodeId {
        let AppendNodeContext {
            parent,
            source_path,
            style,
            norm,
            clip_rect,
            relative_offset,
            nearest_transform_block,
        } = context;
        let id = LayoutNodeId(u32::try_from(self.nodes.len()).unwrap_or(u32::MAX));
        let stacking_order = u32::try_from(self.nodes.len()).unwrap_or(u32::MAX);
        let transform_origin =
            resolve_transform_origin(norm.transform_origin, border_box.width, border_box.height);
        let local_border_box = Rect::new(0.0, 0.0, border_box.width, border_box.height);
        let local_content_box = clamped_content_box(local_border_box, norm.padding);
        let content_box = clamped_content_box(border_box, norm.padding);
        let local_to_final = Affine2D::translation(border_box.x, border_box.y);
        let border_polygon = ConvexPolygon::from_rect(local_border_box).transformed(local_to_final);
        let content_polygon =
            ConvexPolygon::from_rect(local_content_box).transformed(local_to_final);
        let clip_polygon = ConvexPolygon::from_rect(clip_rect);
        let paint = LayoutPaint {
            background_color: style.background_color,
            border_color: style.border_color,
            border_width: normalized_length(style.border_width),
            border_radius: normalized_length(style.border_radius),
        };
        let visible = border_box.width > 0.0
            && border_box.height > 0.0
            && border_box.intersects(clip_rect)
            && content_box.width >= 0.0
            && content_box.height >= 0.0;
        let z_index = norm.z_index;
        let stacking_context =
            parent.is_none() || matches!(z_index, ZIndex::Integer(_)) || norm.has_transform;
        let (translate, scale, rotate, skew_x_degrees, skew_y_degrees) = legacy_transform_fields(
            norm.transform_source,
            local_border_box.width,
            local_border_box.height,
        );
        self.nodes.push(LayoutNode {
            id,
            parent,
            children: Vec::new(),
            tag: node.tag,
            source_id: node.id.clone(),
            source_path,
            position: norm.position,
            overflow: norm.overflow(),
            overflow_x: norm.overflow_x,
            overflow_y: norm.overflow_y,
            overflow_clip_margin: norm.overflow_clip_margin,
            relative_offset,
            translate,
            scale,
            rotate,
            skew_x_degrees,
            skew_y_degrees,
            transform_list: norm.transform,
            transform_origin,
            local_border_box,
            local_content_box,
            local_to_final,
            border_polygon,
            content_polygon,
            clip_polygon,
            border_box,
            content_box,
            clip_rect,
            visible,
            stacking_order,
            z_index,
            stacking_context,
            paint,
        });
        self.visual_meta.push(NodeVisualMeta {
            padding: norm.padding,
            overflow_x: norm.overflow_x,
            overflow_y: norm.overflow_y,
            overflow_clip_margin: norm.overflow_clip_margin,
            transform: norm.transform_source,
            position: norm.position,
            top: norm.top,
            right: norm.right,
            bottom: norm.bottom,
            left: norm.left,
            nearest_transform_block,
        });
        id
    }

    fn build_node<M>(
        &mut self,
        node: &ViewNode<M>,
        border_box: Rect,
        style: &Style,
        traversal: TraversalContext<'_, '_>,
    ) -> LayoutNodeId {
        let TraversalContext {
            parent,
            source_path,
            ancestors,
            ancestor_clip,
            absolute_containing_block,
            nearest_transform_block,
            viewport_rect,
            containing_width,
            containing_height,
        } = traversal;
        let norm = NormalizedStyle::from_style(style);
        let clip_rect = ancestor_clip.to_rect();
        let relative_offset = norm.relative_offset(containing_width, containing_height);
        let id = self.append_node(
            node,
            border_box,
            AppendNodeContext {
                parent,
                source_path: source_path.clone(),
                style,
                norm: &norm,
                clip_rect,
                relative_offset,
                nearest_transform_block,
            },
        );
        if node.children.is_empty() {
            return id;
        }

        let content = self.nodes[id.index()].content_box;
        let next_absolute_containing_block = descendant_absolute_containing_block(
            norm.position,
            norm.has_transform,
            content,
            absolute_containing_block,
        );
        let next_nearest_transform_block = if norm.has_transform {
            Some(normalize_containing_block(content))
        } else {
            nearest_transform_block
        };
        let child_ancestor_clip = ancestor_clip.clipped_by(
            border_box,
            norm.overflow_x,
            norm.overflow_y,
            norm.overflow_clip_margin,
        );
        let physical_row_gap = f64::from(resolve_effective_gap(
            norm.row_gap,
            norm.gap,
            Some(content.height),
        ));
        let physical_column_gap = f64::from(resolve_effective_gap(
            norm.column_gap,
            norm.gap,
            Some(content.width),
        ));
        let (main_gap, cross_gap) = match norm.direction(node.tag) {
            FlexDirection::Row => (physical_column_gap, physical_row_gap),
            FlexDirection::Column => (physical_row_gap, physical_column_gap),
        };
        let containing_size = |axis: Axis| {
            Some(match axis {
                Axis::Width => content.width,
                Axis::Height => content.height,
            })
        };
        let direction = norm.direction(node.tag);
        let main_axis = match direction {
            FlexDirection::Row => Axis::Width,
            FlexDirection::Column => Axis::Height,
        };
        let cross_axis = main_axis.cross();
        let (content_main_start, content_main_size, content_cross_start, content_cross_size) =
            match direction {
                FlexDirection::Row => (
                    f64::from(content.x),
                    f64::from(content.width),
                    f64::from(content.y),
                    f64::from(content.height),
                ),
                FlexDirection::Column => (
                    f64::from(content.y),
                    f64::from(content.height),
                    f64::from(content.x),
                    f64::from(content.width),
                ),
            };
        let classes: Vec<&str> = node.classes.iter().map(String::as_str).collect();
        let mut child_ancestors = ancestors.to_vec();
        child_ancestors.push(AncestorQuery {
            tag: node.tag,
            id: node.id.as_deref(),
            classes: &classes,
        });

        let child_count = node.children.len();
        let mut resolved_children = Vec::with_capacity(child_count);
        for child in &node.children {
            let child_style = resolve_style(child, self.sheet, &child_ancestors);
            let child_norm = NormalizedStyle::from_style(&child_style);
            resolved_children.push((child, child_style, child_norm));
        }
        let mut normal_indices = Vec::with_capacity(child_count);
        let mut absolute_indices = Vec::new();
        let mut fixed_indices = Vec::new();
        for (index, (_, _, child_norm)) in resolved_children.iter().enumerate() {
            match child_norm.position {
                Position::Absolute => absolute_indices.push(index),
                Position::Fixed => fixed_indices.push(index),
                Position::Static | Position::Relative | Position::Sticky => {
                    normal_indices.push(index)
                }
            }
        }

        let mut flex_items = Vec::with_capacity(normal_indices.len());
        let mut outer_main = Vec::with_capacity(normal_indices.len());
        let mut hypothetical_cross = Vec::with_capacity(normal_indices.len());
        let mut outer_cross = Vec::with_capacity(normal_indices.len());
        for &source_index in &normal_indices {
            let (child, child_style, child_norm) = &resolved_children[source_index];
            let child_norm = *child_norm;
            let main_border = match child_norm.flex_basis {
                FlexBasis::Px(value) => child_norm.constrain(
                    main_axis,
                    normalize_length(value),
                    containing_size(main_axis),
                ),
                FlexBasis::Auto => match child_norm.size(main_axis) {
                    Some(_) => {
                        child_norm.resolve_border_size(main_axis, 0.0, containing_size(main_axis))
                    }
                    None => child_norm.resolve_border_size(
                        main_axis,
                        intrinsic_size(child, child_style, self.sheet, &child_ancestors, main_axis),
                        containing_size(main_axis),
                    ),
                },
            };
            flex_items.push(FlexItem {
                initial_main: main_border,
                margin: child_norm.margin,
                grow: child_norm.flex_grow,
                shrink: child_norm.flex_shrink,
                min_main: resolve_min_length(child_norm.min(main_axis), containing_size(main_axis))
                    .unwrap_or(0.0),
                max_main: resolve_max_length(child_norm.max(main_axis), containing_size(main_axis)),
            });
            let margin = f64::from(child_norm.margin);
            outer_main.push(f64::from(clamped_extent(
                f64::from(main_border) + 2.0 * margin,
            )));
            let cross_border = match child_norm.size(cross_axis) {
                Some(_) => {
                    child_norm.resolve_border_size(cross_axis, 0.0, containing_size(cross_axis))
                }
                None => child_norm.resolve_border_size(
                    cross_axis,
                    intrinsic_size(child, child_style, self.sheet, &child_ancestors, cross_axis),
                    containing_size(cross_axis),
                ),
            };
            hypothetical_cross.push(cross_border);
            outer_cross.push(f64::from(clamped_extent(
                f64::from(cross_border) + 2.0 * margin,
            )));
        }

        let mut positioning_order: Vec<usize> = (0..normal_indices.len()).collect();
        positioning_order
            .sort_by_key(|&index| (resolved_children[normal_indices[index]].2.order, index));
        let lines = build_flex_lines(
            &positioning_order,
            &outer_main,
            content_main_size,
            main_gap,
            norm.flex_wrap,
        );
        let initial_line_cross: Vec<f64> = lines
            .iter()
            .map(|line| {
                line.iter()
                    .map(|&index| outer_cross[index])
                    .fold(0.0_f64, f64::max)
            })
            .collect();
        let (final_line_cross, cross_start_offset, cross_extra_between) = match norm.flex_wrap {
            FlexWrap::Nowrap => {
                let mut sizes = vec![0.0_f64; lines.len()];
                if let Some(first) = sizes.first_mut() {
                    *first = content_cross_size;
                }
                (sizes, 0.0, 0.0)
            }
            FlexWrap::Wrap | FlexWrap::WrapReverse => {
                let line_count = lines.len();
                let used_cross: f64 = initial_line_cross.iter().sum();
                let cross_gap_total = if line_count > 1 {
                    cross_gap * (line_count - 1) as f64
                } else {
                    0.0
                };
                let free_cross = content_cross_size - used_cross - cross_gap_total;
                let (start_offset, extra_between) =
                    align_content_offsets(norm.align_content, free_cross, line_count);
                let final_cross = if norm.align_content == AlignContent::Stretch
                    && free_cross > 0.0
                    && line_count > 0
                {
                    let extra = free_cross / line_count as f64;
                    initial_line_cross
                        .iter()
                        .map(|size| *size + extra)
                        .collect()
                } else {
                    initial_line_cross
                };
                (final_cross, start_offset, extra_between)
            }
        };

        let mut child_layouts = Vec::with_capacity(child_count);
        let mut flow_start = cross_start_offset;
        for (line_index, line) in lines.iter().enumerate() {
            let line_items: Vec<FlexItem> = line
                .iter()
                .map(|&normal_position| flex_items[normal_position])
                .collect();
            let solution = resolve_flex_main(&line_items, content_main_size, main_gap);
            let (start_offset, extra_between) =
                justify_offsets(norm.justify_content, solution.free, line.len());
            let final_cross = final_line_cross[line_index];
            let line_start = match norm.flex_wrap {
                FlexWrap::Nowrap | FlexWrap::Wrap => content_cross_start + flow_start,
                FlexWrap::WrapReverse => {
                    content_cross_start + content_cross_size - flow_start - final_cross
                }
            };
            let mut cursor_main = content_main_start + start_offset;
            for (line_position, &normal_position) in line.iter().enumerate() {
                let source_index = normal_indices[normal_position];
                let main_border = solution.sizes[line_position];
                let child_norm = resolved_children[source_index].2;
                let effective_align = match child_norm.align_self {
                    AlignSelf::Auto => norm.align_items,
                    AlignSelf::Stretch => AlignItems::Stretch,
                    AlignSelf::FlexStart => AlignItems::FlexStart,
                    AlignSelf::FlexEnd => AlignItems::FlexEnd,
                    AlignSelf::Center => AlignItems::Center,
                };
                let margin = f64::from(child_norm.margin);
                let cross_border = match child_norm.size(cross_axis) {
                    Some(_) => {
                        child_norm.resolve_border_size(cross_axis, 0.0, containing_size(cross_axis))
                    }
                    None if effective_align == AlignItems::Stretch => child_norm.constrain(
                        cross_axis,
                        clamped_extent((final_cross - 2.0 * margin).max(0.0)),
                        containing_size(cross_axis),
                    ),
                    None => hypothetical_cross[normal_position],
                };
                let outer_cross_actual =
                    f64::from(clamped_extent(f64::from(cross_border) + 2.0 * margin));
                let in_line_offset = match effective_align {
                    AlignItems::Stretch | AlignItems::FlexStart => 0.0,
                    AlignItems::FlexEnd => final_cross - outer_cross_actual,
                    AlignItems::Center => (final_cross - outer_cross_actual) * 0.5,
                };
                let outer_cross_start = match norm.flex_wrap {
                    FlexWrap::Nowrap | FlexWrap::Wrap => line_start + in_line_offset,
                    FlexWrap::WrapReverse => {
                        line_start + final_cross - in_line_offset - outer_cross_actual
                    }
                };
                let border_main = clamped_coordinate(cursor_main + margin);
                let border_cross = clamped_coordinate(outer_cross_start + margin);
                let child_rect = match direction {
                    FlexDirection::Row => {
                        Rect::new(border_main, border_cross, main_border, cross_border)
                    }
                    FlexDirection::Column => {
                        Rect::new(border_cross, border_main, cross_border, main_border)
                    }
                };
                child_layouts.push((source_index, child_rect));
                cursor_main =
                    clamped_coordinate(cursor_main + f64::from(main_border) + 2.0 * margin) as f64;
                if line_position + 1 < line.len() {
                    cursor_main = clamped_coordinate(cursor_main + main_gap + extra_between) as f64;
                }
            }
            if line_index + 1 < lines.len() {
                flow_start += final_cross + cross_gap + cross_extra_between;
            }
        }

        let containing_block = normalize_containing_block(next_absolute_containing_block);
        for &source_index in &absolute_indices {
            let (child, child_style, child_norm) = &resolved_children[source_index];
            let horizontal = resolve_absolute_axis(
                containing_block.x,
                containing_block.width,
                child_norm.left,
                child_norm.right,
                child_norm.width,
                intrinsic_size(
                    child,
                    child_style,
                    self.sheet,
                    &child_ancestors,
                    Axis::Width,
                ),
                child_norm.margin,
                child_norm.padding,
                child_norm.box_sizing,
                child_norm.min(Axis::Width),
                child_norm.max(Axis::Width),
            );
            let vertical = resolve_absolute_axis(
                containing_block.y,
                containing_block.height,
                child_norm.top,
                child_norm.bottom,
                child_norm.height,
                intrinsic_size(
                    child,
                    child_style,
                    self.sheet,
                    &child_ancestors,
                    Axis::Height,
                ),
                child_norm.margin,
                child_norm.padding,
                child_norm.box_sizing,
                child_norm.min(Axis::Height),
                child_norm.max(Axis::Height),
            );
            child_layouts.push((
                source_index,
                Rect::new(
                    horizontal.origin,
                    vertical.origin,
                    horizontal.size,
                    vertical.size,
                ),
            ));
        }

        let fixed_containing_block =
            normalize_containing_block(next_nearest_transform_block.unwrap_or(viewport_rect));
        for &source_index in &fixed_indices {
            let (child, child_style, child_norm) = &resolved_children[source_index];
            let horizontal = resolve_absolute_axis(
                fixed_containing_block.x,
                fixed_containing_block.width,
                child_norm.left,
                child_norm.right,
                child_norm.width,
                intrinsic_size(
                    child,
                    child_style,
                    self.sheet,
                    &child_ancestors,
                    Axis::Width,
                ),
                child_norm.margin,
                child_norm.padding,
                child_norm.box_sizing,
                child_norm.min(Axis::Width),
                child_norm.max(Axis::Width),
            );
            let vertical = resolve_absolute_axis(
                fixed_containing_block.y,
                fixed_containing_block.height,
                child_norm.top,
                child_norm.bottom,
                child_norm.height,
                intrinsic_size(
                    child,
                    child_style,
                    self.sheet,
                    &child_ancestors,
                    Axis::Height,
                ),
                child_norm.margin,
                child_norm.padding,
                child_norm.box_sizing,
                child_norm.min(Axis::Height),
                child_norm.max(Axis::Height),
            );
            child_layouts.push((
                source_index,
                Rect::new(
                    horizontal.origin,
                    vertical.origin,
                    horizontal.size,
                    vertical.size,
                ),
            ));
        }

        child_layouts.sort_by_key(|(source_index, _)| *source_index);
        let mut child_ids = Vec::with_capacity(child_count);
        for (index, ((child, child_style, _), (_, child_rect))) in
            resolved_children.into_iter().zip(child_layouts).enumerate()
        {
            let mut child_path = source_path.clone();
            child_path.push(index);
            let child_id = self.build_node(
                child,
                child_rect,
                &child_style,
                TraversalContext {
                    parent: Some(id),
                    source_path: child_path,
                    ancestors: &child_ancestors,
                    ancestor_clip: child_ancestor_clip,
                    absolute_containing_block: next_absolute_containing_block,
                    nearest_transform_block: next_nearest_transform_block,
                    viewport_rect,
                    containing_width: content.width,
                    containing_height: content.height,
                },
            );
            child_ids.push(child_id);
        }
        self.nodes[id.index()].children = child_ids;
        id
    }
}

#[must_use]
pub fn build_display_list<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
) -> DisplayList {
    compute_layout(root, sheet, target).display_list()
}

fn intrinsic_size<M>(
    node: &ViewNode<M>,
    style: &Style,
    sheet: &StyleSheet,
    ancestors: &[AncestorQuery<'_>],
    axis: Axis,
) -> f32 {
    let norm = NormalizedStyle::from_style(style);
    if norm.size(axis).is_some() {
        return norm.resolve_border_size(axis, 0.0, None);
    }
    let padding_total = clamped_add(norm.padding, norm.padding);

    let classes: Vec<&str> = node.classes.iter().map(String::as_str).collect();
    let mut child_ancestors = ancestors.to_vec();
    child_ancestors.push(AncestorQuery {
        tag: node.tag,
        id: node.id.as_deref(),
        classes: &classes,
    });
    let gap = match axis {
        Axis::Width => resolve_effective_gap(norm.column_gap, norm.gap, None),
        Axis::Height => resolve_effective_gap(norm.row_gap, norm.gap, None),
    };
    let direction = norm.direction(node.tag);
    let main_axis = match direction {
        FlexDirection::Row => Axis::Width,
        FlexDirection::Column => Axis::Height,
    };
    let is_main = axis == main_axis;
    let mut flow_children = Vec::new();
    for child in &node.children {
        let child_style = resolve_style(child, sheet, &child_ancestors);
        let child_norm = NormalizedStyle::from_style(&child_style);
        if matches!(child_norm.position, Position::Absolute | Position::Fixed) {
            continue;
        }
        flow_children.push((child, child_style, child_norm));
    }
    if flow_children.is_empty() {
        return norm.constrain(axis, padding_total, None);
    }
    let gaps_total = if is_main {
        clamped_mul(gap, flow_children.len().saturating_sub(1))
    } else {
        0.0
    };

    let mut content_size = 0.0_f32;
    for (child, child_style, child_norm) in flow_children {
        let border = if is_main {
            match child_norm.flex_basis {
                FlexBasis::Px(value) => child_norm.constrain(axis, normalize_length(value), None),
                FlexBasis::Auto => match child_norm.size(axis) {
                    Some(_) => child_norm.resolve_border_size(axis, 0.0, None),
                    None => child_norm.constrain(
                        axis,
                        intrinsic_size(child, &child_style, sheet, &child_ancestors, axis),
                        None,
                    ),
                },
            }
        } else {
            match child_norm.size(axis) {
                Some(_) => child_norm.resolve_border_size(axis, 0.0, None),
                None => child_norm.constrain(
                    axis,
                    intrinsic_size(child, &child_style, sheet, &child_ancestors, axis),
                    None,
                ),
            }
        };
        let contribution = clamped_add(border, clamped_add(child_norm.margin, child_norm.margin));
        content_size = if is_main {
            clamped_add(content_size, contribution)
        } else {
            content_size.max(contribution)
        };
    }
    let total = clamped_add(padding_total, clamped_add(content_size, gaps_total));
    norm.constrain(axis, total, None)
}

fn resolve_style<M>(
    node: &ViewNode<M>,
    sheet: &StyleSheet,
    ancestors: &[AncestorQuery<'_>],
) -> Style {
    let classes: Vec<&str> = node.classes.iter().map(String::as_str).collect();
    sheet.resolve(&StyleQuery {
        tag: node.tag,
        id: node.id.as_deref(),
        classes: &classes,
        ancestors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_node(
        id: u32,
        parent: Option<LayoutNodeId>,
        border_box: Rect,
        stacking_order: u32,
        visible: bool,
    ) -> LayoutNode {
        let local_border_box = Rect::new(0.0, 0.0, border_box.width, border_box.height);
        let local_to_final = Affine2D::translation(border_box.x, border_box.y);
        let border_polygon = ConvexPolygon::from_rect(local_border_box).transformed(local_to_final);
        let content_polygon =
            ConvexPolygon::from_rect(local_border_box).transformed(local_to_final);
        LayoutNode {
            id: LayoutNodeId(id),
            parent,
            children: Vec::new(),
            tag: Tag::Panel,
            source_id: None,
            source_path: Vec::new(),
            position: Position::Static,
            overflow: Overflow::Visible,
            overflow_x: Overflow::Visible,
            overflow_y: Overflow::Visible,
            overflow_clip_margin: 0.0,
            relative_offset: Point::new(0.0, 0.0),
            translate: Point::new(0.0, 0.0),
            scale: Point::new(1.0, 1.0),
            rotate: 0.0,
            skew_x_degrees: 0.0,
            skew_y_degrees: 0.0,
            transform_list: None,
            transform_origin: Point::new(border_box.width / 2.0, border_box.height / 2.0),
            local_border_box,
            local_content_box: local_border_box,
            local_to_final,
            border_polygon,
            content_polygon,
            clip_polygon: ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 100.0, 100.0)),
            border_box,
            content_box: border_box,
            clip_rect: Rect::new(0.0, 0.0, 100.0, 100.0),
            visible,
            stacking_order,
            z_index: ZIndex::Auto,
            stacking_context: parent.is_none(),
            paint: LayoutPaint::default(),
        }
    }

    fn synthetic_tree() -> LayoutTree {
        let root_id = LayoutNodeId(0);
        let first_id = LayoutNodeId(1);
        let second_id = LayoutNodeId(2);
        let mut root = synthetic_node(0, None, Rect::new(0.0, 0.0, 100.0, 100.0), 0, true);
        root.children = vec![first_id, second_id];
        LayoutTree {
            target: RenderTarget::new(100, 100),
            root: root_id,
            nodes: vec![
                root,
                synthetic_node(1, Some(root_id), Rect::new(0.0, 0.0, 50.0, 50.0), 1, true),
                synthetic_node(2, Some(root_id), Rect::new(20.0, 20.0, 50.0, 50.0), 2, true),
            ],
            applied_scroll_offsets: BTreeMap::new(),
            fixed_viewport_isolated: vec![false; 3],
        }
    }

    #[test]
    fn hit_test_prefers_later_overlapping_sibling() {
        let tree = synthetic_tree();
        assert_eq!(tree.hit_test(Point::new(25.0, 25.0)), Some(LayoutNodeId(2)));
        assert_eq!(tree.hit_test(Point::new(5.0, 5.0)), Some(LayoutNodeId(1)));
        assert_eq!(tree.hit_test(Point::new(99.9, 99.9)), Some(LayoutNodeId(0)));
    }

    #[test]
    fn hit_test_skips_invisible_layer_and_keeps_transparent_node_hittable() {
        let mut tree = synthetic_tree();
        tree.nodes[2].visible = false;
        assert_eq!(tree.hit_test(Point::new(25.0, 25.0)), Some(LayoutNodeId(1)));
        tree.nodes[1].visible = false;
        assert_eq!(tree.hit_test(Point::new(5.0, 5.0)), Some(LayoutNodeId(0)));
    }

    #[test]
    fn descendant_containing_block_tracks_positioned_content_boxes() {
        let inherited = Rect::new(0.0, 0.0, 320.0, 200.0);
        let content = Rect::new(40.0, 30.0, 200.0, 100.0);

        assert_eq!(
            descendant_absolute_containing_block(Position::Static, false, content, inherited),
            inherited
        );
        assert_eq!(
            descendant_absolute_containing_block(Position::Relative, true, content, inherited),
            content
        );
        assert_eq!(
            descendant_absolute_containing_block(Position::Absolute, true, content, inherited),
            content
        );
        assert_eq!(
            descendant_absolute_containing_block(Position::Static, true, content, inherited),
            content
        );
    }

    #[test]
    fn non_finite_insets_normalize_to_specified_zero() {
        let inset = normalize_inset(Some(Inset::Px(f32::NAN)));
        assert!(inset_is_specified(inset));
        assert_eq!(resolve_inset_distance(inset, 200.0), Some(0.0));

        let percent = normalize_inset(Some(Inset::Percent(f32::INFINITY)));
        assert!(inset_is_specified(percent));
        assert_eq!(resolve_inset_distance(percent, 200.0), Some(0.0));
    }

    #[test]
    fn clip_interval_expansion_extends_positive_intervals() {
        let expanded = ClipInterval {
            start: 20.0,
            end: 80.0,
        }
        .expanded_by(12.5);
        assert_eq!(
            expanded,
            ClipInterval {
                start: 7.5,
                end: 92.5
            }
        );
    }

    #[test]
    fn clip_interval_expansion_ignores_zero_negative_and_non_finite_margins() {
        let original = ClipInterval {
            start: 20.0,
            end: 80.0,
        };
        for margin in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(original.expanded_by(margin), original);
        }
    }

    #[test]
    fn clip_interval_expansion_preserves_empty_intervals() {
        assert_eq!(
            ClipInterval::empty().expanded_by(12.0),
            ClipInterval::empty()
        );
        assert_eq!(
            ClipInterval {
                start: 20.0,
                end: 20.0
            }
            .expanded_by(12.0),
            ClipInterval {
                start: 20.0,
                end: 20.0
            }
        );
    }

    #[test]
    fn resolve_absolute_axis_handles_stretch_origin_and_box_constraints() {
        let stretch = resolve_absolute_axis(
            10.0,
            200.0,
            Some(Inset::Px(10.0)),
            Some(Inset::Px(20.0)),
            None,
            0.0,
            5.0,
            9.0,
            BoxSizing::ContentBox,
            None,
            None,
        );
        assert_eq!(stretch.origin, 25.0);
        assert_eq!(stretch.size, 160.0);

        let constrained = resolve_absolute_axis(
            10.0,
            200.0,
            Some(Inset::Px(10.0)),
            Some(Inset::Px(20.0)),
            None,
            0.0,
            5.0,
            0.0,
            BoxSizing::BorderBox,
            Some(Length::Px(170.0)),
            None,
        );
        assert_eq!(constrained.size, 170.0);

        let explicit_start = resolve_absolute_axis(
            10.0,
            200.0,
            Some(Inset::Px(12.0)),
            Some(Inset::Px(30.0)),
            Some(Length::Px(50.0)),
            0.0,
            0.0,
            0.0,
            BoxSizing::BorderBox,
            None,
            None,
        );
        assert_eq!(explicit_start.origin, 22.0);
        assert_eq!(explicit_start.size, 50.0);

        let explicit_content = resolve_absolute_axis(
            10.0,
            200.0,
            Some(Inset::Px(12.0)),
            Some(Inset::Px(30.0)),
            Some(Length::Px(50.0)),
            0.0,
            0.0,
            5.0,
            BoxSizing::ContentBox,
            None,
            None,
        );
        assert_eq!(explicit_content.size, 60.0);

        let end_only = resolve_absolute_axis(
            10.0,
            200.0,
            None,
            Some(Inset::Px(20.0)),
            Some(Length::Px(60.0)),
            0.0,
            4.0,
            0.0,
            BoxSizing::BorderBox,
            None,
            None,
        );
        assert_eq!(end_only.origin, 126.0);
        assert_eq!(end_only.size, 60.0);

        let no_sides = resolve_absolute_axis(
            10.0,
            200.0,
            None,
            None,
            Some(Length::Px(30.0)),
            0.0,
            4.0,
            0.0,
            BoxSizing::BorderBox,
            None,
            None,
        );
        assert_eq!(no_sides.origin, 14.0);
        assert_eq!(no_sides.size, 30.0);
    }
}
