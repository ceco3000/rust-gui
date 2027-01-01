use rgui_lang::{style, Length, TransformOrigin};

#[test]
fn transform_origin_percentages_preserve_length_fields_and_cascade() {
    let sheet = style! { "
        .both { transform-origin: 10% 20%; }
        .zero_x { transform-origin: 0% 50%; }
        .bottom_right { transform-origin: 100% 100%; }
        .mixed { transform-origin: -12.5% +4px; }
        .px_percent { transform-origin: 1.25px 2.5%; }
        .zero { transform-origin: 0px 0%; }
        .spaced { transform-origin:   -0.0%   -0.0px  ; }
        .repeat { transform-origin: 10% 20%; transform-origin: 30px 40%; }
        .unitless { transform-origin: 10 -4.5; }
    " };

    assert_eq!(
        sheet.rules()[0].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(10.0),
            y: Length::Percent(20.0),
        })
    );
    assert_eq!(
        sheet.rules()[1].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(0.0),
            y: Length::Percent(50.0),
        })
    );
    assert_eq!(
        sheet.rules()[2].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(100.0),
            y: Length::Percent(100.0),
        })
    );
    assert_eq!(
        sheet.rules()[3].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(-12.5),
            y: Length::Px(4.0),
        })
    );
    assert_eq!(
        sheet.rules()[4].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(1.25),
            y: Length::Percent(2.5),
        })
    );
    assert_eq!(
        sheet.rules()[5].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(0.0),
            y: Length::Percent(0.0),
        })
    );
    assert_eq!(
        sheet.rules()[6].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(0.0),
            y: Length::Px(0.0),
        })
    );
    assert_eq!(
        sheet.rules()[7].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(30.0),
            y: Length::Percent(40.0),
        })
    );
    assert_eq!(
        sheet.rules()[8].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(10.0),
            y: Length::Px(-4.5),
        })
    );
    assert_eq!(sheet.rules()[0].style.transform, None);
    match sheet.rules()[6].style.transform_origin {
        Some(TransformOrigin {
            x: Length::Percent(x),
            y: Length::Px(y),
        }) => {
            assert_eq!(x.to_bits(), 0.0_f32.to_bits());
            assert_eq!(y.to_bits(), 0.0_f32.to_bits());
        }
        other => panic!("expected normalized mixed zero, got {other:?}"),
    }
}
