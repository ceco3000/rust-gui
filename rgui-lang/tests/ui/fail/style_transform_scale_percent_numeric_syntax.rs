fn main() {
    let _ = rgui_lang::style! { ".bad { transform: scale(1e2); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(1e2%); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(calc(50%)); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(NaN); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(inf); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(NaN%); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(inf%); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(1.2.3%); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(++1%); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(1 2%); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(999999999999999999999999999999999999999999%); }" };
}
