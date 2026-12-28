fn main() {
    let mut count: u32 = 0;
    rgui_lang::script! {
        count = "not a number";
    }
}
