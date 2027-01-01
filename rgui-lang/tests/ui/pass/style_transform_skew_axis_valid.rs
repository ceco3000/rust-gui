fn main() {
    let _ = rgui_lang::style! { "
        .x { transform: skewX(20deg); }
        .y { transform: skewY(-30.5deg); }
        .spaced { transform: skewX( 12deg ); }
        .zero { transform: skewY(-0.0deg); }
        .mixed { transform: translate(10px, 0px) skewX(20deg) skewY(-10deg) matrix(1, 0, 0, 1, 0, 0) rotate(30deg); }
    " };
}
