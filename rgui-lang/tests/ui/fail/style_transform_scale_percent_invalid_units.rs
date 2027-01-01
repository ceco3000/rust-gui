fn main() {
    let _ = rgui_lang::style! { ".bad { transform: scale(1px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(50px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(1em); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(1rem); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(3pt); }" };
}
