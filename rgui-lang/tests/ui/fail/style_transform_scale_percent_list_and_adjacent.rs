fn main() {
    let _ = rgui_lang::style! { ".bad { transform: scale(50%)scale(0.5); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(50%), scale(0.5); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(50%) ,scale(0.5); }" };
    let _ = rgui_lang::style! { ".bad { transform: scale(50%) scale(0.5) scaleX(50%) scaleY(-100%) translate(1px, 2px) rotate(10deg) skewX(5deg) matrix(1, 0, 0, 1, 0, 0) scale(2); }" };
}
