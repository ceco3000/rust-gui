fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translateX(calc(10px)); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(calc(2)); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(10px + 2px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(1 + 1); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(1e2px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(2e1); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(NaNpx); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(infpx); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(infinity); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(1.2.3); }" };
}
