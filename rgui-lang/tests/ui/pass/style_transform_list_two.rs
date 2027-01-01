use rgui_lang::{style, Length, Transform, TransformFunction, TransformList};

fn main() {
    let sheet = style! { "
        .translate_pair { transform: translate(1px, 2px) translate(3px, 4px); }
        .rotate_pair { transform: rotate(45deg) rotate(10deg); }
        .skew_combo { transform: skew(10deg) rotate(10deg); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Translate { x: Length::Px(1.0), y: Length::Px(2.0) },
                TransformFunction::Translate { x: Length::Px(3.0), y: Length::Px(4.0) },
            ])
            .expect("two items")
        ))
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Rotate { degrees: 45.0 },
                TransformFunction::Rotate { degrees: 10.0 },
            ])
            .expect("two items")
        ))
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Skew {
                    x_degrees: 10.0,
                    y_degrees: 0.0,
                },
                TransformFunction::Rotate { degrees: 10.0 },
            ])
            .expect("two items")
        ))
    );
}
