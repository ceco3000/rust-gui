use rgui_lang::{style, Transform};

fn main() {
    let sheet = style! {
        ".single { transform: matrix(1, 0, 0, 1, 10, -4.5); }"
    };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Matrix {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 10.0,
            ty: -4.5,
        })
    );
}
