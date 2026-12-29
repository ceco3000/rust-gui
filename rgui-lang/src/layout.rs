use rgui_graphics_core::{Clip, Color, DisplayList, Point, Rect, RenderTarget};

use crate::{
    AlignContent, AlignItems, AlignSelf, AncestorQuery, FlexBasis, FlexDirection, FlexWrap,
    JustifyContent, Style, StyleQuery, StyleSheet, Tag, ViewNode,
};

const MAX_LAYOUT_EXTENT: f32 = f32::MAX / 4.0;

fn normalize_length(value: f32) -> f32 {
    if value.is_finite() && value >= 0.0 {
        value.min(MAX_LAYOUT_EXTENT)
    } else {
        0.0
    }
}

fn normalized_length(value: Option<f32>) -> f32 {
    value.map_or(0.0, normalize_length)
}

fn normalize_max(value: Option<f32>) -> Option<f32> {
    value.map(normalize_length)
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

fn clamp_axis_f64(value: f64, min: f32, max: Option<f32>) -> f64 {
    let min = f64::from(normalize_length(min));
    let max = max.map_or(f64::from(MAX_LAYOUT_EXTENT), |value| {
        f64::from(normalize_length(value)).max(min)
    });
    let value = if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    };
    value.max(min).min(max).min(f64::from(MAX_LAYOUT_EXTENT))
}

fn clamp_axis(value: f32, min: f32, max: Option<f32>) -> f32 {
    clamp_axis_f64(f64::from(value), min, max) as f32
}

fn clamped_extent(value: f64) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, f64::from(MAX_LAYOUT_EXTENT)) as f32
    }
}

fn clamped_coordinate(value: f64) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(-f64::from(MAX_LAYOUT_EXTENT), f64::from(MAX_LAYOUT_EXTENT)) as f32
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
    let border_left = f64::from(border_box.x);
    let border_top = f64::from(border_box.y);
    let border_right = f64::from(border_box.right());
    let border_bottom = f64::from(border_box.bottom());
    let left = (border_left + padding).min(border_right);
    let top = (border_top + padding).min(border_bottom);
    let right = (border_right - padding).max(left);
    let bottom = (border_bottom - padding).max(top);
    Rect::new(
        left as f32,
        top as f32,
        (right - left).max(0.0) as f32,
        (bottom - top).max(0.0) as f32,
    )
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
    gap: f32,
    margin: f32,
    width: Option<f32>,
    height: Option<f32>,
    min: AxisPair<f32>,
    max: AxisPair<Option<f32>>,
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
}

impl NormalizedStyle {
    fn from_style(style: &Style) -> Self {
        Self {
            padding: normalized_length(style.padding),
            gap: normalized_length(style.gap),
            margin: normalized_length(style.margin),
            width: style.width.map(normalize_length),
            height: style.height.map(normalize_length),
            min: AxisPair {
                width: normalized_length(style.min_width),
                height: normalized_length(style.min_height),
            },
            max: AxisPair {
                width: normalize_max(style.max_width),
                height: normalize_max(style.max_height),
            },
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
        }
    }

    fn size(&self, axis: Axis) -> Option<f32> {
        match axis {
            Axis::Width => self.width,
            Axis::Height => self.height,
        }
    }

    fn min(&self, axis: Axis) -> f32 {
        self.min.get(axis)
    }

    fn max(&self, axis: Axis) -> Option<f32> {
        self.max.get(axis)
    }

    fn clamp(&self, axis: Axis, value: f32) -> f32 {
        clamp_axis(value, self.min(axis), self.max(axis))
    }

    fn direction(&self, tag: Tag) -> FlexDirection {
        self.flex_direction
            .unwrap_or_else(|| tag.default_flex_direction())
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
    pub border_box: Rect,
    pub content_box: Rect,
    pub clip_rect: Rect,
    pub visible: bool,
    pub stacking_order: u32,
    paint: LayoutPaint,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutTree {
    target: RenderTarget,
    root: LayoutNodeId,
    nodes: Vec<LayoutNode>,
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
    pub fn display_list(&self) -> DisplayList {
        let mut list = DisplayList::new(self.target, Color::TRANSPARENT);
        let mut ordered: Vec<&LayoutNode> = self.nodes.iter().collect();
        ordered.sort_by_key(|node| node.stacking_order);
        for node in ordered {
            if !node.visible {
                continue;
            }
            let clip = Some(Clip::new(node.clip_rect));
            if let Some(color) = node.paint.background_color {
                list.fill_rect(node.border_box, color, node.paint.border_radius, clip);
            }
            if node.paint.border_width > 0.0 {
                if let Some(color) = node.paint.border_color {
                    list.stroke_rect(
                        node.border_box,
                        color,
                        node.paint.border_width,
                        node.paint.border_radius,
                        clip,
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
            .find(|node| node.clip_rect.contains(point) && node.border_box.contains(point))
            .map(|node| node.id)
    }
}

#[must_use]
pub fn compute_layout<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
) -> LayoutTree {
    let root_style = resolve_style(root, sheet, &[]);
    let root_norm = NormalizedStyle::from_style(&root_style);
    let target_width = target.size.width as f32;
    let target_height = target.size.height as f32;
    let margin = root_norm.margin;
    let width = root_norm.width.map_or_else(
        || {
            let available = clamped_extent(f64::from(target_width) - 2.0 * f64::from(margin));
            root_norm.clamp(Axis::Width, available)
        },
        |value| root_norm.clamp(Axis::Width, value),
    );
    let height = root_norm.height.map_or_else(
        || {
            let available = clamped_extent(f64::from(target_height) - 2.0 * f64::from(margin));
            root_norm.clamp(Axis::Height, available)
        },
        |value| root_norm.clamp(Axis::Height, value),
    );
    let origin = clamped_coordinate(f64::from(margin));
    let viewport = Rect::new(0.0, 0.0, target_width, target_height);
    let mut builder = LayoutBuilder {
        sheet,
        viewport,
        nodes: Vec::new(),
    };
    let root_id = builder.build_node(
        root,
        Rect::new(origin, origin, width, height),
        None,
        Vec::new(),
        &[],
        &root_style,
    );
    LayoutTree {
        target,
        root: root_id,
        nodes: builder.nodes,
    }
}

struct LayoutBuilder<'a> {
    sheet: &'a StyleSheet,
    viewport: Rect,
    nodes: Vec<LayoutNode>,
}

impl LayoutBuilder<'_> {
    fn append_node<M>(
        &mut self,
        node: &ViewNode<M>,
        border_box: Rect,
        parent: Option<LayoutNodeId>,
        source_path: Vec<usize>,
        style: &Style,
    ) -> LayoutNodeId {
        let id = LayoutNodeId(u32::try_from(self.nodes.len()).unwrap_or(u32::MAX));
        let stacking_order = u32::try_from(self.nodes.len()).unwrap_or(u32::MAX);
        let content_box = clamped_content_box(border_box, style.padding.unwrap_or(0.0));
        let paint = LayoutPaint {
            background_color: style.background_color,
            border_color: style.border_color,
            border_width: normalized_length(style.border_width),
            border_radius: normalized_length(style.border_radius),
        };
        let visible = border_box.width > 0.0
            && border_box.height > 0.0
            && border_box.intersects(self.viewport)
            && content_box.width >= 0.0
            && content_box.height >= 0.0;
        self.nodes.push(LayoutNode {
            id,
            parent,
            children: Vec::new(),
            tag: node.tag,
            source_id: node.id.clone(),
            source_path,
            border_box,
            content_box,
            clip_rect: self.viewport,
            visible,
            stacking_order,
            paint,
        });
        id
    }

    fn build_node<M>(
        &mut self,
        node: &ViewNode<M>,
        border_box: Rect,
        parent: Option<LayoutNodeId>,
        source_path: Vec<usize>,
        ancestors: &[AncestorQuery<'_>],
        style: &Style,
    ) -> LayoutNodeId {
        let id = self.append_node(node, border_box, parent, source_path.clone(), style);
        if node.children.is_empty() {
            return id;
        }

        let content = self.nodes[id.index()].content_box;
        let norm = NormalizedStyle::from_style(style);
        let gap = f64::from(norm.gap);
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
        let mut flex_items = Vec::with_capacity(child_count);
        let mut outer_main = Vec::with_capacity(child_count);
        let mut hypothetical_cross = Vec::with_capacity(child_count);
        let mut outer_cross = Vec::with_capacity(child_count);
        for child in &node.children {
            let child_style = resolve_style(child, self.sheet, &child_ancestors);
            let child_norm = NormalizedStyle::from_style(&child_style);
            let main_border = match child_norm.flex_basis {
                FlexBasis::Px(value) => child_norm.clamp(main_axis, value),
                FlexBasis::Auto => match child_norm.size(main_axis) {
                    Some(value) => child_norm.clamp(main_axis, value),
                    None => child_norm.clamp(
                        main_axis,
                        intrinsic_size(
                            child,
                            &child_style,
                            self.sheet,
                            &child_ancestors,
                            main_axis,
                        ),
                    ),
                },
            };
            flex_items.push(FlexItem {
                initial_main: main_border,
                margin: child_norm.margin,
                grow: child_norm.flex_grow,
                shrink: child_norm.flex_shrink,
                min_main: child_norm.min(main_axis),
                max_main: child_norm.max(main_axis),
            });
            let margin = f64::from(child_norm.margin);
            outer_main.push(f64::from(clamped_extent(
                f64::from(main_border) + 2.0 * margin,
            )));
            let cross_border = match child_norm.size(cross_axis) {
                Some(value) => child_norm.clamp(cross_axis, value),
                None => child_norm.clamp(
                    cross_axis,
                    intrinsic_size(
                        child,
                        &child_style,
                        self.sheet,
                        &child_ancestors,
                        cross_axis,
                    ),
                ),
            };
            hypothetical_cross.push(cross_border);
            outer_cross.push(f64::from(clamped_extent(
                f64::from(cross_border) + 2.0 * margin,
            )));
            resolved_children.push((child, child_style, child_norm));
        }

        let mut positioning_order: Vec<usize> = (0..child_count).collect();
        positioning_order.sort_by_key(|&index| (resolved_children[index].2.order, index));
        let lines = build_flex_lines(
            &positioning_order,
            &outer_main,
            content_main_size,
            gap,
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
                    gap * (line_count - 1) as f64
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
                .map(|&source_index| flex_items[source_index])
                .collect();
            let solution = resolve_flex_main(&line_items, content_main_size, gap);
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
            for (line_position, &source_index) in line.iter().enumerate() {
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
                    Some(value) => child_norm.clamp(cross_axis, value),
                    None if effective_align == AlignItems::Stretch => clamp_axis_f64(
                        (final_cross - 2.0 * margin).max(0.0),
                        child_norm.min(cross_axis),
                        child_norm.max(cross_axis),
                    ) as f32,
                    None => hypothetical_cross[source_index],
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
                    cursor_main = clamped_coordinate(cursor_main + gap + extra_between) as f64;
                }
            }
            if line_index + 1 < lines.len() {
                flow_start += final_cross + gap + cross_extra_between;
            }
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
                Some(id),
                child_path,
                &child_ancestors,
                &child_style,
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
    if let Some(size) = norm.size(axis) {
        return norm.clamp(axis, size);
    }
    let padding_total = clamped_add(norm.padding, norm.padding);
    if node.children.is_empty() {
        return norm.clamp(axis, padding_total);
    }

    let classes: Vec<&str> = node.classes.iter().map(String::as_str).collect();
    let mut child_ancestors = ancestors.to_vec();
    child_ancestors.push(AncestorQuery {
        tag: node.tag,
        id: node.id.as_deref(),
        classes: &classes,
    });
    let gaps_total = clamped_mul(norm.gap, node.children.len().saturating_sub(1));
    let direction = norm.direction(node.tag);
    let main_axis = match direction {
        FlexDirection::Row => Axis::Width,
        FlexDirection::Column => Axis::Height,
    };
    let is_main = axis == main_axis;

    let mut content_size = 0.0_f32;
    for child in &node.children {
        let child_style = resolve_style(child, sheet, &child_ancestors);
        let child_norm = NormalizedStyle::from_style(&child_style);
        let border = if is_main {
            match child_norm.flex_basis {
                FlexBasis::Px(value) => child_norm.clamp(axis, value),
                FlexBasis::Auto => match child_norm.size(axis) {
                    Some(value) => child_norm.clamp(axis, value),
                    None => child_norm.clamp(
                        axis,
                        intrinsic_size(child, &child_style, sheet, &child_ancestors, axis),
                    ),
                },
            }
        } else {
            match child_norm.size(axis) {
                Some(value) => child_norm.clamp(axis, value),
                None => child_norm.clamp(
                    axis,
                    intrinsic_size(child, &child_style, sheet, &child_ancestors, axis),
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
    norm.clamp(axis, total)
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
        LayoutNode {
            id: LayoutNodeId(id),
            parent,
            children: Vec::new(),
            tag: Tag::Panel,
            source_id: None,
            source_path: Vec::new(),
            border_box,
            content_box: border_box,
            clip_rect: Rect::new(0.0, 0.0, 100.0, 100.0),
            visible,
            stacking_order,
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
}
