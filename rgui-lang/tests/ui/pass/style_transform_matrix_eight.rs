use rgui_lang::{style, Transform};

fn main() {
    let sheet = style! {
        ".eight { transform: matrix(1, 0, 0, 1, 0, 0) translate(1px, 2px) scale(3) rotate(4deg) skew(5deg, 6deg) matrix(7, 8, 9, 10, 11, 12) translate(-1px, -2px) scale(0.5); }"
    };
    assert!(matches!(sheet.rules()[0].style.transform, Some(Transform::List(_))));
}
