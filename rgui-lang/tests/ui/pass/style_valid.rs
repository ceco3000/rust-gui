fn main() {
    let _ = rgui_lang::style! { "
        .root { display: flex; flex-direction: column; gap: 12px; padding: 16px; }
        #primary { width: 180px; height: 44px; background-color: #2563eb; border-radius: 8px; }
        Column .active { background-color: #16a34a; border-width: 2px; border-color: #ffffff; }
    " };
}
