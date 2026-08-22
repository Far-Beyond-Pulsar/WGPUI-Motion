use std::time::Duration;

/// A physical spring specification: mass attached to a spring with a given
/// stiffness and damping coefficient.
///
/// Unlike duration + easing, springs are retarget-aware: interrupting a spring
/// mid-flight continues smoothly from the current value with velocity intact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    /// Stiffness constant `k`. Higher values make the spring snappier.
    pub stiffness: f32,
    /// Damping coefficient `c`. Lower than critical means overshoot/bounce.
    pub damping: f32,
    /// Mass `m` of the animated body. Higher values slow everything down.
    pub mass: f32,
}

impl Spring {
    /// Framer Motion's default spring (170, 26).
    pub const DEFAULT: Spring = Spring::const_new(170., 26.);
    /// Gentle, minimal overshoot — good for panels and drawers.
    pub const GENTLE: Spring = Spring::const_new(120., 14.);
    /// Snappy with a hint of overshoot — good for buttons and toggles.
    pub const SNAPPY: Spring = Spring::const_new(300., 22.);
    /// Playful visible bounce — good for toasts and badges.
    pub const BOUNCY: Spring = Spring::const_new(180., 12.);
    /// Very stiff, almost no overshoot — good for press feedback.
    pub const STIFF: Spring = Spring::const_new(420., 32.);
    /// Slow and rubbery — good for drag-release effects.
    pub const RUBBER: Spring = Spring::const_new(140., 11.);

    /// Compile-time constructor.
    pub const fn const_new(stiffness: f32, damping: f32) -> Self {
        Self {
            stiffness,
            damping,
            mass: 1.,
        }
    }

    /// Create a spring with unit mass.
    pub fn new(stiffness: f32, damping: f32) -> Self {
        Self::const_new(stiffness, damping)
    }

    /// Derive damping from a damping ratio where `1.0` is critically damped
    /// (no overshoot), `< 1.0` under-damped (bounce), `> 1.0` over-damped.
    pub fn damping_ratio(ratio: f32, stiffness: f32) -> Self {
        Self {
            stiffness,
            damping: 2. * ratio * (stiffness).sqrt(),
            mass: 1.,
        }
    }

    /// Set the mass.
    pub fn with_mass(mut self, mass: f32) -> Self {
        self.mass = mass.max(0.001);
        self
    }

    /// The default spring preset.
    pub fn default_spring() -> Self {
        Self::DEFAULT
    }

    pub fn gentle() -> Self {
        Self::GENTLE
    }

    pub fn snappy() -> Self {
        Self::SNAPPY
    }

    pub fn bouncy() -> Self {
        Self::BOUNCY
    }

    pub fn stiff() -> Self {
        Self::STIFF
    }

    pub fn rubber() -> Self {
        Self::RUBBER
    }

    /// Rough time until oscillation amplitude decays below ~1%, used as a
    /// safety bound for how long a spring may keep requesting frames.
    pub(crate) fn settle_bound(&self) -> Duration {
        let omega_0 = (self.stiffness / self.mass).sqrt();
        let zeta = self.damping / (2. * (self.stiffness * self.mass).sqrt());
        let decay = if zeta < 1. {
            zeta * omega_0
        } else {
            omega_0 * (zeta - (zeta * zeta - 1.).sqrt()).max(0.01)
        };
        Duration::from_secs_f32((6.9 / decay.max(0.5)).min(12.))
    }
}

impl Default for Spring {
    fn default() -> Self {
        Self::DEFAULT
    }
}
