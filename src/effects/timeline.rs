use std::time::Duration;

use crate::{Progress, easing::Easing, params::Params, value::ValueMap};

use super::{Effect, blend_maps};

/// How a timeline repeats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopMode {
    /// Play once.
    Once,
    /// Play `n` times.
    Times(u32),
    /// Loop forever.
    Infinite,
    /// Ping-pong `n` times.
    Alternate(u32),
    /// Ping-pong forever.
    AlternateInfinite,
}

/// One stop on a [`Timeline`].
#[derive(Clone)]
pub struct Keyframe {
    pub at: f32,
    pub(crate) values: ValueMap,
}

impl Keyframe {
    pub fn at(at: f32, params: Params) -> Self {
        Self {
            at: at.clamp(0., 1.),
            values: params.map().clone(),
        }
    }
}

/// A keyframe animation over a set of parameters — the moral equivalent of a
/// CSS `@keyframes` block.
///
/// ```
/// use wgpui_motion::prelude::*;
///
/// let breathe = Timeline::new(2.seconds())
///     .looping()
///     .key(0.0, Params::new().opacity(0.4))
///     .key(0.5, Params::new().opacity(1.))
///     .key(1.0, Params::new().opacity(0.4));
/// ```
#[derive(Clone)]
pub struct Timeline {
    keys: Vec<Keyframe>,
    duration: Duration,
    curve: Easing,
    mode: LoopMode,
}

impl Timeline {
    pub fn new(duration: Duration) -> Self {
        Self {
            keys: Vec::new(),
            duration,
            curve: Easing::default(),
            mode: LoopMode::Once,
        }
    }

    /// Add a keyframe at normalized time `at`.
    pub fn key(mut self, at: f32, params: Params) -> Self {
        self.keys.push(Keyframe::at(at, params));
        self.keys.sort_by(|a, b| a.at.total_cmp(&b.at));
        self
    }

    /// Per-segment easing curve.
    pub fn curve(mut self, curve: impl Into<Easing>) -> Self {
        self.curve = curve.into();
        self
    }

    pub fn looping(mut self) -> Self {
        self.mode = LoopMode::Infinite;
        self
    }

    pub fn repeat(mut self, n: u32) -> Self {
        self.mode = LoopMode::Times(n.max(1));
        self
    }

    pub fn alternate_looping(mut self) -> Self {
        self.mode = LoopMode::AlternateInfinite;
        self
    }

    pub fn alternate(mut self, n: u32) -> Self {
        self.mode = LoopMode::Alternate(n.max(1));
        self
    }

    pub(crate) fn is_infinite(&self) -> bool {
        matches!(self.mode, LoopMode::Infinite | LoopMode::AlternateInfinite)
    }

    fn alternates(&self) -> bool {
        matches!(
            self.mode,
            LoopMode::Alternate(_) | LoopMode::AlternateInfinite
        )
    }

    fn cycles(&self) -> u32 {
        match self.mode {
            LoopMode::Once => 1,
            LoopMode::Times(n) => n,
            LoopMode::Infinite | LoopMode::AlternateInfinite => u32::MAX,
            LoopMode::Alternate(n) => n,
        }
    }

    /// The blended value map at normalized cycle position `local ∈ [0, 1]`.
    pub(crate) fn sample(&self, local: f32, out: &mut ValueMap) {
        if self.keys.is_empty() {
            return;
        }
        if self.keys.len() == 1 {
            out.extend(&self.keys[0].values);
            return;
        }

        let first = &self.keys[0];
        let last = &self.keys[self.keys.len() - 1];

        match self
            .keys
            .windows(2)
            .find(|p| local >= p[0].at && local <= p[1].at)
        {
            Some(pair) => {
                let (a, b) = (&pair[0], &pair[1]);
                let span = (b.at - a.at).max(f32::EPSILON);
                let eased = self.curve.eval(((local - a.at) / span).clamp(0., 1.));
                blend_maps(&a.values, &b.values, eased, out);
            }
            None => {
                let held = if local <= first.at { first } else { last };
                out.extend(&held.values);
            }
        }
    }
}

/// The running state of a [`Timeline`] — an [`Effect`] once started.
pub struct TimelineEffect {
    timeline: Timeline,
    elapsed: Duration,
}

impl TimelineEffect {
    pub fn new(timeline: Timeline) -> Self {
        Self {
            timeline,
            elapsed: Duration::ZERO,
        }
    }
}

impl Effect for TimelineEffect {
    fn tick(&mut self, dt: Duration, out: &mut ValueMap) -> Progress {
        self.elapsed += dt;

        let duration_secs = self.timeline.duration.as_secs_f32().max(0.001);
        let raw = self.elapsed.as_secs_f32() / duration_secs;

        if !self.timeline.is_infinite() && raw >= self.timeline.cycles() as f32 {
            // Hold final keyframe pose for finite timelines.
            let mut hold = ValueMap::new();
            self.timeline.sample(1., &mut hold);
            out.extend(&hold);
            return Progress::Done;
        }

        let iteration = raw as u32;
        let mut local = raw.fract();
        if self.timeline.alternates() && iteration % 2 == 1 {
            local = 1. - local;
        }

        self.timeline.sample(local, out);
        Progress::Active
    }

    fn reset(&mut self) {
        self.elapsed = Duration::ZERO;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::VisualParams;
    use crate::{params::Params, time::DurationExt, value::Scalar};

    #[test]
    fn samples_between_keys_and_holds_end() {
        let tl = Timeline::new(100.ms())
            .curve(crate::easing::linear())
            .key(0.0, Params::new().opacity(0.))
            .key(1.0, Params::new().opacity(1.));

        let mut fx = TimelineEffect::new(tl.clone());
        let mut out = ValueMap::new();
        assert_eq!(fx.tick(50.ms(), &mut out), Progress::Active);
        assert!((out.get(Scalar::Opacity).unwrap().amount - 0.5).abs() < 1e-5);

        assert_eq!(fx.tick(50.ms(), &mut out), Progress::Done);
        assert!((out.get(Scalar::Opacity).unwrap().amount - 1.).abs() < 1e-5);
    }

    #[test]
    fn infinite_timelines_wrap() {
        let tl = Timeline::new(100.ms())
            .curve(crate::easing::linear())
            .looping()
            .key(0.0, Params::new().opacity(0.))
            .key(1.0, Params::new().opacity(1.));

        let mut fx = TimelineEffect::new(tl);
        let mut out = ValueMap::new();
        let _ = fx.tick(150.ms(), &mut out);
        let v = out.get(Scalar::Opacity).unwrap().amount;
        assert!(
            (v - 0.5).abs() < 1e-4,
            "wrapped sample should be 0.5, got {v}"
        );
    }

    #[test]
    fn alternate_reverses_direction() {
        let tl = Timeline::new(100.ms())
            .curve(crate::easing::linear())
            .alternate_looping()
            .key(0.0, Params::new().opacity(0.))
            .key(1.0, Params::new().opacity(1.));

        let mut fx = TimelineEffect::new(tl);
        let mut out = ValueMap::new();
        let _ = fx.tick(125.ms(), &mut out);
        let v = out.get(Scalar::Opacity).unwrap().amount;
        assert!(
            (v - 0.75).abs() < 1e-4,
            "reverse leg should read 0.75, got {v}"
        );
    }
}
