use std::time::Duration;

use crate::{
    Progress,
    params::Params,
    spring::Spring,
    value::{Scalar, Value, ValueMap},
};

use super::Effect;

#[derive(Clone, Copy)]
struct SpringState {
    cur: f32,
    vel: f32,
}

/// Drive each parameter with an independent physical spring.
///
/// Every scalar carries its own position *and velocity*, so interrupting a
/// springy effect and retargeting preserves momentum — the defining feel of
/// spring-based UI motion.
pub struct Springy {
    targets: Vec<(Scalar, Value)>,
    states: Vec<SpringState>,
    spring: Spring,
    settled: bool,
}

impl Springy {
    /// Create springs from `initial` toward `to`.
    pub fn new(initial: &ValueMap, to: Params, spring: Spring) -> Self {
        Self::with_velocities(initial, to, spring, &[])
    }

    /// Create springs, seeding velocities from a previous run so retargets
    /// keep their momentum. Velocities match by scalar; unmatched scalars
    /// start at rest.
    pub fn with_velocities(
        initial: &ValueMap,
        to: Params,
        spring: Spring,
        velocities: &[(Scalar, f32)],
    ) -> Self {
        let mut targets = Vec::with_capacity(to.map().len());
        let mut states = Vec::with_capacity(to.map().len());

        for (scalar, target) in to.map().iter() {
            let from = initial.get(scalar);
            // Cross-unit changes cannot be sprung smoothly; they snap.
            let compatible = from.is_some_and(|v| v.unit == target.unit);
            let vel = if compatible {
                velocities
                    .iter()
                    .find(|(s, _)| *s == scalar)
                    .map(|(_, v)| *v)
                    .unwrap_or(0.)
            } else {
                0.
            };
            let cur = if compatible {
                from.unwrap().amount
            } else {
                target.amount
            };
            states.push(SpringState { cur, vel });
            targets.push((scalar, target));
        }

        Self {
            targets,
            states,
            spring,
            settled: false,
        }
    }

    /// Current velocities for handing to a replacement effect on retarget.
    pub fn velocities(&self) -> Vec<(Scalar, f32)> {
        self.targets
            .iter()
            .zip(&self.states)
            .map(|((scalar, _), state)| (*scalar, state.vel))
            .collect()
    }
}

impl Effect for Springy {
    fn tick(&mut self, dt: Duration, out: &mut ValueMap) -> Progress {
        if self.settled {
            return Progress::Done;
        }

        let dt_secs = dt.as_secs_f32().min(0.25);
        let mut remaining = dt_secs;
        const MAX_STEP: f32 = 1. / 240.;
        while remaining > 0. {
            let h = remaining.min(MAX_STEP);
            remaining -= h;
            for ((_, target), state) in self.targets.iter().zip(&mut self.states) {
                let accel = (self.spring.stiffness * (target.amount - state.cur)
                    - self.spring.damping * state.vel)
                    / self.spring.mass;
                state.vel += accel * h;
                state.cur += state.vel * h;
            }
        }

        for ((scalar, target), state) in self.targets.iter().zip(&self.states) {
            out.set(
                *scalar,
                Value {
                    unit: target.unit,
                    amount: state.cur,
                },
            );
        }

        let settled = self
            .targets
            .iter()
            .zip(&self.states)
            .all(|((_, target), state)| {
                (target.amount - state.cur).abs() < 0.001 && state.vel.abs() < 0.01
            });

        if settled {
            self.settled = true;
            Progress::Done
        } else {
            Progress::Active
        }
    }

    fn reset(&mut self) {
        for state in &mut self.states {
            state.vel = 0.;
        }
        self.settled = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::{LayoutParams, VisualParams};
    use crate::{params::Params, time::DurationExt, value::Axis};

    #[test]
    fn spring_reaches_target_and_reports_done() {
        let initial = Params::new().opacity(0.).map().clone();
        let mut s = Springy::new(&initial, Params::new().opacity(1.), Spring::STIFF);
        let mut out = ValueMap::new();

        let mut ticks = 0;
        loop {
            ticks += 1;
            assert!(ticks < 10_000, "spring never settled");
            if s.tick(16.ms(), &mut out) == Progress::Done {
                break;
            }
        }
        let a = out.get(Scalar::Opacity).unwrap().amount;
        assert!((a - 1.).abs() < 0.01, "final opacity {a}");
    }

    #[test]
    fn underdamped_spring_overshoots() {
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
            let width = out.get(Scalar::Size(Axis::Horizontal)).unwrap().amount;
            peak = peak.max(width);
        }

        assert!(peak > 100., "expected overshoot past 100, got {peak}");
    }

    #[test]
    fn retarget_preserves_velocity() {
        let initial = Params::new().width_px(0.).map().clone();
        let mut s = Springy::new(&initial, Params::new().width_px(100.), Spring::STIFF);
        let mut out = ValueMap::new();
        let _ = s.tick(16.ms(), &mut out);
        let _ = s.tick(16.ms(), &mut out);

        let carried = s.velocities();
        assert!(
            carried.iter().any(|(_, v)| *v != 0.),
            "velocity should be non-zero after two frames"
        );

        let current = Params::from_values(out.clone());
        let mut next = Springy::with_velocities(
            current.map(),
            Params::new().width_px(200.),
            Spring::STIFF,
            &carried,
        );
        let mut out2 = ValueMap::new();
        assert_eq!(next.tick(16.ms(), &mut out2), Progress::Active);
    }
}
