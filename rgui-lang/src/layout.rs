use rgui_graphics_core::{Color, DisplayList, Rect, RenderTarget};

use crate::{AncestorQuery, FlexDirection, Style, StyleQuery, StyleSheet, ViewNode};

#[derive(Clone, Copy)]
enum Axis {
    Width,
    Height,
}

#[must_use]
pub fn build_display_list<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
) -> DisplayList {
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    let root_style = resolve_style(root, sheet, &[]);
    let width = root_style.width.unwrap_or(target.size.width as f32);
    let height = root_style.height.unwrap_or(target.size.height as f32);
    layout_node(
        root,
        sheet,
        Rect::new(0.0, 0.0, width, height),
        &[],
        &mut list,
        &root_style,
    );
    list
}

fn layout_node<M>(
    node: &ViewNode<M>,
    sheet: &StyleSheet,
    rect: Rect,
    ancestors: &[AncestorQuery<'_>],
    list: &mut DisplayList,
    style: &Style,
) {
    if rect.width > 0.0 && rect.height > 0.0 {
        let radius = style.border_radius.unwrap_or(0.0);
        if let Some(color) = style.background_color {
            list.fill_rect(rect, color, radius, None);
        }
        if style.border_width.unwrap_or(0.0) > 0.0 {
            if let Some(color) = style.border_color {
                list.stroke_rect(rect, color, style.border_width.unwrap_or(0.0), radius, None);
            }
        }
    }

    if node.children.is_empty() {
        return;
    }

    let padding = style.padding.unwrap_or(0.0);
    let content = Rect::new(
        rect.x + padding,
        rect.y + padding,
        rect.width - padding * 2.0,
        rect.height - padding * 2.0,
    );
    let gap = style.gap.unwrap_or(0.0);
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
    for (index, child) in node.children.iter().enumerate() {
        let child_style = resolve_style(child, sheet, &child_ancestors);
        let child_rect = match direction {
            FlexDirection::Column => {
                let width = child_style.width.unwrap_or(content.width);
                let height = child_style.height.unwrap_or_else(|| {
                    intrinsic_size(child, &child_style, sheet, &child_ancestors, Axis::Height)
                });
                let rect = Rect::new(cursor_x, cursor_y, width, height);
                cursor_y += height;
                rect
            }
            FlexDirection::Row => {
                let width = child_style.width.unwrap_or_else(|| {
                    intrinsic_size(child, &child_style, sheet, &child_ancestors, Axis::Width)
                });
                let height = child_style.height.unwrap_or(content.height);
                let rect = Rect::new(cursor_x, cursor_y, width, height);
                cursor_x += width;
                rect
            }
        };
        if index + 1 < child_count {
            match direction {
                FlexDirection::Column => cursor_y += gap,
                FlexDirection::Row => cursor_x += gap,
            }
        }
        layout_node(
            child,
            sheet,
            child_rect,
            &child_ancestors,
            list,
            &child_style,
        );
    }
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
        return size;
    }
    let padding = style.padding.unwrap_or(0.0);
    let padding_total = padding * 2.0;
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
    let gap = style.gap.unwrap_or(0.0);
    let gaps_total = gap * (node.children.len().saturating_sub(1)) as f32;
    let direction = style
        .flex_direction
        .unwrap_or_else(|| node.tag.default_flex_direction());

    let content_size = match (axis, direction) {
        (Axis::Height, FlexDirection::Column) | (Axis::Width, FlexDirection::Row) => {
            node.children
                .iter()
                .map(|child| {
                    let child_style = resolve_style(child, sheet, &child_ancestors);
                    intrinsic_size(child, &child_style, sheet, &child_ancestors, axis)
                })
                .sum::<f32>()
                + gaps_total
        }
        (Axis::Height, FlexDirection::Row) | (Axis::Width, FlexDirection::Column) => node
            .children
            .iter()
            .map(|child| {
                let child_style = resolve_style(child, sheet, &child_ancestors);
                intrinsic_size(child, &child_style, sheet, &child_ancestors, axis)
            })
            .fold(0.0_f32, f32::max),
    };
    padding_total + content_size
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
