fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translate(2em, 0%); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(1rem); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(3pt); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2px); }" };
}
