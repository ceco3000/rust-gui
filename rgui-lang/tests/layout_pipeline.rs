use rgui_graphics_core::{Clip, Color, DrawCommand, Rect, RenderTarget};
use rgui_lang::{
    build_display_list, compute_layout, style, view, Selector, SelectorPart, Style, StyleRule,
    StyleSheet, Tag, ViewNode,
};

fn rule(parts: Vec<SelectorPart>, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![parts],
        },
        style,
    }
}

fn clip_of(command: &DrawCommand) -> Option<Clip> {
    match command {
        DrawCommand::FillRect(fill) => fill.clip,
        DrawCommand::StrokeRect(stroke) => stroke.clip,
    }
}

#[test]
fn build_display_list_matches_compute_layout_then_display_list() {
    let sheet = style! { "
        .root { padding: 16px; background-color: #0f172a; }
        .panel { height: 168px; padding: 16px; gap: 12px; background-color: #111827; }
        .value { height: 24px; background-color: #e5e7eb; }
        .action { width: 180px; height: 44px; background-color: #2563eb; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel class="panel">
                <Label class="value" label="Count: 0" />
                <Button class="action" label="Increment" />
            </Panel>
        </Column>
    };
    let target = RenderTarget::new(320, 200);

    let explicit = compute_layout(&view_node, &sheet, target).display_list();
    let compatible = build_display_list(&view_node, &sheet, target);
    assert_eq!(compatible, explicit);

    let viewport = Rect::new(0.0, 0.0, 320.0, 200.0);
    assert_eq!(explicit.commands.len(), 4);
    assert!(explicit
        .commands
        .iter()
        .all(|command| clip_of(command) == Some(Clip::new(viewport))));
}

#[test]
fn partially_visible_node_keeps_full_geometry_and_offscreen_node_is_not_drawn() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Class("spacer".to_owned())],
            Style {
                width: Some(90.0),
                height: Some(20.0),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("partial".to_owned())],
            Style {
                width: Some(20.0),
                height: Some(20.0),
                background_color: Some(Color::rgb(255, 0, 0)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("offscreen".to_owned())],
            Style {
                width: Some(20.0),
                height: Some(20.0),
                background_color: Some(Color::rgb(0, 255, 0)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).extend_child(vec![
        ViewNode::new(Tag::Column).class_str("spacer"),
        ViewNode::new(Tag::Label).id("partial"),
        ViewNode::new(Tag::Label).id("offscreen"),
    ]);

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let viewport = Rect::new(0.0, 0.0, 100.0, 100.0);
    let partial = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("partial"))
        .unwrap();
    let offscreen = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("offscreen"))
        .unwrap();

    assert!(partial.visible);
    assert_eq!(partial.border_box, Rect::new(90.0, 0.0, 20.0, 20.0));
    assert_eq!(partial.clip_rect, viewport);
    assert!(!offscreen.visible);
    assert_eq!(offscreen.border_box, Rect::new(110.0, 0.0, 20.0, 20.0));
    assert_eq!(offscreen.clip_rect, viewport);

    let list = tree.display_list();
    assert_eq!(list.target, RenderTarget::new(100, 100));
    assert_eq!(list.commands.len(), 1);
    match &list.commands[0] {
        DrawCommand::FillRect(fill) => {
            assert_eq!(fill.rect, partial.border_box);
            assert_eq!(fill.color, Color::rgb(255, 0, 0));
            assert_eq!(fill.clip, Some(Clip::new(viewport)));
        }
        DrawCommand::StrokeRect(_) => panic!("expected fill command"),
    }
}
