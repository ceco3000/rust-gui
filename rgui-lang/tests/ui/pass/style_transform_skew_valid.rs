fn main() {
    let _ = rgui_lang::style! { "
        .a { transform: skew(0deg); }
        .b { transform: skew(+45deg, -30.25deg); transform-origin: 10px 20px; }
        .c { transform: skew( -0.0deg , 225deg ); }
    " };
}
