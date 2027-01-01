fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px)scaleY(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: scaleX(2)translateY(10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px), scaleY(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px)  ,  scaleY(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10px) scaleY(2) extra; }" };
    let _ = rgui_lang::style! { "
        .bad { transform: translate(1px, 0px) translateX(2px) translateY(3px) scale(2) scaleX(3) scaleY(4) rotate(5deg) matrix(1, 0, 0, 1, 0, 0) scaleX(1); }
    " };
}
