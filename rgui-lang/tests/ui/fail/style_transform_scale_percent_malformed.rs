fn main() {
    let _ = rgui_lang::style! { ".bad { transform: scale(%50); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(50%%); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(50%px); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(50%deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(%); }" };
}
