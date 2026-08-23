//! Tween and timeline behavior: interruption, replay, hold/wrap/alternate
//! semantics and per-channel timing resolution.

use std::time::Duration;

use wgpui_motion::prelude::*;

fn linear_tween(from: f32, to: f32, duration: Duration) -> Tween {
    let from_map = Params::new().opacity(from).map().clone();
    Tween::new(&from_map, Params::new().opacity(to), duration, linear())
}

#[test]
fn tween_interpolates_monotonically() {
    let mut tw = linear_tween(0., 1., 100.ms());
    let mut out = ValueMap::new();
    let mut last = -1.;

    loop {
        match tw.tick(10.ms(), &mut out) {
            Progress::Active => {
                let v = out.get(Scalar::Opacity).unwrap().amount;
                assert!(v > last, "progress went backwards: {last} -> {v}");
                last = v;
            }
            Progress::Done => break,
        }
    }

    assert!((out.get(Scalar::Opacity).unwrap().amount - 1.).abs() < 1e-5);
}

#[test]
fn tween_is_exact_on_large_frames() {
    // One giant frame (tab was hidden) must land exactly on target, never
    // overshoot into garbage.
    let mut tw = linear_tween(0., 1., 60.ms());
    let mut out = ValueMap::new();
    assert_eq!(tw.tick(Duration::from_secs(5), &mut out), Progress::Done);
    assert_eq!(out.get(Scalar::Opacity).unwrap().amount, 1.);
}

#[test]
fn overshoot_curves_extrapolate_then_land() {
    let from = Params::new().width_px(0.).map().clone();
    let mut tw = Tween::new(
        &from,
        Params::new().width_px(100.),
        100.ms(),
        back_out(),
    );
    let mut out = ValueMap::new();

    let mut peak = f32::MIN;
    loop {
        if tw.tick(5.ms(), &mut out) == Progress::Done {
            break;
        }
        peak = peak.max(out.get(Scalar::Size(Axis::Horizontal)).unwrap().amount);
    }
    assert!(peak > 100., "back_out must extrapolate past target ({peak})");
    assert_eq!(out.get(Scalar::Size(Axis::Horizontal)).unwrap().amount, 100.);
}

// ---------------------------------------------------------------------------
// Timeline semantics
// ---------------------------------------------------------------------------

fn two_key_timeline(mode: impl FnOnce(Timeline) -> Timeline) -> Timeline {
    mode(Timeline::new(100.ms()).curve(linear()))
        .key(0.0, Params::new().opacity(0.))
        .key(1.0, Params::new().opacity(1.))
}

#[test]
fn finite_timeline_holds_final_pose_after_done() {
    let tl = two_key_timeline(|t| t);
    let mut fx = TimelineEffect::new(tl);
    let mut out = ValueMap::new();

    assert_eq!(fx.tick(120.ms(), &mut out), Progress::Done);
    // The Done tick still emits the held final pose.
    assert_eq!(out.get(Scalar::Opacity).unwrap().amount, 1.);
}

#[test]
fn timeline_samples_hold_first_pose_before_first_key_time() {
    // First key at 0.4: before that point the first pose is held.
    let tl = Timeline::new(100.ms())
        .curve(linear())
        .key(0.4, Params::new().opacity(0.2))
        .key(1.0, Params::new().opacity(1.));

    let mut fx = TimelineEffect::new(tl);
    let mut out = ValueMap::new();
    fx.tick(20.ms(), &mut out);
    assert!((out.get(Scalar::Opacity).unwrap().amount - 0.2).abs() < 1e-5);
}

#[test]
fn single_key_timeline_holds_that_value() {
    let tl = Timeline::new(50.ms()).key(0.3, Params::new().opacity(0.7));
    let mut fx = TimelineEffect::new(tl);
    let mut out = ValueMap::new();
    let _ = fx.tick(25.ms(), &mut out);
    assert!((out.get(Scalar::Opacity).unwrap().amount - 0.7).abs() < 1e-5);
}

#[test]
fn empty_timeline_produces_no_output_and_finishes() {
    let mut fx = TimelineEffect::new(Timeline::new(50.ms()));
    let mut out = ValueMap::new();
    assert_eq!(fx.tick(60.ms(), &mut out), Progress::Done);
    assert!(out.is_empty());
}

#[test]
fn times_mode_finishes_after_n_cycles() {
    let tl = two_key_timeline(|t| t.repeat(2));
    let mut fx = TimelineEffect::new(tl);
    let mut out = ValueMap::new();

    assert_eq!(fx.tick(150.ms(), &mut out), Progress::Active); // mid cycle 2
    assert_eq!(fx.tick(100.ms(), &mut out), Progress::Done); // cycle 2 over
}

#[test]
fn alternate_reverses_on_odd_iterations() {
    let tl = two_key_timeline(|t| t.alternate_looping());
    let mut fx = TimelineEffect::new(tl);
    let mut out = ValueMap::new();

    // 125ms into a ping-pong: iteration 1 (reverse leg) at local 0.75.
    fx.tick(125.ms(), &mut out);
    let v = out.get(Scalar::Opacity).unwrap().amount;
    assert!((v - 0.75).abs() < 1e-4, "got {v}");
}

// ---------------------------------------------------------------------------
// Per-channel timing (regression guard for the "channel timing does nothing"
// report — overrides must actually resolve per channel).
// ---------------------------------------------------------------------------

#[test]
fn channel_overrides_change_effective_timing() {
    let t = Transition::new(140.ms())
        .colors(Duration::from_millis(900))
        .effects(Spring::snappy());

    let base = t.timing_for(Channel::Layout);
    let fill = t.timing_for(Channel::Fill);
    let effects = t.timing_for(Channel::Effects);

    assert_eq!(base.duration(), Duration::from_millis(140));
    assert_eq!(fill.duration(), Duration::from_millis(900));
    assert!(effects.spring().is_some(), "effects channel must be springy");
    assert!(
        fill.duration() != base.duration(),
        "overrides must differ from primary or the feature is dead"
    );
}

#[test]
fn transition_all_applies_to_every_channel() {
    let t = Transition::spring(Spring::gentle());
    for channel in [
        Channel::Position,
        Channel::Layout,
        Channel::Spacing,
        Channel::Border,
        Channel::Fill,
        Channel::Text,
        Channel::Effects,
    ] {
        assert!(
            t.timing_for(channel).spring().is_some(),
            "{channel:?} missed by Transition::all"
        );
    }
}
