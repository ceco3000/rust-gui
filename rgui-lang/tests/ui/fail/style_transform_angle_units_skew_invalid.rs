fn main() {
    let _ = rgui_lang::style! { ".bad { transform: skew(10); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew(1rad, 2); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew(1rad, 2turn, 3grad); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew(1rad,, 2turn); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew(1rad,); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew(1rad 2turn); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew(1rad, 2turn; }" };
    let _ = rgui_lang::style! { ".bad { transform: skew((1rad), 2turn); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew(1rad, 2turn) extra; }" };
    let _ = rgui_lang::style! { ".bad { transform: skew(1e2rad, 0deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew(1RAD, 2DEG); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew(10%, 0deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew(infrad, 0deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew(999999999999999999999999999999999999999999grad, 0deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10DEG); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(10 deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(1.2.3rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewX(999999999999999999999999999999999999999999turn); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(10%); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(calc(10deg)); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(NaNrad); }" };
    let _ = rgui_lang::style! { ".bad { transform: skewY(999999999999999999999999999999999999999999rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: SkewX(1rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: skew (1rad); }" };
}
