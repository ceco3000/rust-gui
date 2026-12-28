fn main() {
    let mut count: u32 = 0;
    rgui_lang::script! {
        while count < 10 {
            count += 1;
        }
    }
}
