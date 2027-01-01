fn main() {
    let _ = rgui_lang::style! { ".bad { transform: rotate(10); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(10%); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(10Rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(10RAD); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(10 rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(10px); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(1e2rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(calc(1rad)); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(NaNdeg); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(infrad); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(1rad, 2rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(1rad,); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(1radrad); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(1..2rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(++1rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate((1rad)); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(1rad)); }" };
    let _ = rgui_lang::style! { ".bad { transform: Rotate(1rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate (1rad); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(1rad)rotate(1deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(1rad), rotate(1deg); }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(1rad) extra; }" };
    let _ = rgui_lang::style! { ".bad { transform: rotate(999999999999999999999999999999999999999999deg); }" };
}
