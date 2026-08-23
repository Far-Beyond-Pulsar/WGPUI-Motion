use std::time::Duration;

use crate::{Progress, easing::Easing, params::Params, value::ValueMap};

use super::{Effect, blend_maps};

/// Interpolate a set of parameters from captured start values to targets on a
/// timing curve.
///
/// The `from` snapshot is taken when the tween is constructed; the motion
/// orchestrator rebuilds tweens from live values on retarget, which yields
/// CSS-identical interruption semantics.
pub struct Tween {
    from: ValueMap,
    to: ValueMap,
    duration: Duration,
    easing: Easing,
    elapsed: Duration,
}

impl Tween {
    /// Create a tween from `from` toward `to`.
    pub fn new(from: &ValueMap, to: Params, duration: Duration, easing: Easing) -> Self {
        Self {
            from: from.clone(),
            to: to.map().clone(),
            duration: duration.max(Duration::from_millis(1)),
            easing,
            elapsed: Duration::ZERO,
        }
    }

    #[cfg(test)]
    pub(crate) fn raw(from: &ValueMap, to: &ValueMap, duration: Duration, easing: Easing) -> Self {
        Self {
            from: from.clone(),
            to: to.clone(),
            duration: duration.max(Duration::from_millis(1)),
            easing,
            elapsed: Duration::ZERO,
        }
    }

    /// Normalized progress after construction-time elapsed.
    pub fn progress(&self) -> f32 {
        (self.elapsed.as_secs_f32() / self.duration.as_secs_f32()).min(1.)
    }
}

impl Effect for Tween {
    fn tick(&mut self, dt: Duration, out: &mut ValueMap) -> Progress {
        self.elapsed += dt;
        let t = self.progress();
        blend_maps(&self.from, &self.to, self.easing.eval(t), out);
        if t >= 1. {
            Progress::Done
        } else {
            Progress::Active
        }
    }

    fn reset(&mut self) {
        self.elapsed = Duration::ZERO;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::{LayoutParams, VisualParams};
    use crate::{
        params::Params,
        time::DurationExt,
        value::{Axis, Scalar},
    };

    #[test]
    fn tween_reaches_targets_exactly() {
        let from = Params::new().opacity(0.).map().clone();
        let mut tw = Tween::raw(
            &from,
            &Params::new().opacity(1.).map().clone(),
            100.ms(),
            Easing::Linear,
        );
        let mut out = ValueMap::new();

        assert_eq!(tw.tick(50.ms(), &mut out), Progress::Active);
        assert!((out.get(Scalar::Opacity).unwrap().amount - 0.5).abs() < 1e-5);

        assert_eq!(tw.tick(50.ms(), &mut out), Progress::Done);
        assert!((out.get(Scalar::Opacity).unwrap().amount - 1.).abs() < 1e-5);
    }

    #[test]
    fn overshoot_curves_extrapolate() {
        let from = Params::new().width_px(0.).map().clone();
        let mut tw = Tween::raw(
            &from,
            &Params::new().width_px(100.).map().clone(),
            100.ms(),
            crate::easing::back_out(),
        );
        let mut out = ValueMap::new();
        let _ = tw.tick(70.ms(), &mut out);
        assert!(out.get(Scalar::Size(Axis::Horizontal)).unwrap().amount > 90.);
    }

    #[test]
    fn reset_replays_from_start() {
        let from = Params::new().opacity(0.).map().clone();
        let mut tw = Tween::raw(
            &from,
            &Params::new().opacity(1.).map().clone(),
            100.ms(),
            Easing::Linear,
        );
        let mut out = ValueMap::new();
        let _ = tw.tick(100.ms(), &mut out);
        tw.reset();
        let _ = tw.tick(25.ms(), &mut out);
        assert!((out.get(Scalar::Opacity).unwrap().amount - 0.25).abs() < 1e-5);
    }
}
