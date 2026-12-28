use rgui_graphics_core::{Color, DisplayList, RenderTarget};
use rgui_lang::{build_display_list, style, view, StyleSheet, ViewNode};

#[must_use]
pub fn styles() -> StyleSheet {
    style! { "
        .rgui-panel {
            display: flex;
            flex-direction: column;
            gap: 12px;
            padding: 16px;
            background-color: #111827;
            border-radius: 12px;
        }
    " }
}

#[must_use]
pub fn view<M>(children: Vec<ViewNode<M>>) -> ViewNode<M> {
    view! {
        <Panel class="rgui-panel">{children}</Panel>
    }
}

#[must_use]
pub fn render<M>(children: Vec<ViewNode<M>>, target: RenderTarget) -> DisplayList {
    let mut list = build_display_list(&view(children), &styles(), target);
    list.set_clear(Color::TRANSPARENT);
    list
}
