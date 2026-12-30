fn main() {
    let _ = rgui_lang::style! { ".bad { transform: translate(340282366920938463463374607431768211456, 0px); }" };
}
