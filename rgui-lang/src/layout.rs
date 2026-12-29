use rgui_graphics_core::{Clip, Color, DisplayList, Point, Rect, RenderTarget};

use crate::{AncestorQuery, FlexDirection, Style, StyleQuery, StyleSheet, Tag, ViewNode};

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

fn length_or(value: Option<f32>, fallback: f32) -> f32 {
    value.map_or(fallback, normalize_length)
}

fn clamped_add(left: f32, right: f32) -> f32 {
    let sum = f64::from(left) + f64::from(right);
    sum.clamp(0.0, f64::from(MAX_LAYOUT_EXTENT)) as f32
}

fn clamped_mul(left: f32, count: usize) -> f32 {
    let product = f64::from(left) * count as f64;
    product.clamp(0.0, f64::from(MAX_LAYOUT_EXTENT)) as f32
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

#[derive(Clone, Copy)]
enum Axis {
    Width,
    Height,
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
    let width = root_style
        .width
        .map_or(target.size.width as f32, normalize_length);
    let height = root_style
        .height
        .map_or(target.size.height as f32, normalize_length);
    let viewport = Rect::new(
        0.0,
        0.0,
        target.size.width as f32,
        target.size.height as f32,
    );
    let mut builder = LayoutBuilder {
        sheet,
        viewport,
        nodes: Vec::new(),
    };
    let root_id = builder.build_node(
        root,
        Rect::new(0.0, 0.0, width, height),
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
        let gap = normalized_length(style.gap);
        let direction = style
            .flex_direction
            .unwrap_or_else(|| node.tag.default_flex_direction());
        let classes: Vec<&str> = node.classes.iter().map(String::as_str).collect();
        let mut child_ancestors = ancestors.to_vec();
        child_ancestors.push(AncestorQuery {
            tag: node.tag,
            id: node.id.as_deref(),
            classes: &classes,
        });

        let mut cursor_x = content.x;
        let mut cursor_y = content.y;
        let child_count = node.children.len();
        let mut child_ids = Vec::with_capacity(child_count);
        for (index, child) in node.children.iter().enumerate() {
            let child_style = resolve_style(child, self.sheet, &child_ancestors);
            let child_rect = match direction {
                FlexDirection::Column => {
                    let width = length_or(child_style.width, content.width);
                    let height = child_style.height.map_or_else(
                        || {
                            intrinsic_size(
                                child,
                                &child_style,
                                self.sheet,
                                &child_ancestors,
                                Axis::Height,
                            )
                        },
                        normalize_length,
                    );
                    let rect = Rect::new(cursor_x, cursor_y, width, height);
                    cursor_y = clamped_add(cursor_y, height);
                    rect
                }
                FlexDirection::Row => {
                    let width = child_style.width.map_or_else(
                        || {
                            intrinsic_size(
                                child,
                                &child_style,
                                self.sheet,
                                &child_ancestors,
                                Axis::Width,
                            )
                        },
                        normalize_length,
                    );
                    let height = length_or(child_style.height, content.height);
                    let rect = Rect::new(cursor_x, cursor_y, width, height);
                    cursor_x = clamped_add(cursor_x, width);
                    rect
                }
            };
            if index + 1 < child_count {
                match direction {
                    FlexDirection::Column => cursor_y = clamped_add(cursor_y, gap),
                    FlexDirection::Row => cursor_x = clamped_add(cursor_x, gap),
                }
            }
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
    if let Some(size) = match axis {
        Axis::Width => style.width,
        Axis::Height => style.height,
    } {
        return normalize_length(size);
    }
    let padding = normalized_length(style.padding);
    let padding_total = clamped_add(padding, padding);
    if node.children.is_empty() {
        return padding_total;
    }

    let classes: Vec<&str> = node.classes.iter().map(String::as_str).collect();
    let mut child_ancestors = ancestors.to_vec();
    child_ancestors.push(AncestorQuery {
        tag: node.tag,
        id: node.id.as_deref(),
        classes: &classes,
    });
    let gap = normalized_length(style.gap);
    let gaps_total = clamped_mul(gap, node.children.len().saturating_sub(1));
    let direction = style
        .flex_direction
        .unwrap_or_else(|| node.tag.default_flex_direction());

    let content_size = match (axis, direction) {
        (Axis::Height, FlexDirection::Column) | (Axis::Width, FlexDirection::Row) => node
            .children
            .iter()
            .map(|child| {
                let child_style = resolve_style(child, sheet, &child_ancestors);
                intrinsic_size(child, &child_style, sheet, &child_ancestors, axis)
            })
            .fold(0.0_f32, clamped_add),
        (Axis::Height, FlexDirection::Row) | (Axis::Width, FlexDirection::Column) => node
            .children
            .iter()
            .map(|child| {
                let child_style = resolve_style(child, sheet, &child_ancestors);
                intrinsic_size(child, &child_style, sheet, &child_ancestors, axis)
            })
            .fold(0.0_f32, f32::max),
    };
    clamped_add(padding_total, clamped_add(content_size, gaps_total))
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
