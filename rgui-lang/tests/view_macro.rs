use rgui_graphics_core::Color;
use rgui_lang::{view, Tag, ViewNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Message {
    Activate,
}

#[test]
fn view_macro_builds_nested_typed_tree_and_event_binding() {
    let label = "Count: 0";
    let node: ViewNode<Message> = view! {
        <Column class="root" id="counter">
            <Panel class="surface">
                <Label class="value" label={label.to_owned()} />
                <Button class="action" label="Increment" on-click={Message::Activate} />
            </Panel>
        </Column>
    };
    assert_eq!(node.tag, Tag::Column);
    assert_eq!(node.id.as_deref(), Some("counter"));
    assert_eq!(node.classes, vec!["root"]);
    let panel = &node.children[0];
    assert_eq!(panel.tag, Tag::Panel);
    assert_eq!(panel.children[0].label.as_deref(), Some("Count: 0"));
    assert_eq!(panel.children[1].events[0].name, "click");
    assert_eq!(panel.children[1].events[0].message, Message::Activate);
}

#[test]
fn expression_slots_accept_single_node_and_vec() {
    let child: ViewNode<Message> = view! { <Label label="A" /> };
    let many = vec![child, view! { <Label label="B" /> }];
    let node: ViewNode<Message> = view! {
        <Column class="root">{many}</Column>
    };
    assert_eq!(node.children.len(), 2);
    assert_eq!(Color::rgb(1, 2, 3).a, 255);
}
