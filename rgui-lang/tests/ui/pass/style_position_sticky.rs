fn main() {
    let _ = rgui_lang::style! { "
        .sticky {
            position: relative;
            top: +8px;
            right: auto;
            bottom: -25%;
            left: 10px;
            position: sticky;
        }
    " };
}
