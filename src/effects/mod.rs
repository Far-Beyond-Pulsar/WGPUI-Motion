mod springy;
mod timeline;
mod tween;

pub use springy::Springy;
pub use timeline::{LoopMode, Timeline, TimelineEffect};
pub use tween::Tween;

use std::time::Duration;

use crate::value::{ValueMap, blend_scalar};

/// Outcome of ticking an effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// The effect is still changing values.
    Active,
    /// The effect has finished; it may be dropped or restarted.
    Done,
}

/// An independent unit that adjusts style numbers over time.
///
/// Effects never read global state: each `tick` receives the elapsed time and
/// writes its contribution into `out`. This makes them trivially testable and
/// composable.
///
/// Implementations are provided for closures (`Fn(f32) -> Params` driven by
/// normalized time) so custom effects need no new types.
pub trait Effect {
    /// Advance by `dt`, writing current values into `out`.
    fn tick(&mut self, dt: Duration, out: &mut ValueMap) -> Progress;

    /// Reset to the initial state, as if just created (used by loops).
    fn reset(&mut self);
}

impl Effect for Box<dyn Effect> {
    fn tick(&mut self, dt: Duration, out: &mut ValueMap) -> Progress {
        (**self).tick(dt, out)
    }

    fn reset(&mut self) {
        (**self).reset()
    }
}

/// Run an effect after a delay. Time during the delay is consumed silently.
pub struct Delay {
    remaining: Duration,
    inner: Box<dyn Effect>,
}

impl Delay {
    pub fn new(delay: Duration, inner: impl Effect + 'static) -> Self {
        Self {
            remaining: delay,
            inner: Box::new(inner),
        }
    }
}

impl Effect for Delay {
    fn tick(&mut self, dt: Duration, out: &mut ValueMap) -> Progress {
        if !self.remaining.is_zero() {
            let used = self.remaining.min(dt);
            self.remaining -= used;
            let rest = dt - used;
            // Even when the delay consumed the whole tick, the inner effect
            // must emit its starting pose so callers never see a bare target.
            return self.inner.tick(rest, out);
        }
        self.inner.tick(dt, out)
    }

    fn reset(&mut self) {
        self.remaining = Duration::ZERO;
        self.inner.reset();
    }
}

/// Play effects one after another.
pub struct Sequence {
    steps: Vec<Box<dyn Effect>>,
    index: usize,
}

impl Sequence {
    pub fn new(steps: Vec<Box<dyn Effect>>) -> Self {
        Self { steps, index: 0 }
    }
}

impl Effect for Sequence {
    fn tick(&mut self, mut dt: Duration, out: &mut ValueMap) -> Progress {
        while self.index < self.steps.len() {
            match self.steps[self.index].tick(dt, out) {
                Progress::Active => return Progress::Active,
                Progress::Done => {
                    self.index += 1;
                    dt = Duration::ZERO;
                }
            }
        }
        Progress::Done
    }

    fn reset(&mut self) {
        self.index = 0;
        for step in &mut self.steps {
            step.reset();
        }
    }
}

/// Repeat an effect forever, resetting it at the end of every cycle.
pub struct Forever {
    inner: Box<dyn Effect>,
}

impl Forever {
    pub fn new(inner: impl Effect + 'static) -> Self {
        Self {
            inner: Box::new(inner),
        }
    }
}

impl Effect for Forever {
    fn tick(&mut self, dt: Duration, out: &mut ValueMap) -> Progress {
        if self.inner.tick(dt, out) == Progress::Done {
            self.inner.reset();
        }
        Progress::Active
    }

    fn reset(&mut self) {
        self.inner.reset();
    }
}

/// Repeat an effect a fixed number of times.
pub struct Repeated {
    inner: Box<dyn Effect>,
    remaining: u32,
}

impl Repeated {
    pub fn new(times: u32, inner: impl Effect + 'static) -> Self {
        Self {
            inner: Box::new(inner),
            remaining: times.max(1),
        }
    }
}

impl Effect for Repeated {
    fn tick(&mut self, mut dt: Duration, out: &mut ValueMap) -> Progress {
        while self.remaining > 0 {
            match self.inner.tick(dt, out) {
                Progress::Active => return Progress::Active,
                Progress::Done => {
                    self.remaining -= 1;
                    if self.remaining == 0 {
                        return Progress::Done;
                    }
                    dt = Duration::ZERO;
                    self.inner.reset();
                }
            }
        }
        Progress::Done
    }

    fn reset(&mut self) {
        self.remaining = self.remaining.max(1);
        self.inner.reset();
    }
}

/// Blend two param sets with an easing curve — shared by tweens and timelines.
pub(crate) fn blend_maps(from: &ValueMap, to: &ValueMap, t: f32, out: &mut ValueMap) {
    for (scalar, to_value) in to.iter() {
        let from_value = from.get(scalar).unwrap_or(to_value);
        out.set(scalar, blend_scalar(scalar, from_value, to_value, t));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::Params;
    use crate::time::DurationExt;
    use crate::{
        params::{LayoutParams, VisualParams},
        value::Scalar,
    };

    struct Counting {
        ticks: u32,
        done_after: u32,
    }

    impl Effect for Counting {
        fn tick(&mut self, _dt: Duration, _out: &mut ValueMap) -> Progress {
            self.ticks += 1;
            if self.ticks >= self.done_after {
                Progress::Done
            } else {
                Progress::Active
            }
        }

        fn reset(&mut self) {
            self.ticks = 0;
        }
    }

    #[test]
    fn delay_defers_inner() {
        let mut out = ValueMap::new();
        let mut e = Delay::new(
            100.ms(),
            Counting {
                ticks: 0,
                done_after: 4,
            },
        );
        // 50ms bites: each frame consumes delay then passes whatever remains
        // (zero on boundary frames) to the inner effect.
        assert_eq!(e.tick(50.ms(), &mut out), Progress::Active);
        assert_eq!(e.tick(50.ms(), &mut out), Progress::Active);
        assert_eq!(e.tick(50.ms(), &mut out), Progress::Active);
        assert_eq!(e.tick(50.ms(), &mut out), Progress::Done);
    }

    #[test]
    fn sequence_chains_and_resets() {
        let mut out = ValueMap::new();
        let mut seq = Sequence::new(vec![
            Box::new(Counting {
                ticks: 0,
                done_after: 2,
            }),
            Box::new(Counting {
                ticks: 0,
                done_after: 1,
            }),
        ]);
        assert_eq!(seq.tick(16.ms(), &mut out), Progress::Active);
        assert_eq!(seq.tick(16.ms(), &mut out), Progress::Done);
        seq.reset();
        assert_eq!(seq.tick(16.ms(), &mut out), Progress::Active);
    }

    #[test]
    fn forever_never_finishes() {
        let mut out = ValueMap::new();
        let mut f = Forever::new(Counting {
            ticks: 0,
            done_after: 1,
        });
        for _ in 0..10 {
            assert_eq!(f.tick(16.ms(), &mut out), Progress::Active);
        }
    }

    #[test]
    fn params_blend_through_shared_helper() {
        let from = Params::new().opacity(0.).width_px(100.);
        let to = Params::new().opacity(1.).width_px(200.);
        let mut out = ValueMap::new();
        blend_maps(from.map(), to.map(), 0.5, &mut out);
        assert!((out.get(Scalar::Opacity).unwrap().amount - 0.5).abs() < 1e-5);
        assert!(
            (out.get(Scalar::Size(crate::value::Axis::Horizontal))
                .unwrap()
                .amount
                - 150.)
                .abs()
                < 1e-5
        );
    }
}
