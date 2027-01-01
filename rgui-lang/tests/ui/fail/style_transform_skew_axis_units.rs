fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewX(10); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10DEG); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(10%); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10 deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(calc(10deg)); }" };
}
