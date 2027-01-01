fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translatex(10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: translatey(10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: TRANSLATEX(10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: TranslateX(10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scalex(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: SCALEY(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: ScaleY(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX (10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY (2); }" };
}
