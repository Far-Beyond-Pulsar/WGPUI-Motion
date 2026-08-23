//! Integration tests for the capabilities that grew out of the original
//! roadmap: multi-shadow addressing, gradient-aware per-stop interpolation,
//! design tokens, and the params surface for all of it.

use std::time::Duration;

use wgpui::{
    BoxShadow, Fill, Hsla, Point, StyleRefinement, gradient_color_stop, linear_color_stop,
    linear_gradient, px, text_gradient,
};
use wgpui_motion::bridge::{apply_values, decompose};
use wgpui_motion::prelude::*;

fn refinement(f: impl FnOnce(&mut StyleRefinement)) -> StyleRefinement {
    let mut s = StyleRefinement::default();
    f(&mut s);
    s
}

fn shadow(color: Hsla, x: f32, y: f32, blur: f32, spread: f32) -> BoxShadow {
    BoxShadow {
        color,
        offset: Point { x: px(x), y: px(y) },
        blur_radius: px(blur),
        spread_radius: px(spread),
    }
}

// --------------------------------------------------------------- multi-shadow

#[test]
fn decompose_reads_every_shadow_with_its_index() {
    let style = refinement(|s| {
        s.box_shadow = Some(vec![
            shadow(Hsla::transparent_black(), 0., 2., 4., 0.),
            shadow(Hsla::transparent_black(), 1., 1., 30., 2.),
        ]);
    });

    let map = decompose(&style, 16.);
    assert_eq!(map.get(Scalar::ShadowBlur(0)).unwrap().amount, 4.);
    assert_eq!(map.get(Scalar::ShadowBlur(1)).unwrap().amount, 30.);
    assert_eq!(map.get(Scalar::ShadowOffsetY(0)).unwrap().amount, 2.);
    assert_eq!(map.get(Scalar::ShadowOffsetX(1)).unwrap().amount, 1.);
    // Shadow colors classify as Effects regardless of index.
    assert_eq!(
        Scalar::Color(ColorSlot::Shadow(3), ColorChannel::Alpha).channel(),
        Channel::Effects
    );
}

#[test]
fn apply_values_routes_by_shadow_index() {
    let mut style = refinement(|s| {
        s.box_shadow = Some(vec![shadow(Hsla::transparent_black(), 0., 0., 4., 0.)]);
    });

    let mut values = ValueMap::new();
    values.set(Scalar::ShadowBlur(1), 24.);
    values.set(
        Scalar::Color(ColorSlot::Shadow(1), ColorChannel::Alpha),
        Value::px(0.75),
    );
    apply_values(&mut style, &values);

    let shadows = style.box_shadow.as_ref().unwrap();
    assert_eq!(shadows[0].blur_radius, px(4.), "shadow[0] untouched");
    assert_eq!(shadows[1].blur_radius, px(24.));
    assert!((shadows[1].color.a - 0.75).abs() < 1e-5);
}

#[test]
fn shadow_slot_grows_from_transparent_when_none_declared() {
    let mut style = StyleRefinement::default();
    let mut values = ValueMap::new();
    values.set(Scalar::ShadowBlur(0), 18.);
    apply_values(&mut style, &values);

    let shadows = style.box_shadow.as_ref().unwrap();
    assert_eq!(shadows.len(), 1, "one transparent seed is materialized");
    assert_eq!(shadows[0].blur_radius, px(18.));
    assert!(shadows[0].color.is_transparent(), "seed starts invisible");
}

#[test]
fn shadow_slot_extends_by_duplicating_last_existing() {
    let base = Hsla {
        a: 0.5,
        ..Hsla::default()
    };
    let mut style = refinement(|s| {
        s.box_shadow = Some(vec![shadow(base, 0., 6., 10., 0.)]);
    });

    let mut values = ValueMap::new();
    values.set(Scalar::ShadowSpread(2), 8.);
    apply_values(&mut style, &values);

    let shadows = style.box_shadow.as_ref().unwrap();
    assert_eq!(shadows.len(), 3);
    // Grown entries inherit the last known look...
    assert!((shadows[1].color.a - 0.5).abs() < 1e-5);
    assert_eq!(shadows[1].blur_radius, px(10.));
    // ...while only the addressed field changes.
    assert_eq!(shadows[2].spread_radius, px(8.));
}

#[test]
fn shadow_params_record_indexed_scalars() {
    let p = Params::new().shadow_at(1, |s| s.blur(24.).alpha(0.5).offset_y(-3.));

    assert_eq!(p.get(Scalar::ShadowBlur(1)).map(|v| v.amount), Some(24.));
    assert_eq!(p.get(Scalar::ShadowOffsetY(1)).map(|v| v.amount), Some(-3.));
    assert_eq!(
        p.get(Scalar::Color(ColorSlot::Shadow(1), ColorChannel::Alpha))
            .map(|v| v.amount),
        Some(0.5)
    );
    // Flat methods still address index 0.
    let flat = Params::new().shadow_blur(9.);
    assert_eq!(flat.get(Scalar::ShadowBlur(0)).map(|v| v.amount), Some(9.));
}

// ------------------------------------------------------------ gradient stops

fn gradient_style(angle: f32, from: Hsla, from_pos: f32, to: Hsla, to_pos: f32) -> StyleRefinement {
    refinement(move |s| {
        s.background = Some(Fill::Color(linear_gradient(
            angle,
            gradient_color_stop(from, from_pos),
            gradient_color_stop(to, to_pos),
        )));
    })
}

#[test]
fn decompose_emits_per_stop_channels_positions_and_angle() {
    let style = gradient_style(
        120.,
        Hsla {
            h: 0.2,
            s: 0.8,
            l: 0.6,
            a: 1.,
        },
        0.1,
        Hsla {
            h: 0.7,
            s: 0.5,
            l: 0.4,
            a: 0.9,
        },
        0.85,
    );

    let map = decompose(&style, 16.);
    assert_eq!(map.get(Scalar::GradientAngle).unwrap().amount, 120.);
    assert_eq!(
        map.get(Scalar::Color(
            ColorSlot::BackgroundStop(0),
            ColorChannel::Hue
        ))
        .unwrap()
        .amount,
        0.2
    );
    assert_eq!(
        map.get(Scalar::Color(
            ColorSlot::BackgroundStop(1),
            ColorChannel::Hue
        ))
        .unwrap()
        .amount,
        0.7
    );
    assert_eq!(
        map.get(Scalar::Color(
            ColorSlot::BackgroundStop(1),
            ColorChannel::Alpha
        ))
        .unwrap()
        .amount,
        0.9
    );
    assert_eq!(map.get(Scalar::GradientStopPos(0)).unwrap().amount, 0.1);
    assert_eq!(map.get(Scalar::GradientStopPos(1)).unwrap().amount, 0.85);
}

#[test]
fn solid_fills_do_not_decompose_stops() {
    let style = refinement(|s| {
        s.background = Some(Fill::Color(Hsla::default().into()));
    });
    let map = decompose(&style, 16.);
    assert!(map.get(Scalar::GradientAngle).is_none());
    assert!(
        map.get(Scalar::Color(
            ColorSlot::BackgroundStop(0),
            ColorChannel::Hue
        ))
        .is_none()
    );
}

#[test]
fn stop_params_write_only_their_own_stop() {
    let hue = |h: f32| Hsla {
        h,
        ..Hsla::default()
    };
    let mut style = gradient_style(90., hue(0.1), 0., hue(0.9), 1.);

    let p = Params::new().stop_at(1, |s| s.hue(0.35).position(0.6));
    apply_values(&mut style, p.map());

    let Fill::Color(bg) = style.background.as_ref().unwrap();
    assert!(
        (bg.colors[0].color.h - 0.1).abs() < 1e-5,
        "stop 0 untouched"
    );
    assert!((bg.colors[1].color.h - 0.35).abs() < 1e-5);
    assert!((bg.colors[0].position - 0.).abs() < 1e-5);
    assert!((bg.colors[1].position - 0.6).abs() < 1e-5);
}

#[test]
fn legacy_bg_params_still_converge_all_stops() {
    let hue = |h: f32| Hsla {
        h,
        ..Hsla::default()
    };
    let mut style = gradient_style(90., hue(0.1), 0., hue(0.9), 1.);

    let p = Params::new().bg_hue(0.5);
    apply_values(&mut style, p.map());

    let Fill::Color(bg) = style.background.as_ref().unwrap();
    assert!((bg.colors[0].color.h - 0.5).abs() < 1e-5);
    assert!((bg.colors[1].color.h - 0.5).abs() < 1e-5);
    assert!((bg.solid.h - 0.5).abs() < 1e-5);
}

#[test]
fn gradient_angle_is_animatable() {
    let mut style = gradient_style(0., Hsla::default(), 0., Hsla::default(), 1.);

    let mut values = ValueMap::new();
    values.set(Scalar::GradientAngle, 270.);
    apply_values(&mut style, &values);

    let Fill::Color(bg) = style.background.as_ref().unwrap();
    assert!((bg.param0 - 270.).abs() < 1e-4);
}

#[test]
fn text_gradient_stops_are_addressable() {
    // Explicit alphas so the assertions never depend on Hsla::default().
    let hue = |h: f32| Hsla {
        h,
        s: 0.,
        l: 0.,
        a: 1.,
    };
    let mut style = refinement(move |s| {
        let color = text_gradient(
            90.,
            linear_color_stop(hue(0.1), 0.),
            linear_color_stop(hue(0.8), 1.),
        );
        let text = s.text.get_or_insert_with(Default::default);
        text.color = Some(color);
    });

    let p = Params::new().text_stop_at(1, |s| s.alpha(0.25).position(0.7));
    apply_values(&mut style, p.map());

    let color = style.text.as_ref().unwrap().color.as_ref().unwrap();
    assert!(
        (color.colors[0].color.a - 1.).abs() < 1e-5,
        "stop 0 untouched"
    );
    assert!((color.colors[1].color.a - 0.25).abs() < 1e-5);
    assert!((color.colors[1].percentage - 0.7).abs() < 1e-5);
}

#[test]
fn hue_wrapping_applies_to_gradient_stops_too() {
    let blended = blend_scalar(
        Scalar::Color(ColorSlot::BackgroundStop(1), ColorChannel::Hue),
        Value::px(0.95),
        Value::px(0.05),
        0.5,
    );
    // Shortest arc passes through 0.0, not back through 0.5.
    assert!((blended.amount - 0.0).abs() < 1e-4 || (blended.amount - 1.0).abs() < 1e-4);
}

// ------------------------------------------------------------------- tokens

#[test]
fn transition_token_applies_spring_to_every_channel() {
    let t = Transition::token(MotionToken::SpatialNormal);
    for channel in [
        Channel::Position,
        Channel::Layout,
        Channel::Spacing,
        Channel::Border,
        Channel::Fill,
        Channel::Text,
        Channel::Effects,
    ] {
        let timing = t.timing_for(channel);
        assert!(
            timing.spring().is_some(),
            "{channel:?} must carry the token spring"
        );
        assert!(
            timing.duration() > Duration::ZERO,
            "{channel:?} must have a settle bound"
        );
    }
}

#[test]
fn mass_spring_constructor_produces_working_spring() {
    let spring = Spring::mass_spring(2., 0.8, 250.);
    assert!((spring.mass - 2.).abs() < 1e-5);

    let mut fx = Springy::new(
        Params::new().opacity(0.).map(),
        Params::new().opacity(1.),
        spring,
    );
    let mut out = ValueMap::new();
    for _ in 0..400 {
        fx.tick(Duration::from_millis(16), &mut out);
    }
    let final_a = out.get(Scalar::Opacity).unwrap().amount;
    assert!((final_a - 1.).abs() < 0.01, "mass spring must converge");
}

// ------------------------------------------------------------------ presets

#[test]
fn exit_presets_fade_to_hidden_pose() {
    let mut out = ValueMap::new();
    let mut fx = TimelineEffect::new(presets::fade_out(Duration::from_millis(100)));
    fx.tick(Duration::from_millis(100), &mut out);
    let opacity = out.get(Scalar::Opacity).unwrap().amount;
    assert!(
        opacity < 0.01,
        "fade_out must end transparent, got {opacity}"
    );
}
