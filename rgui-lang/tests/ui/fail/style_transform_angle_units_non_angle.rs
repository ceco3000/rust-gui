fn main() {
    let _ = rgui_lang::style! { ".bad { transform: scale(1rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(180deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleY(0.5turn); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(1rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateY(1turn); }" };
    let _ = rgui_lang::style! { ".bad { transform: translate(1rad, 2px); }" };
    let _ = rgui_lang::style! { ".bad { transform: matrix(1, 0, 0, 1, 1rad, 0); }" };
    let _ = rgui_lang::style! { ".bad { transform-origin: 1rad 0turn; }" };
    let _ = rgui_lang::style! { ".bad { transform-origin: 0deg 1rad; }" };
    let _ = rgui_lang::style! { ".bad { transform: translate(1px) scale(1) rotate(1rad) skew(1grad) translate(2px) scale(2) rotate(1turn) skew(1rad) translate(3px); }" };
}
