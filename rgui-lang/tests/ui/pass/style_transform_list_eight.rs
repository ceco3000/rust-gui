use rgui_lang::{style, Length, Transform, TransformFunction, TransformList};

fn main() {
    let sheet = style! { "
        .eight { transform: translate(1px, 2px) scale(2, 3) rotate(40deg) skew(10deg, -20deg) translate(-3px, 4px) rotate(180deg) scale(-1, 0.25) skew(0deg, 15deg); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::List(
            TransformList::new(&[
                TransformFunction::Translate { x: Length::Px(1.0), y: Length::Px(2.0) },
                TransformFunction::Scale { x: 2.0, y: 3.0 },
                TransformFunction::Rotate { degrees: 40.0 },
                TransformFunction::Skew {
                    x_degrees: 10.0,
                    y_degrees: -20.0,
                },
                TransformFunction::Translate { x: Length::Px(-3.0), y: Length::Px(4.0) },
                TransformFunction::Rotate { degrees: 180.0 },
                TransformFunction::Scale { x: -1.0, y: 0.25 },
                TransformFunction::Skew {
                    x_degrees: 0.0,
                    y_degrees: 15.0,
                },
            ])
            .expect("eight items")
        ))
    );
}
