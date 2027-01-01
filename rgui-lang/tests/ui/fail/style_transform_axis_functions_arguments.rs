fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translateX(); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY( ); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px, 0px); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(0px, 10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2, 1); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(1, 2); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px,); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2,); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(,,); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(,2); }" };
}
