use std::time::Duration;

use crate::{easing::Easing, spring::Spring, value::Channel};

/// Timing for a single [`Channel`].
#[derive(Clone, Debug)]
pub struct Timing {
    pub(crate) duration: Duration,
    pub(crate) easing: Easing,
    pub(crate) spring: Option<Spring>,
    pub(crate) delay: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self::new(Duration::from_millis(180))
    }
}

impl Timing {
    /// Duration-based timing with the default curve.
    pub fn new(duration: Duration) -> Self {
        Self {
            duration,
            easing: Easing::default(),
            spring: None,
            delay: Duration::ZERO,
        }
    }

    /// Spring-driven timing.
    pub fn from_spring(spring: Spring) -> Self {
        Self {
            duration: spring.settle_bound(),
            easing: Easing::Linear,
            spring: Some(spring),
            delay: Duration::ZERO,
        }
    }

    /// Change the duration.
    pub fn with_duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// Change the easing curve (ignored when a spring is set).
    pub fn with_easing(mut self, easing: impl Into<Easing>) -> Self {
        self.easing = easing.into();
        self
    }

    /// Delay before the transition starts.
    pub fn with_delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// The configured duration (spring presets report their settle bound).
    pub fn duration(&self) -> Duration {
        self.duration
    }

    /// The configured spring, if any.
    pub fn spring(&self) -> Option<Spring> {
        self.spring
    }

    /// The delay before the effect starts.
    pub fn delay(&self) -> Duration {
        self.delay
    }
}

impl From<Duration> for Timing {
    fn from(duration: Duration) -> Self {
        Timing::new(duration)
    }
}

impl From<Spring> for Timing {
    fn from(spring: Spring) -> Self {
        Timing::from_spring(spring)
    }
}

/// The full transition specification for a motion element: a primary timing
/// plus optional per-channel overrides.
///
/// ```
/// use wgpui_motion::prelude::*;
///
/// let t = Transition::new(150.ms())
///     .colors(400.ms())
///     .effects(Spring::snappy())
///     .delay(60.ms());
/// ```
#[derive(Clone, Debug)]
pub struct Transition {
    pub(crate) primary: Timing,
    pub(crate) overrides: Vec<(Channel, Timing)>,
}

impl Default for Transition {
    fn default() -> Self {
        Self::new(Duration::from_millis(180))
    }
}

impl Transition {
    /// A duration-based transition using the default ease-out curve.
    pub fn new(duration: Duration) -> Self {
        Self {
            primary: Timing::new(duration),
            overrides: Vec::new(),
        }
    }

    /// A spring-driven transition on every channel.
    pub fn spring(spring: impl Into<Spring>) -> Self {
        Self::default().all(spring.into())
    }

    /// Replace the primary timing entirely.
    pub fn timing(mut self, timing: impl Into<Timing>) -> Self {
        self.primary = timing.into();
        self
    }

    /// Set the primary duration.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.primary.duration = duration;
        self
    }

    /// Set the primary easing curve.
    pub fn easing(mut self, easing: impl Into<Easing>) -> Self {
        self.primary.easing = easing.into();
        self
    }

    /// Alias of [`Transition::easing`], reading like CSS `animation-timing-function`.
    pub fn curve(self, curve: impl Into<Easing>) -> Self {
        self.easing(curve)
    }

    /// Delay the start of the transition.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.primary.delay = delay;
        self
    }

    /// Override timing for every channel at once.
    pub fn all(mut self, timing: impl Into<Timing>) -> Self {
        let timing = timing.into();
        self.primary = timing.clone();
        self.overrides = crate::value::ALL_CHANNELS
            .iter()
            .map(|c| (*c, timing.clone()))
            .collect();
        self
    }

    /// Override the timing of one channel.
    pub fn channel(mut self, channel: Channel, timing: impl Into<Timing>) -> Self {
        let timing = timing.into();
        if let Some(slot) = self.overrides.iter_mut().find(|(c, _)| *c == channel) {
            slot.1 = timing;
        } else {
            self.overrides.push((channel, timing));
        }
        self
    }

    /// Override position-channel timing.
    pub fn position(self, timing: impl Into<Timing>) -> Self {
        self.channel(Channel::Position, timing)
    }

    /// Override layout-channel timing (sizes, flex).
    pub fn layout(self, timing: impl Into<Timing>) -> Self {
        self.channel(Channel::Layout, timing)
    }

    /// Override spacing-channel timing (margin, padding, gap).
    pub fn spacing(self, timing: impl Into<Timing>) -> Self {
        self.channel(Channel::Spacing, timing)
    }

    /// Override border-color timing.
    pub fn border(self, timing: impl Into<Timing>) -> Self {
        self.channel(Channel::Border, timing)
    }

    /// Override fill timing (background colors and gradients).
    pub fn colors(self, timing: impl Into<Timing>) -> Self {
        self.channel(Channel::Fill, timing)
    }

    /// Alias of [`Transition::colors`] reading like `fill`.
    pub fn fill(self, timing: impl Into<Timing>) -> Self {
        self.channel(Channel::Fill, timing)
    }

    /// Override text timing (font size/weight, text color).
    pub fn text(self, timing: impl Into<Timing>) -> Self {
        self.channel(Channel::Text, timing)
    }

    /// Override effects timing (opacity, radii, shadows, filters).
    pub fn effects(self, timing: impl Into<Timing>) -> Self {
        self.channel(Channel::Effects, timing)
    }

    /// Resolve the effective timing for a channel (primary or override).
    pub fn timing_for(&self, channel: Channel) -> &Timing {
        self.overrides
            .iter()
            .find(|(c, _)| *c == channel)
            .map(|(_, t)| t)
            .unwrap_or(&self.primary)
    }
}
