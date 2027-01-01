fn main() {
    let _ = rgui_lang::style! { "
        .tx { transform: translateX(12px); }
        .ty { transform: translateY(-0.0px); }
        .sx { transform: scaleX(+2.5); }
        .sy { transform: scaleY(-0); }
        .mixed { transform: translateX(10px) rotate(15deg) scaleY(2) skewX(5deg); }
        .eight { transform: translate(1px, 2px) translateX(3px) translateY(4px) scale(2, 3) scaleX(4) scaleY(5) rotate(30deg) matrix(1, 0, 0, 1, 0, 0); }
        .repeat { transform: scaleX(2); transform: translateY(6px); }
    " };
}
