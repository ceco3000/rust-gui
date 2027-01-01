fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewX(10deg + 5deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(1e2deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(NaNdeg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(infinitydeg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(--10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(1.2.3deg); }" };
}
