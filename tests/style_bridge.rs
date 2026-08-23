//! The WGPUI-facing bridge: decompose targets into scalars, apply blended
//! values back, and the diffing rules that drive effect spawning.

use wgpui::{
    AbsoluteLength, Background, BoxShadow, DefiniteLength, Fill, Filter, Hsla, Length, Point,
    StyleRefinement, TextColor, prelude::*, px, relative,
};
use wgpui_motion::{
    Channel, Scalar, ValueMap,
    bridge::{apply_values, changed_channels, decompose},
    prelude::*,
};

fn styled_refinement(f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> StyleRefinement {
    f(StyleRefinement::default())
}

#[test]
fn decompose_reads_basic_geometry() {
    let style = styled_refinement(|s| s.w(px(120.)).h(relative(0.5)).opacity(0.7).rounded(px(8.)));

    let map = decompose(&style, 16.);
    assert_eq!(
        map.get(Scalar::Size(Axis::Horizontal)).unwrap().amount,
        120.
    );
    assert_eq!(
        map.get(Scalar::Size(Axis::Horizontal)).unwrap().unit,
        crate::Unit::Px
    );
    assert_eq!(
        map.get(Scalar::Size(Axis::Vertical)).unwrap().unit,
        crate::Unit::Fraction
    );
    assert_eq!(map.get(Scalar::Opacity).unwrap().amount, 0.7);
    assert_eq!(map.get(Scalar::Radius(Corner::TopLeft)).unwrap().amount, 8.);
}

#[test]
fn decompose_resolves_rems_through_rem_size() {
    let style = styled_refinement(|s| s.w(wgpui::rems(2.)));
    let map = decompose(&style, 20.);
    assert_eq!(map.get(Scalar::Size(Axis::Horizontal)).unwrap().amount, 40.);
}

#[test]
fn auto_lengths_are_not_decomposed() {
    let style = styled_refinement(|mut s| {
        s.size.width = Some(Length::Auto);
        s
    });
    let map = decompose(&style, 16.);
    assert!(map.get(Scalar::Size(Axis::Horizontal)).is_none());
}

#[test]
fn decompose_reads_solid_background_and_border() {
    let bg = Hsla {
        h: 0.3,
        s: 0.6,
        l: 0.4,
        a: 1.,
    };
    let border = Hsla {
        h: 0.7,
        s: 0.5,
        l: 0.5,
        a: 1.,
    };
    let style = styled_refinement(|s| s.bg(bg).border_color(border));

    let map = decompose(&style, 16.);
    assert_eq!(
        map.get(Scalar::Color(ColorSlot::Background, ColorChannel::Hue))
            .unwrap()
            .amount,
        0.3
    );
    assert_eq!(
        map.get(Scalar::Color(ColorSlot::Border, ColorChannel::Alpha))
            .unwrap()
            .amount,
        1.
    );
}

#[test]
fn decompose_reads_gradient_by_first_stop() {
    let gradient = Background {
        tag: wgpui::BackgroundTag::LinearGradient,
        param0: 90.,
        colors: [
            wgpui::GradientStop {
                color: Hsla {
                    h: 0.1,
                    s: 1.,
                    l: 0.5,
                    a: 1.,
                },
                position: 0.,
            },
            wgpui::GradientStop {
                color: Hsla {
                    h: 0.9,
                    s: 1.,
                    l: 0.5,
                    a: 0.2,
                },
                position: 1.,
            },
        ],
        ..Default::default()
    };
    let style = styled_refinement(|mut s| {
        s.background = Some(Fill::Color(gradient));
        s
    });

    let map = decompose(&style, 16.);
    assert_eq!(
        map.get(Scalar::Color(ColorSlot::Background, ColorChannel::Hue))
            .unwrap()
            .amount,
        0.1,
        "gradients are represented by their first stop"
    );
}

#[test]
fn decompose_reads_text_and_shadow_scalars() {
    let style = styled_refinement(|s| {
        s.text_color(Hsla {
            h: 0.55,
            s: 0.1,
            l: 0.95,
            a: 0.8,
        })
        .text_size(px(15.))
        .shadow(vec![BoxShadow {
            color: Hsla {
                a: 0.4,
                ..Hsla::default()
            },
            offset: Point {
                x: px(2.),
                y: px(-4.),
            },
            blur_radius: px(12.),
            spread_radius: px(3.),
        }])
    });

    let map = decompose(&style, 16.);
    assert_eq!(
        map.get(Scalar::Color(ColorSlot::Text, ColorChannel::Lightness))
            .unwrap()
            .amount,
        0.95
    );
    assert_eq!(map.get(Scalar::FontSize).unwrap().amount, 15.);
    assert_eq!(map.get(Scalar::ShadowOffsetY(0)).unwrap().amount, -4.);
    assert_eq!(map.get(Scalar::ShadowBlur(0)).unwrap().amount, 12.);
    assert_eq!(
        map.get(Scalar::Color(ColorSlot::Shadow(0), ColorChannel::Alpha))
            .unwrap()
            .amount,
        0.4
    );
}

#[test]
fn apply_values_writes_only_present_scalars() {
    let mut style = styled_refinement(|s| s.opacity(1.).w(px(50.)));

    let mut values = ValueMap::new();
    values.set(Scalar::Opacity, 0.25);

    apply_values(&mut style, &values);
    assert_eq!(style.opacity, Some(0.25));
    // Width untouched — sparse overlay semantics.
    assert_eq!(
        style.size.width,
        Some(Length::Definite(DefiniteLength::Absolute(
            AbsoluteLength::Pixels(px(50.))
        )))
    );
}

#[test]
fn apply_round_trip_preserves_values_within_epsilon() {
    let original = styled_refinement(|s| {
        s.ml(px(30.)).mt(px(10.)).opacity(0.42).bg(Hsla {
            h: 0.6,
            s: 0.5,
            l: 0.35,
            a: 1.,
        })
    });

    let values = decompose(&original, 16.);
    // The orchestrator overlays onto the frame's *target* refinement (which
    // carries every property), so replicate that here: start from a snapshot
    // of the original rather than an empty refinement.
    let mut target = original.clone();
    apply_values(&mut target, &values);

    assert_eq!(target.margin.left, original.margin.left);
    assert!((target.opacity.unwrap() - 0.42).abs() < 1e-5);

    if let Some(Fill::Color(bg)) = &target.background {
        assert!((bg.solid.h - 0.6).abs() < 1e-5);
        assert!((bg.solid.s - 0.5).abs() < 1e-5);
        assert!((bg.solid.l - 0.35).abs() < 1e-5);
        assert!((bg.solid.a - 1.).abs() < 1e-5);
    } else {
        panic!("background missing after round trip");
    }
}

#[test]
fn apply_color_channels_converge_gradients() {
    let gradient = Background {
        tag: wgpui::BackgroundTag::LinearGradient,
        colors: [
            wgpui::GradientStop {
                color: Hsla {
                    h: 0.0,
                    s: 1.,
                    l: 0.5,
                    a: 1.,
                },
                position: 0.,
            },
            wgpui::GradientStop {
                color: Hsla {
                    h: 0.5,
                    s: 1.,
                    l: 0.5,
                    a: 1.,
                },
                position: 1.,
            },
        ],
        ..Default::default()
    };

    let mut style = styled_refinement(|mut s| {
        s.background = Some(Fill::Color(gradient));
        s
    });

    let mut values = ValueMap::new();
    values.set(
        Scalar::Color(ColorSlot::Background, ColorChannel::Hue),
        0.75,
    );

    apply_values(&mut style, &values);
    if let Some(Fill::Color(bg)) = &style.background {
        assert!(
            (bg.colors[0].color.h - 0.75).abs() < 1e-5,
            "stops converge toward the animated tint"
        );
    } else {
        panic!("background vanished");
    }
}

#[test]
fn apply_blur_creates_filter_when_absent() {
    let mut style = StyleRefinement::default();
    let mut values = ValueMap::new();
    values.set(Scalar::Blur, 6.);
    apply_values(&mut style, &values);
    assert_eq!(style.filter, Some(vec![Filter::Blur(px(6.))]));
}

#[test]
fn changed_channels_groups_and_sorts() {
    let prev = Params::new().opacity(1.).width_px(100.).map().clone();
    let next = Params::new()
        .opacity(0.5)
        .width_px(200.)
        .radius_all(16.)
        .map()
        .clone();

    let changes = changed_channels(&prev, &next);
    let channels: Vec<Channel> = changes.iter().map(|(c, _)| *c).collect();

    assert_eq!(channels, vec![Channel::Layout, Channel::Effects]);

    let (_, effects) = changes
        .iter()
        .find(|(c, _)| *c == Channel::Effects)
        .unwrap();
    assert!(effects.contains(&Scalar::Opacity));
    assert!(effects.contains(&Scalar::Radius(Corner::TopLeft)));
}

#[test]
fn changed_channels_ignores_equal_and_reports_new_only_once() {
    let prev = Params::new().opacity(0.5).map().clone();
    let next = Params::new().opacity(0.5).width_px(80.).map().clone();

    let changes = changed_channels(&prev, &next);
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].0, Channel::Layout);
    assert_eq!(changes[0].1, vec![Scalar::Size(Axis::Horizontal)]);
}

#[test]
fn changed_channels_treats_removals_as_snap() {
    // Documented contract: scalars that disappear from the target change
    // discretely and are NOT reported for animation.
    let prev = Params::new().opacity(0.5).blur(4.).map().clone();
    let next = Params::new().map().clone();

    assert!(changed_channels(&prev, &next).is_empty());
}

#[test]
fn text_color_changes_classify_as_text_channel() {
    let prev = styled_refinement(|s| {
        s.text_color(TextColor::from(Hsla {
            h: 0.,
            s: 0.,
            l: 0.9,
            a: 1.,
        }))
    });
    let next = styled_refinement(|s| {
        s.text_color(TextColor::from(Hsla {
            h: 0.,
            s: 0.,
            l: 0.2,
            a: 1.,
        }))
    });

    let changes = changed_channels(&decompose(&prev, 16.), &decompose(&next, 16.));
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].0, Channel::Text);
}
