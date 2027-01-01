use rgui_lang::{Length, TransformFunction, TransformList};

fn normalized(function: TransformFunction) -> TransformFunction {
    TransformList::new(&[function])
        .expect("one function")
        .as_slice()[0]
}

#[test]
fn translate_length_payloads_are_normalized_without_losing_unit_identity() {
    assert_eq!(
        normalized(TransformFunction::Translate {
            x: Length::Percent(f32::NAN),
            y: Length::Px(f32::NEG_INFINITY),
        }),
        TransformFunction::Translate {
            x: Length::Percent(0.0),
            y: Length::Px(0.0),
        }
    );
    assert_eq!(
        normalized(TransformFunction::Translate {
            x: Length::Percent(f32::MAX),
            y: Length::Px(-f32::MAX),
        }),
        TransformFunction::Translate {
            x: Length::Percent(f32::MAX / 4.0),
            y: Length::Px(-(f32::MAX / 4.0)),
        }
    );
    match normalized(TransformFunction::Translate {
        x: Length::Percent(-0.0),
        y: Length::Px(-0.0),
    }) {
        TransformFunction::Translate {
            x: Length::Percent(xv),
            y: Length::Px(yv),
        } => {
            assert_eq!(xv.to_bits(), 0.0_f32.to_bits());
            assert_eq!(yv.to_bits(), 0.0_f32.to_bits());
        }
        other => panic!("unit identity must be preserved, got {other:?}"),
    }
}
