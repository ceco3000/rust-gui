fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewX(); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg, 20deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(10deg, 20deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg,); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(,10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg; }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(10deg)); }" };
}
