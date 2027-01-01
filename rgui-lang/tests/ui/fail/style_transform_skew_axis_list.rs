fn main() {
    let _ = rgui_lang::style! { "
        .bad { transform: translate(1px, 0px) skewX(10deg) skewY(20deg) scale(2) rotate(5deg) skew(1deg) matrix(1, 0, 0, 1, 0, 0) translate(2px, 0px) skewX(1deg) skewY(2deg); }
    " };
}
