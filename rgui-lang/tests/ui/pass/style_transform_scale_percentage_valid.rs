fn main() {
    let _ = rgui_lang::style! { "
        .percent { transform: scale(50%); }
        .negative { transform: scale(-12.5%); }
        .mixed { transform: scale(50%, 2); }
        .mixed_reverse { transform: scale(2, -25%); }
        .axis_x { transform: scaleX( +50% ); }
        .axis_y { transform: scaleY(-100%); }
        .negative_zero { transform: scale(-0%); }
        .spaced { transform: scale( +50% ,\n -25% ); }
        .identity { transform: scale(100%); }
        .zero { transform: scale(0%); }
        .repeat { transform: scale(50%); transform: scale(0.5); }
        .two { transform: scale(50%) scaleY(-100%); }
        .eight { transform: scale(50%) scaleX(-25%) translate(1px, 2%) rotate(30deg) skewX(10deg) matrix(1, 0, 0, 1, 4, 5) scaleY(-100%) scale(2, -25%); }
    " };
}
