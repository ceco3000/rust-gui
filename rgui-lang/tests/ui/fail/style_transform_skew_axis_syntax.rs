fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewX (10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX((10deg)); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(10deg(1)); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg)skewY(20deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg), skewY(20deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg); skewY(20deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg) skewY(20deg) extra; }" };
}
