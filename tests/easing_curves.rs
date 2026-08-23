//! The easing curve library: endpoint exactness, monotonicity for the
//! standard families, and the custom cubic-bezier solver.

use wgpui_motion::prelude::*;

fn sample(curve: &Easing, n: usize) -> Vec<f32> {
    (0..=n).map(|i| curve.eval(i as f32 / n as f32)).collect()
}

#[test]
fn linear_is_identity() {
    let s = sample(&linear(), 10);
    for (i, v) in s.iter().enumerate() {
        assert!((v - i as f32 / 10.).abs() < 1e-6);
    }
}

#[test]
fn ease_out_families_sit_above_linear() {
    // Out-curves front-load progress: at t = 0.25 they must be past 0.25.
    for curve in [ease_out(), quad_out(), cubic_out(), expo_out(), circ_out()] {
        assert!(curve.eval(0.25) > 0.25, "{curve:?}");
    }
}

#[test]
fn ease_in_families_sit_below_linear() {
    for curve in [ease_in(), quad_in(), cubic_in(), expo_in(), circ_in()] {
        assert!(curve.eval(0.25) < 0.25, "{curve:?}");
    }
}

#[test]
fn in_out_curves_pass_through_half() {
    for curve in [
        ease_in_out(),
        quad_in_out(),
        cubic_in_out(),
        quart_in_out(),
        quint_in_out(),
        sine_in_out(),
        expo_in_out(),
        circ_in_out(),
        back_in_out(),
        elastic_in_out(),
        bounce_in_out(),
    ] {
        let mid = curve.eval(0.5);
        assert!(
            (mid - 0.5).abs() < 0.02,
            "{curve:?} at midpoint = {mid}"
        );
    }
}

#[test]
fn css_standard_curves_match_reference_values() {
    // Reference values from CSS easing implementations.
    let ease = cubic_bezier(0.25, 0.1, 0.25, 1.);
    assert!((ease.eval(0.5) - 0.8024).abs() < 0.01);

    let in_out_sine_material = cubic_bezier(0.42, 0., 0.58, 1.);
    assert!((in_out_sine_material.eval(0.5) - 0.5).abs() < 0.01);
}

#[test]
fn bezier_solver_converges_across_the_domain() {
    let e = cubic_bezier(0.68, -0.55, 0.265, 1.55); // aggressive back-like
    for i in 0..=100 {
        let t = i as f32 / 100.;
        let _ = e.eval(t); // must not NaN or diverge
        assert!(e.eval(t).is_finite());
    }
}

#[test]
fn custom_closures_are_supported() {
    let e = Easing::custom(|t| t * t);
    assert_eq!(e.eval(0.5), 0.25);
}

#[test]
fn curves_are_monotonic_non_decreasing() {
    for curve in [
        linear(),
        ease_in(),
        ease_out(),
        ease_in_out(),
        quad_in_out(),
        cubic_in_out(),
        expo_in_out(),
        circ_in_out(),
    ] {
        let s = sample(&curve, 100);
        for w in s.windows(2) {
            assert!(w[1] >= w[0] - 1e-4, "{curve:?} dipped at {:?}", w);
        }
    }
}
