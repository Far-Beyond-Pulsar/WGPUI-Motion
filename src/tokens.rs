//! Design-token motion presets — named feel classes shared across an
//! application, the way color and type tokens work.
//!
//! Tokens encode three axes:
//!
//! - **Role** — spatial movement (position/size) vs. surface effects
//!   (opacity/color/shadow): effects can run stiffer than spatial moves at
//!   the same perceived weight.
//! - **Speed** — fast / normal / slow.
//! - **Character** — critically damped (no overshoot), slightly yielding, or
//!   expressive (playful overshoot for celebratory moments).
//!
//! ```
//! use wgpui_motion::prelude::*;
//!
//! let t = Transition::token(MotionToken::SpatialNormal);
//! ```

use crate::{spring::Spring, transition::Timing, transition::Transition};

/// A named motion feel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MotionToken {
    /// Critically damped, very quick — press feedback, toggles, small chips.
    SpatialFast,
    /// Slight yield — cards, panels and drawers moving between positions.
    SpatialNormal,
    /// Slower with visible settle — large surfaces and dramatic repositions.
    SpatialSlow,
    /// Near-instant surface feedback — hover fades, pressed opacity.
    EffectsFast,
    /// The default effect feel — color shifts, shadow blooms, radii.
    EffectsNormal,
    /// Slow drift for ambient or background state changes.
    EffectsSlow,
    /// Playful overshoot — badges popping in, celebration moments.
    Expressive,
}

impl MotionToken {
    /// The spring this token expands to. Values are expressed through
    /// damping ratios so the character of each token is legible:
    /// `1.0` = critically damped, `< 1.0` = overshoots.
    pub fn spring(self) -> Spring {
        match self {
            MotionToken::SpatialFast => Spring::damping_ratio(1.0, 480.),
            MotionToken::SpatialNormal => Spring::damping_ratio(0.9, 240.),
            MotionToken::SpatialSlow => Spring::damping_ratio(0.85, 150.).with_mass(1.3),
            MotionToken::EffectsFast => Spring::damping_ratio(1.0, 720.),
            MotionToken::EffectsNormal => Spring::damping_ratio(0.9, 340.),
            MotionToken::EffectsSlow => Spring::damping_ratio(0.8, 200.),
            MotionToken::Expressive => Spring::damping_ratio(0.55, 300.),
        }
    }
}

impl From<MotionToken> for Spring {
    fn from(token: MotionToken) -> Self {
        token.spring()
    }
}

impl Spring {
    /// Expand a design token into its spring.
    ///
    /// ```
    /// use wgpui_motion::prelude::*;
    ///
    /// let s = Spring::token(MotionToken::SpatialFast);
    /// ```
    pub fn token(token: MotionToken) -> Self {
        token.spring()
    }

    /// Build a mass-spring from physical parameters in one call:
    /// heavier bodies move slower under the same stiffness.
    ///
    /// - `mass` — inertia of the animated body (`> 0`)
    /// - `ratio` — damping ratio (`1.0` critical, `< 1.0` overshoot)
    /// - `stiffness` — spring constant `k`
    pub fn mass_spring(mass: f32, ratio: f32, stiffness: f32) -> Self {
        Spring::damping_ratio(ratio, stiffness).with_mass(mass)
    }
}

impl Timing {
    /// Timing from a design token.
    pub fn token(token: MotionToken) -> Self {
        Timing::from_spring(token.spring())
    }
}

impl From<MotionToken> for Timing {
    fn from(token: MotionToken) -> Self {
        Timing::token(token)
    }
}

impl Transition {
    /// A whole-transition spec from a design token (applied to every channel).
    ///
    /// ```
    /// use wgpui_motion::prelude::*;
    ///
    /// let t = Transition::token(MotionToken::SpatialNormal);
    /// ```
    pub fn token(token: MotionToken) -> Self {
        Self::default().all(Timing::token(token))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::DurationExt;

    #[test]
    fn tokens_expand_to_distinct_springs() {
        let all = [
            MotionToken::SpatialFast,
            MotionToken::SpatialNormal,
            MotionToken::SpatialSlow,
            MotionToken::EffectsFast,
            MotionToken::EffectsNormal,
            MotionToken::EffectsSlow,
            MotionToken::Expressive,
        ];
        // Every token must produce a unique (k, c, m) triple — otherwise two
        // "different" feels collapse into the same animation.
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(
                    a.spring(),
                    b.spring(),
                    "{a:?} and {b:?} expand to identical springs"
                );
            }
        }
    }

    #[test]
    fn expressive_overshoots_and_critical_tokens_do_not() {
        use crate::effects::Effect;
        use crate::params::{LayoutParams, Params};
        use crate::value::Scalar;

        let mut out = crate::value::ValueMap::new();
        let target = Params::new().width_px(200.);
        let from = Params::new().width_px(100.);

        let mut peak = |token: MotionToken| -> f32 {
            let mut fx = crate::effects::Springy::new(from.map(), target.clone(), token.spring());
            let mut peak: f32 = 0.;
            for _ in 0..600 {
                fx.tick(8.ms(), &mut out);
                if let Some(v) = out.get(Scalar::Size(crate::value::Axis::Horizontal)) {
                    peak = peak.max(v.amount);
                }
            }
            peak
        };

        assert!(
            peak(MotionToken::Expressive) > 202.,
            "expressive must overshoot"
        );
        assert!(
            (peak(MotionToken::SpatialFast) - 200.).abs() < 1.5,
            "critically damped must not"
        );
    }

    #[test]
    fn mass_slows_a_spring_down() {
        use crate::effects::Effect;
        use crate::params::{LayoutParams, Params};
        use crate::value::{Scalar, ValueMap};

        let mut out = ValueMap::new();
        let from = Params::new().width_px(100.);
        let target = Params::new().width_px(200.);

        let mut progress_after = |mass: f32| -> f32 {
            let spring = Spring::damping_ratio(1.0, 300.).with_mass(mass);
            let mut fx = crate::effects::Springy::new(from.map(), target.clone(), spring);
            for _ in 0..10 {
                fx.tick(16.ms(), &mut out);
            }
            out.get(Scalar::Size(crate::value::Axis::Horizontal))
                .unwrap()
                .amount
        };

        assert!(
            progress_after(3.) < progress_after(1.),
            "heavier body must lag behind"
        );

        assert!(
            progress_after(3.) < progress_after(1.),
            "heavier body must lag behind"
        );
    }
}
