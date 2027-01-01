fn main() {
    let _ = rgui_lang::style! {
        ".bad { transform: matrix(1, 0, 0, 1, 0, 0) extra; }"
    };
}
