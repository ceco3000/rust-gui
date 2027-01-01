fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skewx(10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewy(10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: SKEWX(10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: SkewX(10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: SkewY(10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew_X(10deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY3d(10deg); }" };
}
