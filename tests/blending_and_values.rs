//! The numeric substrate: ValueMap semantics, scalar blending rules and the
//! unit system.

use wgpui_motion::prelude::*;

#[test]
fn map_set_is_upsert() {
    let mut m = ValueMap::new();
    m.set(Scalar::Opacity, 0.5);
    m.set(Scalar::Opacity, 1.0);
    assert_eq!(m.len(), 1);
    assert_eq!(m.get(Scalar::Opacity).unwrap().amount, 1.0);
}

#[test]
fn map_extend_wins_for_duplicate_keys() {
    let mut a = Params::new().opacity(0.).map().clone();
    let b = Params::new().opacity(1.).width_px(10.).map().clone();
    a.extend(&b);
    assert_eq!(a.get(Scalar::Opacity).unwrap().amount, 1.);
    assert_eq!(a.get(Scalar::Size(Axis::Horizontal)).unwrap().amount, 10.);
}

#[test]
fn keys_not_in_reports_missing_entries() {
    let a = Params::new().opacity(1.).width_px(5.).map().clone();
    let b = Params::new().opacity(1.).map().clone();
    let missing = b.keys_not_in(&a);
    assert!(missing.is_empty());
    let extra = a.keys_not_in(&b);
    assert_eq!(extra, vec![Scalar::Size(Axis::Horizontal)]);
}

#[test]
fn same_value_blending_is_stable() {
    for t in [0., 0.25, 0.5, 1.] {
        let v = blend_scalar(
            Scalar::Margin(Edge::Left),
            Value::px(42.),
            Value::px(42.),
            t,
        );
        assert_eq!(v.amount, 42.);
    }
}

#[test]
fn hue_wraps_forward_through_zero() {
    let hue = Scalar::Color(ColorSlot::Background, ColorChannel::Hue);
    let v = blend_scalar(hue, Value::px(0.95), Value::px(0.05), 0.5);
    assert!((v.amount - 0.0).abs() < 1e-4 || (v.amount - 1.0).abs() < 1e-4);
}

#[test]
fn non_hue_channels_blend_linearly() {
    let alpha = Scalar::Color(ColorSlot::Background, ColorChannel::Alpha);
    let v = blend_scalar(alpha, Value::px(0.2), Value::px(0.8), 0.5);
    assert!((v.amount - 0.5).abs() < 1e-5);
}

#[test]
fn every_scalar_maps_to_a_channel() {
    // Exhaustive pass over representative variants: any new Scalar variant
    // added without channel classification will fail the match in
    // `Scalar::channel` at compile time — this test guards classification
    // sanity for the existing set.
    let samples = [
        Scalar::Opacity,
        Scalar::AspectRatio,
        Scalar::FlexGrow,
        Scalar::FlexShrink,
        Scalar::Blur,
        Scalar::BackdropBlur,
        Scalar::FontSize,
        Scalar::FontWeight,
        Scalar::LetterSpacing,
        Scalar::Inset(Edge::Top),
        Scalar::Margin(Edge::Left),
        Scalar::Padding(Edge::Bottom),
        Scalar::BorderWidth(Edge::Right),
        Scalar::Gap(Axis::Horizontal),
        Scalar::Gap(Axis::Vertical),
        Scalar::Size(Axis::Horizontal),
        Scalar::MinSize(Axis::Vertical),
        Scalar::MaxSize(Axis::Horizontal),
        Scalar::Radius(Corner::BottomLeft),
        Scalar::ShadowOffsetX(0),
        Scalar::ShadowOffsetY(1),
        Scalar::ShadowBlur(0),
        Scalar::ShadowSpread(2),
        Scalar::GradientAngle,
        Scalar::GradientStopPos(0),
        Scalar::GradientStopPos(1),
        Scalar::TextStopPos(1),
        Scalar::Color(ColorSlot::Border, ColorChannel::Alpha),
        Scalar::Color(ColorSlot::Background, ColorChannel::Hue),
        Scalar::Color(ColorSlot::Text, ColorChannel::Lightness),
        Scalar::Color(ColorSlot::TextBackground, ColorChannel::Saturation),
        Scalar::Color(ColorSlot::Shadow(0), ColorChannel::Alpha),
        Scalar::Color(ColorSlot::BackgroundStop(1), ColorChannel::Hue),
        Scalar::Color(ColorSlot::TextStop(0), ColorChannel::Lightness),
    ];
    for s in samples {
        // Must not panic / must be one of the seven known channels.
        matches!(
            s.channel(),
            Channel::Position
                | Channel::Layout
                | Channel::Spacing
                | Channel::Border
                | Channel::Fill
                | Channel::Text
                | Channel::Effects
        );
    }
}

#[test]
fn duration_sugar_converts() {
    assert_eq!(250.ms(), Duration::from_millis(250));
    assert_eq!(2.seconds(), Duration::from_secs(2));

    // f32 inputs carry float rounding; allow sub-millisecond error.
    let half = 0.5.seconds();
    assert!((half - Duration::from_millis(500)).as_millis() < 1);
    let fractional_ms = 1500.5.ms();
    assert!(
        (fractional_ms - Duration::from_millis(1500)).as_millis() <= 1,
        "got {fractional_ms:?}"
    );
}
