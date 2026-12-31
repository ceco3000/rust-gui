use rgui_graphics_core::{Color, ConvexPolygon, DrawCommand, Rect, RenderTarget};
use rgui_lang::{build_display_list, style, view, ViewNode};

#[test]
fn column_layout_geometry_matches_documented_box_model() {
    let sheet = style! { "
        .root { padding: 16px; background-color: #0f172a; }
        .panel { height: 168px; padding: 16px; gap: 12px; background-color: #111827; }
        .value { height: 24px; background-color: #e5e7eb; }
        .action { width: 180px; height: 44px; background-color: #2563eb; }
    " };
    let node: ViewNode<()> = view! {
        <Column class="root">
            <Panel class="panel">
                <Label class="value" label="Count: 0" />
                <Button class="action" label="Increment" />
            </Panel>
        </Column>
    };
    let list = build_display_list(&node, &sheet, RenderTarget::new(320, 200));
    let fills: Vec<_> = list
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some((
                ConvexPolygon::from_rect(fill.rect)
                    .transformed(fill.affine)
                    .bounds(),
                fill.color,
            )),
            _ => None,
        })
        .collect();
    assert_eq!(
        fills[0],
        (Rect::new(0.0, 0.0, 320.0, 200.0), Color::rgb(15, 23, 42))
    );
    assert_eq!(
        fills[1],
        (Rect::new(16.0, 16.0, 288.0, 168.0), Color::rgb(17, 24, 39))
    );
    assert_eq!(
        fills[2],
        (
            Rect::new(32.0, 32.0, 256.0, 24.0),
            Color::rgb(229, 231, 235)
        )
    );
    assert_eq!(
        fills[3],
        (Rect::new(32.0, 68.0, 180.0, 44.0), Color::rgb(37, 99, 235))
    );
}
