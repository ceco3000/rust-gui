fn main() {
    let _ = rgui_lang::style! { ".bad { transform: scale(); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(1,); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(1, 2, 3); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(1, 2); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale((50%)); }" };
    let _ = rgui_lang::style! { ".bad { transform: Scale(50%); }" };
    let _ = rgui_lang::style! { ".bad { transform: SCALEX(50%); }" };
    let _ = rgui_lang::style! { ".bad { transform: ScaleY(50%); }" };
}
