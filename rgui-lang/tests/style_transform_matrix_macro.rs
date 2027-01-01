use rgui_lang::Length;
use rgui_lang::{style, Transform, TransformFunction, TransformList};

fn assert_positive_zero(value: f32) {
    assert_eq!(
        value.to_bits(),
        0.0_f32.to_bits(),
        "expected +0.0, got {value:?}"
    );
}

#[test]
fn matrix_macro_expands_single_and_list_items_in_order() {
    let sheet = style! { "
        .single { transform: matrix(1, 0, 0, 1, 10, -4.5); }
        .mixed { transform: translate(10px, 0px) matrix(1, 2, 3, 4, 5, 6) rotate(30deg); }
        .zero { transform: matrix(-0, +0.0, 0, 1, -0.0, 0.0); }
        .repeat { transform: matrix(1, 0, 0, 1, 1, 2); transform: matrix(2, 0, 0, 2, 3, 4); }
    " };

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
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Translate {
                    x: Length::Px(10.0),
                    y: Length::Px(0.0)
                },
                TransformFunction::Matrix {
                    a: 1.0,
                    b: 2.0,
                    c: 3.0,
                    d: 4.0,
                    tx: 5.0,
                    ty: 6.0,
                },
                TransformFunction::Rotate { degrees: 30.0 },
            ])
            .expect("mixed matrix list")
        ))
    );
    match sheet.rules()[2].style.transform {
        Some(Transform::Matrix { a, b, c, d, tx, ty }) => {
            assert_positive_zero(a);
            assert_positive_zero(b);
            assert_positive_zero(c);
            assert_eq!(d, 1.0);
            assert_positive_zero(tx);
            assert_positive_zero(ty);
        }
        other => panic!("expected explicit zero matrix, got {other:?}"),
    }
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

#[test]
fn matrix_macro_supports_first_middle_last_boundaries_whitespace_and_units() {
    let sheet = style! { "
        .first { transform: matrix( 1 ,\t+2 , -3 , 4.25 , .5 , -.25 ) scale(2); }
        .middle { transform: rotate(15deg) matrix(1,0,0,1,5,-6) translate(7px, -8px); }
        .last { transform: scale(-1) matrix(+1.0, 0.0, 0.0, 1.0, 0.0, 0.0); }
        .singleRepeat { transform: matrix(1, 0, 0, 1, 1, 1); transform: matrix(3, 0, 0, 4, 5, 6); }
        .eight { transform: matrix(1, 0, 0, 1, 0, 0) translate(1px, 2px) scale(3) rotate(4deg) skew(5deg, 6deg) matrix(7, 8, 9, 10, 11, 12) translate(-1px, -2px) scale(0.5); }
        .zeroMatrix { transform: matrix(0, 0, 0, 0, 0, 0) translate(0px, 0px); }
    " };

    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Matrix {
                    a: 1.0,
                    b: 2.0,
                    c: -3.0,
                    d: 4.25,
                    tx: 0.5,
                    ty: -0.25,
                },
                TransformFunction::Scale { x: 2.0, y: 2.0 },
            ])
            .expect("matrix first list")
        ))
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Rotate { degrees: 15.0 },
                TransformFunction::Matrix {
                    a: 1.0,
                    b: 0.0,
                    c: 0.0,
                    d: 1.0,
                    tx: 5.0,
                    ty: -6.0,
                },
                TransformFunction::Translate {
                    x: Length::Px(7.0),
                    y: Length::Px(-8.0)
                },
            ])
            .expect("matrix middle list")
        ))
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Scale { x: -1.0, y: -1.0 },
                TransformFunction::Matrix {
                    a: 1.0,
                    b: 0.0,
                    c: 0.0,
                    d: 1.0,
                    tx: 0.0,
                    ty: 0.0,
                },
            ])
            .expect("matrix last list")
        ))
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(Transform::Matrix {
            a: 3.0,
            b: 0.0,
            c: 0.0,
            d: 4.0,
            tx: 5.0,
            ty: 6.0,
        })
    );
    assert_eq!(
        sheet.rules()[4].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Matrix {
                    a: 1.0,
                    b: 0.0,
                    c: 0.0,
                    d: 1.0,
                    tx: 0.0,
                    ty: 0.0,
                },
                TransformFunction::Translate {
                    x: Length::Px(1.0),
                    y: Length::Px(2.0)
                },
                TransformFunction::Scale { x: 3.0, y: 3.0 },
                TransformFunction::Rotate { degrees: 4.0 },
                TransformFunction::Skew {
                    x_degrees: 5.0,
                    y_degrees: 6.0,
                },
                TransformFunction::Matrix {
                    a: 7.0,
                    b: 8.0,
                    c: 9.0,
                    d: 10.0,
                    tx: 11.0,
                    ty: 12.0,
                },
                TransformFunction::Translate {
                    x: Length::Px(-1.0),
                    y: Length::Px(-2.0)
                },
                TransformFunction::Scale { x: 0.5, y: 0.5 },
            ])
            .expect("eight item matrix list")
        ))
    );
    assert_eq!(
        sheet.rules()[5].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Matrix {
                    a: 0.0,
                    b: 0.0,
                    c: 0.0,
                    d: 0.0,
                    tx: 0.0,
                    ty: 0.0,
                },
                TransformFunction::Translate {
                    x: Length::Px(0.0),
                    y: Length::Px(0.0)
                },
            ])
            .expect("explicit zero matrix list")
        ))
    );
}
