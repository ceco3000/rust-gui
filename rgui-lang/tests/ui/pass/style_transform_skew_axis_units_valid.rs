fn main() {
    let _ = rgui_lang::style! { "
        .a { transform: skewX(100grad); }
        .b { transform: skewY(1rad); }
        .c { transform: skewX( 0.25turn ); }
        .d { transform: skewY(-45deg); }
        .e { transform: skewX(-0grad) skewY(0turn); }
    " };
}
