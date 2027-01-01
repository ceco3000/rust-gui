use rgui_lang::{style, Transform, TransformFunction, TransformList};

fn main() {
    let sheet = style! {
        "
        .first { transform: matrix(1, 0, 0, 1, 0, 0) translate(1px, 2px); }
        .middle { transform: rotate(15deg) matrix(2, 0, 0, 2, 3, 4) scale(2); }
        .last { transform: translate(1px, 2px) matrix(1, 0, 0, 1, 5, 6); }
        .repeat { transform: matrix(1, 0, 0, 1, 0, 0); transform: matrix(2, 0, 0, 2, 3, 4); }
        "
    };
    assert!(matches!(sheet.rules()[0].style.transform, Some(Transform::List(_))));
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Rotate { degrees: 15.0 },
                TransformFunction::Matrix {
                    a: 2.0,
                    b: 0.0,
                    c: 0.0,
                    d: 2.0,
                    tx: 3.0,
                    ty: 4.0,
                },
                TransformFunction::Scale { x: 2.0, y: 2.0 },
            ])
            .expect("matrix list")
        ))
    );
    assert!(matches!(sheet.rules()[2].style.transform, Some(Transform::List(_))));
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(Transform::Matrix {
            a: 2.0,
            b: 0.0,
            c: 0.0,
            d: 2.0,
            tx: 3.0,
            ty: 4.0,
        })
    );
}
