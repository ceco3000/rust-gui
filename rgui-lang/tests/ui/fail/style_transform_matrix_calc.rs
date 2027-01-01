fn main() {
    let _ = rgui_lang::style! {
        ".bad { transform: matrix(calc(1), 0, 0, 1, 0, 0); }"
    };
}
