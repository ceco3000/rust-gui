fn main() {
    let _ = rgui_lang::style! { ".x { order: 2147483648; }" };
    let _ = rgui_lang::style! { ".y { order: -2147483649; }" };
}
