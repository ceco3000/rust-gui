fn main() {
    let _ = rgui_lang::style! { "
        .a { transform: rotate(180deg); }
        .b { transform: rotate(1rad); }
        .c { transform: rotate(200grad); }
        .d { transform: rotate(0.5turn); }
        .e { transform: rotate( +1rad ); transform-origin: 10px 20px; }
        .f { transform: rotate(-0.25turn); }
        .g { transform: rotate(-0deg); }
        .h { transform: rotate(180deg) rotate(1rad); }
    " };
}
