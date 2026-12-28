use rgui_component_panel::{render, styles, view};
use rgui_graphics_core::{Color, RenderTarget};
use rgui_lang::{view as lang_view, Tag, ViewNode};

#[test]
fn panel_is_an_independent_macro_authored_package() {
    let node: ViewNode<()> = view(vec![lang_view! { <Label label="child" /> }]);
    assert_eq!(node.tag, Tag::Panel);
    assert!(node.classes.iter().any(|class| class == "rgui-panel"));
    assert_eq!(node.children.len(), 1);
    assert_eq!(styles().rules().len(), 1);
}

#[test]
fn panel_renders_background_and_child() {
    let children: Vec<ViewNode<()>> =
        vec![lang_view! { <Label class="rgui-panel-child" label="A" /> }];
    let list = render(children, RenderTarget::new(240, 140));
    assert_eq!(list.target, RenderTarget::new(240, 140));
    assert!(list.commands.iter().any(|command| matches!(
        command,
        rgui_graphics_core::DrawCommand::FillRect(fill) if fill.color == Color::rgb(17, 24, 39)
    )));
}
