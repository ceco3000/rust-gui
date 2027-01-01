fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translateX((10px)); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY((2)); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px; }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2)); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(10px)px; }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2)extra; }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX; }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(); }" };
}
