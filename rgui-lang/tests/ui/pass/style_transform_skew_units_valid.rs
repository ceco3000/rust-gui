fn main() {
    let _ = rgui_lang::style! { "
        .a { transform: skew(20deg, 0.5turn); }
        .b { transform: skew(1rad, 50grad); }
        .c { transform: skew( 50grad ); }
        .d { transform: skew(200grad, -0.25turn); }
        .e { transform: skew(-0grad, +0turn); }
    " };
}
