use rgui_graphics_core::RenderTarget;
use rgui_lang::{compute_layout, LayoutNode, LayoutNodeId, LayoutTree, StyleSheet, Tag, ViewNode};

use crate::{InputEvent, Key};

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
    layout: LayoutTree,
    revision: u64,
    pressed: Option<PressedNode>,
    focus: Option<FocusSnapshot>,
}

impl<M> InteractionRuntime<M> {
    #[must_use]
    pub fn new(view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget) -> Self {
        let layout = compute_layout(&view, sheet, target);
        Self {
            view,
            layout,
            revision: 1,
            pressed: None,
            focus: None,
        }
    }

    pub fn sync(&mut self, view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget) {
        let layout = compute_layout(&view, sheet, target);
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
        self.layout = layout;
    }

    #[must_use]
    pub fn layout(&self) -> &LayoutTree {
        &self.layout
    }

    #[must_use]
    pub fn focused_node(&self) -> Option<LayoutNodeId> {
        self.focus.as_ref().map(|focus| focus.node)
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
