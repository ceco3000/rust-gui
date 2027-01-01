fn main() {
    let _ = rgui_lang::style! {
        ".bad { transform: matrix(1, 0, 0, 1, 0, 0), translate(10px, 0px); }"
    };
}
