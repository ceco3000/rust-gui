use rgui_lang::{style, view, AncestorQuery, Length, StyleQuery, Tag, TransformOrigin, ViewNode};

#[test]
fn view_macro_preserves_classes_nesting_and_origin_units() {
    let sheet = style! { "
        .root { width: 160px; height: 90px; }
        .nested { width: 80px; height: 40px; }
        .mix { transform-origin: 10% 20px; }
        .zero { transform-origin: 0% 0%; }
    " };
    let root: ViewNode<()> = view! {
        <Column class="root">
            <Panel class="nested">
                <Button class="mix" id="mixed" label="mixed" />
                <Panel class="zero" id="zero" />
            </Panel>
        </Column>
    };
    assert_eq!(root.tag, Tag::Column);
    assert_eq!(root.classes, vec!["root"]);
    let nested = &root.children[0];
    assert_eq!(nested.tag, Tag::Panel);
    assert_eq!(nested.classes, vec!["nested"]);
    assert_eq!(nested.children[0].id.as_deref(), Some("mixed"));
    assert_eq!(nested.children[1].id.as_deref(), Some("zero"));

    let mixed = sheet.resolve(&StyleQuery {
        tag: nested.children[0].tag,
        id: nested.children[0].id.as_deref(),
        classes: &["mix"],
        ancestors: &[
            AncestorQuery {
                tag: Tag::Column,
                id: None,
                classes: &["root"],
            },
            AncestorQuery {
                tag: Tag::Panel,
                id: None,
                classes: &["nested"],
            },
        ],
    });
    assert_eq!(
        mixed.transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(10.0),
            y: Length::Px(20.0),
        })
    );
    let zero = sheet.resolve(&StyleQuery {
        tag: nested.children[1].tag,
        id: nested.children[1].id.as_deref(),
        classes: &["zero"],
        ancestors: &[
            AncestorQuery {
                tag: Tag::Column,
                id: None,
                classes: &["root"],
            },
            AncestorQuery {
                tag: Tag::Panel,
                id: None,
                classes: &["nested"],
            },
        ],
    });
    assert_eq!(
        zero.transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(0.0),
            y: Length::Percent(0.0),
        })
    );
}
