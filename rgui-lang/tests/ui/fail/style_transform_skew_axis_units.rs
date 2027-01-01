fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewX(10); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10DEG); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(1rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(0.5turn); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(100grad); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(10%); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10 deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(calc(10deg)); }" };
}
