use rgui_lang::{style, Length, Transform, TransformFunction, TransformList};

fn main() {
    let sheet = style! { "
        .zero { transform: translate(0, 0) rotate(0deg); }
        .units { transform: scale(1) skew(0deg, 0deg); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Translate { x: Length::Px(0.0), y: Length::Px(0.0) },
                TransformFunction::Rotate { degrees: 0.0 },
            ])
            .expect("explicit zero list")
        ))
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Scale { x: 1.0, y: 1.0 },
                TransformFunction::Skew {
                    x_degrees: 0.0,
                    y_degrees: 0.0,
                },
            ])
            .expect("explicit unit list")
        ))
    );
}
