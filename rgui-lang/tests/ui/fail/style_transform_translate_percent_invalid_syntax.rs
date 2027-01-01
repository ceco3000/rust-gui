fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translate(calc(10% + 2px), 0); }" };
    let _ = rgui_lang::style! { ".bad { transform: translate(1e2%, 0); }" };
    let _ = rgui_lang::style! { ".bad { transform: translate(9999999999999999999999999999999999999999%, 0); }" };
    let _ = rgui_lang::style! { ".bad { transform: translate(, 10%); }" };
    let _ = rgui_lang::style! { ".bad { transform: translate(10%,); }" };
    let _ = rgui_lang::style! { ".bad { transform: translate(10%, 20%, 30%); }" };
    let _ = rgui_lang::style! { ".bad { transform: translate(10%, , 20%); }" };
    let _ = rgui_lang::style! { ".bad { transform: translate(10%, 20%; }" };
    let _ = rgui_lang::style! { ".bad { transform: translate((10%), 20%); }" };
    let _ = rgui_lang::style! { ".bad { transform: translate(10 %, 0); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX (10%); }" };
    let _ = rgui_lang::style! { ".bad { transform: TranslateX(10%); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10%, 20%); }" };
}
