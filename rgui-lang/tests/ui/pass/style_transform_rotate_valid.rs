fn main() {
    let _ = rgui_lang::style! { "
        .a { transform: rotate(0deg); }
        .b { transform: rotate(+45deg); transform-origin: 10px 20px; }
        .c { transform: rotate(-90deg); }
        .d { transform: rotate(450.5deg); }
    " };
}
