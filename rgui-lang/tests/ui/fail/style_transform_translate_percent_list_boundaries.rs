fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translate(10%, 20%)translateX(5%); }" };
    let _ = rgui_lang::style! { ".bad { transform: translateX(10%) translateY(20%), scale(2); }" };
    let _ = rgui_lang::style! { ".bad { transform: translate(10%, 20%) scaleX(2) rotate(30deg) skewX(10deg) scaleY(-0.5) translateY(7%) matrix(1, 0, 0, 1, 4, 5) translateX(0%) scaleZ(2); }" };
}
