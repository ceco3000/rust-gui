use std::collections::BTreeMap;

use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout_with_scroll_offsets, LayoutNode, LayoutNodeId, LayoutTree, Overflow,
    ScrollOffset, StyleSheet, Tag, ViewNode,
};

use crate::{InputEvent, Key};

#[derive(Debug, Clone, Copy)]
enum ScrollAxis {
    X,
    Y,
}

#[derive(Debug, Clone)]
struct PressedNode {
    revision: u64,
    target: LayoutNodeId,
}

#[derive(Debug, Clone)]
struct FocusSnapshot {
    node: LayoutNodeId,
    source_path: Vec<usize>,
    source_id: Option<String>,
}

impl FocusSnapshot {
    fn from_node(node: &LayoutNode) -> Self {
        Self {
            node: node.id,
            source_path: node.source_path.clone(),
            source_id: node.source_id.clone(),
        }
    }
}

pub struct InteractionRuntime<M> {
    view: ViewNode<M>,
    sheet: StyleSheet,
    layout: LayoutTree,
    scroll_offsets: BTreeMap<Vec<usize>, ScrollOffset>,
    revision: u64,
    pressed: Option<PressedNode>,
    focus: Option<FocusSnapshot>,
}

impl<M> InteractionRuntime<M> {
    #[must_use]
    pub fn new(view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget) -> Self {
        let scroll_offsets = BTreeMap::new();
        let layout = compute_layout_with_scroll_offsets(&view, sheet, target, &scroll_offsets);
        Self {
            view,
            sheet: sheet.clone(),
            layout,
            scroll_offsets,
            revision: 1,
            pressed: None,
            focus: None,
        }
    }

    pub fn sync(&mut self, view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget) {
        let empty_offsets = BTreeMap::new();
        let base_layout = compute_layout_with_scroll_offsets(&view, sheet, target, &empty_offsets);
        let mut retained_offsets = BTreeMap::new();
        for (path, offset) in &self.scroll_offsets {
            let still_scrollable = base_layout
                .nodes()
                .iter()
                .find(|node| node.source_path == *path)
                .is_some_and(|node| {
                    is_scrollable_overflow(node.overflow_x)
                        || is_scrollable_overflow(node.overflow_y)
                });
            if still_scrollable {
                retained_offsets.insert(path.clone(), *offset);
            }
        }
        let layout = compute_layout_with_scroll_offsets(&view, sheet, target, &retained_offsets);
        let mut scroll_offsets = BTreeMap::new();
        for path in retained_offsets.keys() {
            if let Some(offset) = layout.applied_scroll_offset(path) {
                scroll_offsets.insert(path.clone(), offset);
            }
        }
        let focus = self.focus.as_ref().and_then(|previous| {
            layout
                .nodes()
                .iter()
                .find(|node| {
                    node.source_path == previous.source_path
                        && node.visible
                        && node.tag == Tag::Button
                        && node.source_id == previous.source_id
                })
                .map(FocusSnapshot::from_node)
        });
        self.revision = self.revision.saturating_add(1);
        self.pressed = None;
        self.focus = focus;
        self.view = view;
        self.sheet = sheet.clone();
        self.layout = layout;
        self.scroll_offsets = scroll_offsets;
    }

    #[must_use]
    pub fn layout(&self) -> &LayoutTree {
        &self.layout
    }

    #[must_use]
    pub fn focused_node(&self) -> Option<LayoutNodeId> {
        self.focus.as_ref().map(|focus| focus.node)
    }

    fn scroll_ancestor_at(&self, start: LayoutNodeId, axis: ScrollAxis) -> Option<LayoutNodeId> {
        let mut current = Some(start);
        while let Some(id) = current {
            let node = self.layout.node(id)?;
            let overflow = match axis {
                ScrollAxis::X => node.overflow_x,
                ScrollAxis::Y => node.overflow_y,
            };
            if is_scrollable_overflow(overflow) {
                return Some(id);
            }
            if self.layout.is_fixed_viewport_isolated(id) {
                return None;
            }
            current = node.parent;
        }
        None
    }
}

impl<M: Clone> InteractionRuntime<M> {
    pub fn dispatch(&mut self, event: InputEvent) -> Vec<M> {
        match event {
            InputEvent::PointerMove { position: _ } => Vec::new(),
            InputEvent::PointerPress { position } => {
                if !position.is_finite() {
                    return Vec::new();
                }
                self.pressed = self.layout.hit_test(position).map(|target| PressedNode {
                    revision: self.revision,
                    target,
                });
                Vec::new()
            }
            InputEvent::PointerRelease { position } => {
                if !position.is_finite() {
                    return Vec::new();
                }
                let Some(pressed) = self.pressed.take() else {
                    return Vec::new();
                };
                if pressed.revision != self.revision {
                    return Vec::new();
                }
                let Some(released) = self.layout.hit_test(position) else {
                    return Vec::new();
                };
                if released != pressed.target {
                    return Vec::new();
                }
                if let Some(focus) = nearest_visible_button(&self.layout, released) {
                    self.focus = Some(focus);
                }
                click_messages(&self.view, &self.layout, released)
            }
            InputEvent::KeyDown { key, modifiers } => match key {
                Key::Tab => {
                    self.move_focus(modifiers.shift);
                    Vec::new()
                }
                Key::Enter | Key::Space => {
                    let Some(target) = self.active_button() else {
                        return Vec::new();
                    };
                    click_messages(&self.view, &self.layout, target)
                }
            },
            InputEvent::KeyUp {
                key: _,
                modifiers: _,
            } => Vec::new(),
            InputEvent::Wheel { position, delta } => {
                if !position.is_finite() || !delta.is_finite() {
                    return Vec::new();
                }
                let Some(target) = self.layout.hit_test(position) else {
                    return Vec::new();
                };
                let x_path = self
                    .scroll_ancestor_at(target, ScrollAxis::X)
                    .and_then(|id| self.layout.node(id))
                    .map(|node| node.source_path.clone());
                let y_path = self
                    .scroll_ancestor_at(target, ScrollAxis::Y)
                    .and_then(|id| self.layout.node(id))
                    .map(|node| node.source_path.clone());
                let mut next_offsets = self.scroll_offsets.clone();
                let mut affected_paths = Vec::new();
                let mut changed = false;
                if let Some(path) = x_path {
                    if delta.x != 0.0 {
                        let entry = next_offsets.entry(path.clone()).or_default();
                        entry.x = add_scroll_component(entry.x, delta.x);
                        affected_paths.push(path);
                        changed = true;
                    }
                }
                if let Some(path) = y_path {
                    if delta.y != 0.0 {
                        let entry = next_offsets.entry(path.clone()).or_default();
                        entry.y = add_scroll_component(entry.y, delta.y);
                        affected_paths.push(path);
                        changed = true;
                    }
                }
                if !changed {
                    return Vec::new();
                }
                let layout = compute_layout_with_scroll_offsets(
                    &self.view,
                    &self.sheet,
                    self.layout.target(),
                    &next_offsets,
                );
                for path in affected_paths {
                    if let Some(offset) = layout.applied_scroll_offset(&path) {
                        next_offsets.insert(path, offset);
                    }
                }
                self.layout = layout;
                self.scroll_offsets = next_offsets;
                Vec::new()
            }
        }
    }

    fn active_button(&mut self) -> Option<LayoutNodeId> {
        let id = self.focused_node()?;
        let Some(node) = self.layout.node(id) else {
            self.focus = None;
            return None;
        };
        if node.visible && node.tag == Tag::Button {
            Some(id)
        } else {
            self.focus = None;
            None
        }
    }

    fn move_focus(&mut self, backward: bool) {
        let candidates = focus_candidates(&self.layout);
        if candidates.is_empty() {
            self.focus = None;
            return;
        }
        let current = self.focus.as_ref().and_then(|focus| {
            candidates
                .iter()
                .position(|candidate| *candidate == focus.node)
        });
        let next = match (current, backward) {
            (Some(index), false) => candidates[(index + 1) % candidates.len()],
            (Some(0), true) => candidates[candidates.len() - 1],
            (Some(index), true) => candidates[index - 1],
            (None, false) => candidates[0],
            (None, true) => candidates[candidates.len() - 1],
        };
        self.focus = self.layout.node(next).map(FocusSnapshot::from_node);
    }
}

fn is_scrollable_overflow(overflow: Overflow) -> bool {
    matches!(overflow, Overflow::Scroll | Overflow::Auto)
}

fn add_scroll_component(current: f32, delta: f32) -> f32 {
    let sum = f64::from(current) + f64::from(delta);
    sum.clamp(-f64::from(f32::MAX), f64::from(f32::MAX)) as f32
}

fn nearest_visible_button(layout: &LayoutTree, start: LayoutNodeId) -> Option<FocusSnapshot> {
    let mut current = Some(start);
    while let Some(id) = current {
        let node = layout.node(id)?;
        if node.visible && node.tag == Tag::Button {
            return Some(FocusSnapshot::from_node(node));
        }
        current = node.parent;
    }
    None
}

fn focus_candidates(layout: &LayoutTree) -> Vec<LayoutNodeId> {
    let mut result = Vec::new();
    let mut stack = vec![layout.root()];
    while let Some(id) = stack.pop() {
        let Some(node) = layout.node(id) else {
            continue;
        };
        if node.visible && node.tag == Tag::Button {
            result.push(id);
        }
        if let Some(children) = layout.children(id) {
            for child in children.iter().rev() {
                stack.push(*child);
            }
        }
    }
    result
}

fn click_messages<M: Clone>(
    view: &ViewNode<M>,
    layout: &LayoutTree,
    start: LayoutNodeId,
) -> Vec<M> {
    let mut messages = Vec::new();
    let mut current = Some(start);
    while let Some(id) = current {
        let Some(layout_node) = layout.node(id) else {
            break;
        };
        if let Some(view_node) = view_at_path(view, &layout_node.source_path) {
            messages.extend(
                view_node
                    .events
                    .iter()
                    .filter(|binding| binding.name == "click")
                    .map(|binding| binding.message.clone()),
            );
        }
        current = layout.parent(id);
    }
    messages
}

fn view_at_path<'a, M>(root: &'a ViewNode<M>, source_path: &[usize]) -> Option<&'a ViewNode<M>> {
    let mut current = root;
    for index in source_path {
        current = current.children.get(*index)?;
    }
    Some(current)
}
