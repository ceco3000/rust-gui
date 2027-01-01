fn main() {
    let _ = rgui_lang::style! { ".bad { transform: scale(50 %); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(50 % ); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(50 %); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(50 %); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(50%, 2 %); }" };
}
