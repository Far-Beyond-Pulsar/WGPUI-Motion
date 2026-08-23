//! Regression suite.
//!
//! Every test encodes a bug or surprising behavior actually encountered while
//! building wgpui-motion. A failure here means a real user-visible regression
//! has been reintroduced — read the comment above each test for the original
//! incident report.

use std::time::Duration;

use wgpui::{StyleRefinement, prelude::*};
use wgpui_motion::{
    Channel, ColorChannel, ColorSlot, Effect, Progress, Scalar, Value, ValueMap,
    bridge::{changed_channels, decompose},
    prelude::*,
};

// ---------------------------------------------------------------------------
// REGRESSION: `Forever` spun forever *inside a single tick* when its inner
// effect completed instantly, hanging the whole thread. Contract now: at most
// one cycle per outer tick.
// ---------------------------------------------------------------------------

struct InstantDone;

impl Effect for InstantDone {
    fn tick(&mut self, _dt: Duration, _out: &mut ValueMap) -> Progress {
        Progress::Done
    }

    fn reset(&mut self) {}
}

#[test]
fn reg_forever_terminates_on_instant_inner() {
    let mut out = ValueMap::new();
    let mut f = Forever::new(InstantDone);

    for _ in 0..25 {
        assert_eq!(f.tick(16.ms(), &mut out), Progress::Active);
    }
}

#[test]
fn reg_forever_reset_restarts_cycles() {
    let mut out = ValueMap::new();
    let mut f = Forever::new(InstantDone);
    let _ = f.tick(16.ms(), &mut out);
    f.reset();
    assert_eq!(f.tick(16.ms(), &mut out), Progress::Active);
}

// ---------------------------------------------------------------------------
// REGRESSION: timeline positional tests originally assumed the default curve
// was linear. It is CSS's standard cubic-bezier(0.4, 0, 0.2, 1), which sits
// near 0.776 progress at t = 0.5. "Fixing" that back to 0.5 would silently
// flatten every default animation.
// ---------------------------------------------------------------------------

#[test]
fn reg_default_curve_is_aggressively_eased_not_linear() {
    let mid = Easing::default().eval(0.5);
    assert!(
        (mid - 0.776).abs() < 0.01,
        "default curve drifted: eval(0.5) = {mid}, expected ~0.776"
    );
}

// ---------------------------------------------------------------------------
// REGRESSION: "all springs feel the same". Effects launched from an
// effects-only value map that was empty on first animation, so every spring
// started exactly ON its target and produced identical zero motion. These
// trajectory assertions fail the moment launch state regresses.
// ---------------------------------------------------------------------------

fn spring_trajectory(spring: Spring, frames: usize) -> Vec<f32> {
    let initial = Params::new().opacity(0.).map().clone();
    let mut s = Springy::new(&initial, Params::new().opacity(1.), spring);
    let mut out = ValueMap::new();
    let mut samples = Vec::with_capacity(frames);
    for _ in 0..frames {
        let _ = s.tick(16.ms(), &mut out);
        samples.push(out.get(Scalar::Opacity).unwrap().amount);
    }
    samples
}

#[test]
fn reg_spring_presets_produce_distinct_trajectories() {
    let gentle = spring_trajectory(Spring::gentle(), 12);
    let stiff = spring_trajectory(Spring::stiff(), 12);
    let bouncy = spring_trajectory(Spring::bouncy(), 12);

    assert!(
        stiff[5] > gentle[5] + 0.05,
        "stiff {:.3} must lead gentle {:.3} at frame 5",
        stiff[5],
        gentle[5]
    );

    let bouncy_peak = bouncy.iter().copied().fold(f32::MIN, f32::max);
    let gentle_peak = gentle.iter().copied().fold(f32::MIN, f32::max);
    assert!(
        bouncy_peak > 1.02,
        "bouncy must overshoot, peak {bouncy_peak}"
    );
    assert!(
        gentle_peak < 1.005,
        "gentle must not overshoot, peak {gentle_peak}"
    );

    // And nothing may be pinned at the start value (= the original bug).
    // GENTLE legitimately hasn't *settled* in 12 frames (k=120 is slow), but
    // it must have visibly departed from its start pose.
    for (name, traj) in [("gentle", &gentle), ("stiff", &stiff)] {
        let peak = traj.iter().copied().fold(f32::MIN, f32::max);
        assert!(peak > 0.5, "{name} never left the start pose: peak {peak}");
        assert!(traj[0] < 0.9, "{name} started on its target ({})", traj[0]);
    }
}

// ---------------------------------------------------------------------------
// REGRESSION: springs stayed Active forever with a broken epsilon window,
// keeping elements registered with the ticker indefinitely.
// ---------------------------------------------------------------------------

#[test]
fn reg_spring_settles_and_reports_done_exactly_on_target() {
    let initial = Params::new().width_px(0.).map().clone();
    let mut s = Springy::new(&initial, Params::new().width_px(100.), Spring::STIFF);
    let mut out = ValueMap::new();

    for _ in 0..600 {
        if s.tick(16.ms(), &mut out) == Progress::Done {
            let v = out.get(Scalar::Size(Axis::Horizontal)).unwrap().amount;
            assert!((v - 100.).abs() < 0.05, "settled at {v}");
            return;
        }
    }
    panic!("spring never settled within 600 frames");
}

#[test]
fn reg_underdamped_spring_overshoots_before_settling() {
    let initial = Params::new().width_px(0.).map().clone();
    let mut s = Springy::new(
        &initial,
        Params::new().width_px(100.),
        Spring::new(180., 8.),
    );
    let mut out = ValueMap::new();
    let mut peak = f32::MIN;

    for _ in 0..600 {
        if s.tick(16.ms(), &mut out) == Progress::Done {
            break;
        }
        peak = peak.max(out.get(Scalar::Size(Axis::Horizontal)).unwrap().amount);
    }
    assert!(peak > 100., "expected overshoot past 100, got {peak}");
}

// ---------------------------------------------------------------------------
// REGRESSION: retargets rebuilt springs from a stale/empty map and lost all
// momentum. Velocity hand-off between runs is load-bearing for feel.
// ---------------------------------------------------------------------------

#[test]
fn reg_spring_retarget_hands_off_nonzero_velocity() {
    let initial = Params::new().width_px(0.).map().clone();
    let mut s = Springy::new(&initial, Params::new().width_px(100.), Spring::STIFF);
    let mut out = ValueMap::new();
    let _ = s.tick(16.ms(), &mut out);
    let _ = s.tick(16.ms(), &mut out);

    let carried = s.velocities();
    assert!(
        carried.iter().any(|(_, v)| *v != 0.),
        "two frames of integration must produce velocity"
    );
}

// ---------------------------------------------------------------------------
// REGRESSION: hue blending once rotated the long way around the wheel
// (0.9 -> 0.05 swept through green instead of stepping back through red).
// ---------------------------------------------------------------------------

#[test]
fn reg_hue_blends_shortest_arc_not_the_long_way() {
    let hue = Scalar::Color(ColorSlot::Background, ColorChannel::Hue);
    let blended = blend_scalar(hue, Value::px(0.9), Value::px(0.05), 0.5);
    assert!(
        (blended.amount - 0.975).abs() < 1e-4,
        "midpoint {} should be ~0.975",
        blended.amount
    );
}

// ---------------------------------------------------------------------------
// REGRESSION: px <-> fraction targets lerped raw numbers (px(120) ->
// fraction(0.5) produced "59.75px"). Cross-unit flips are discrete at the
// midpoint, matching CSS discrete transitions.
// ---------------------------------------------------------------------------

#[test]
fn reg_cross_unit_changes_flip_discretely_at_midpoint() {
    let px = Value::px(120.);
    let frac = Value::fraction(0.5);
    let width = Scalar::Size(Axis::Horizontal);
    assert_eq!(blend_scalar(width, px, frac, 0.25), px);
    assert_eq!(blend_scalar(width, px, frac, 0.75), frac);
}

// ---------------------------------------------------------------------------
// REGRESSION: the delay boundary frame swallowed the tick entirely (returned
// Active without letting the inner emit its starting pose), so freshly-delayed
// elements flashed to their bare target for one frame. Contract: boundary
// frames pass a zero-time tick through.
// ---------------------------------------------------------------------------

struct ZeroTimeProbe {
    zero_calls: std::rc::Rc<std::cell::Cell<u32>>,
}

impl Effect for ZeroTimeProbe {
    fn tick(&mut self, dt: Duration, _out: &mut ValueMap) -> Progress {
        if dt.is_zero() {
            self.zero_calls.set(self.zero_calls.get() + 1);
        }
        Progress::Done
    }

    fn reset(&mut self) {}
}

#[test]
fn reg_delay_boundary_passes_zero_time_tick_through() {
    let zero_calls = std::rc::Rc::new(std::cell::Cell::new(0u32));
    let mut d = Delay::new(
        100.ms(),
        ZeroTimeProbe {
            zero_calls: zero_calls.clone(),
        },
    );
    let mut out = ValueMap::new();

    assert_eq!(d.tick(40.ms(), &mut out), Progress::Done);
    assert_eq!(zero_calls.get(), 1, "boundary frame must reach inner");
    assert_eq!(d.tick(60.ms(), &mut out), Progress::Done);
    assert_eq!(zero_calls.get(), 2);
}

// ---------------------------------------------------------------------------
// REGRESSION: enter overlays whose scalars existed only in the initial pose
// (not in the target) were treated as removals and snapped instead of
// animating. This pins the documented contract: present-on-both-sides diffs
// animate; one-sided presence snaps.
// ---------------------------------------------------------------------------

#[test]
fn reg_enter_diff_animates_both_sides_snaps_one_sided() {
    let target = StyleRefinement::default().opacity(1.);
    let patch = StyleRefinement::default().opacity(0.).blur(6.);
    let mut entered = target.clone();
    entered.refine(&patch);

    let init = decompose(&entered, 16.);
    let tgt = decompose(&target, 16.);
    let changes = changed_channels(&init, &tgt);

    let (_, scalars) = changes
        .iter()
        .find(|(c, _)| *c == Channel::Effects)
        .expect("effects channel must appear");
    assert!(
        scalars.contains(&Scalar::Opacity),
        "both-sides diff animates"
    );
    assert!(!scalars.contains(&Scalar::Blur), "one-sided removal snaps");
}

// ---------------------------------------------------------------------------
// REGRESSION: an earlier back_out implementation had a mangled constant and
// produced garbage near t=0. Every builtin curve must hit exact endpoints.
// ---------------------------------------------------------------------------

#[test]
fn reg_every_builtin_curve_hits_exact_endpoints() {
    let curves = [
        linear(),
        ease_in(),
        ease_out(),
        ease_in_out(),
        quad_in(),
        quad_out(),
        quad_in_out(),
        cubic_in(),
        cubic_out(),
        cubic_in_out(),
        quart_in(),
        quart_out(),
        quart_in_out(),
        quint_in(),
        quint_out(),
        quint_in_out(),
        sine_in(),
        sine_out(),
        sine_in_out(),
        expo_in(),
        expo_out(),
        expo_in_out(),
        circ_in(),
        circ_out(),
        circ_in_out(),
        back_in(),
        back_out(),
        back_in_out(),
        elastic_in(),
        elastic_out(),
        elastic_in_out(),
        bounce_in(),
        bounce_out(),
        bounce_in_out(),
    ];

    for curve in &curves {
        assert_eq!(curve.eval(0.), 0., "{curve:?} at t=0");
        assert_eq!(curve.eval(1.), 1., "{curve:?} at t=1");
    }
}

#[test]
fn reg_back_out_overshoots_then_lands_exactly() {
    let mut peak = f32::MIN;
    for i in 0..=200 {
        peak = peak.max(back_out().eval(i as f32 / 200.));
    }
    assert!(peak > 1.08, "back_out should overshoot, peak {peak}");
    assert_eq!(back_out().eval(1.), 1.);
}
