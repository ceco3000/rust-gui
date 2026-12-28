fn main() {
    let _: rgui_lang::ViewNode<()> = rgui_lang::view! {
        <Column class="root">
            <Panel class="surface">
                <Label label="A" />
                <Button label="B" on-click={()} />
            </Panel>
        </Column>
    };
}
