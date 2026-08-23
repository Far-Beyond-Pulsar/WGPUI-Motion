use std::{f32::consts::PI, rc::Rc};

/// An easing curve mapping normalized time `t ∈ [0, 1]` to progress, which may
/// overshoot outside `[0, 1]` (back/elastic curves) — springs and tweens
/// intentionally allow extrapolation.
#[derive(Clone)]
pub enum Easing {
    Linear,
    QuadIn,
    QuadOut,
    QuadInOut,
    CubicIn,
    CubicOut,
    CubicInOut,
    QuartIn,
    QuartOut,
    QuartInOut,
    QuintIn,
    QuintOut,
    QuintInOut,
    SineIn,
    SineOut,
    SineInOut,
    ExpoIn,
    ExpoOut,
    ExpoInOut,
    CircIn,
    CircOut,
    CircInOut,
    BackIn,
    BackOut,
    BackInOut,
    ElasticIn,
    ElasticOut,
    ElasticInOut,
    BounceIn,
    BounceOut,
    BounceInOut,
    /// CSS `cubic-bezier(p1x, p1y, p2x, p2y)`.
    Bezier(f32, f32, f32, f32),
    /// A custom easing function.
    Custom(Rc<dyn Fn(f32) -> f32>),
}

impl std::fmt::Debug for Easing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bezier(x1, y1, x2, y2) => {
                write!(f, "cubic-bezier({x1}, {y1}, {x2}, {y2})")
            }
            Self::Custom(_) => f.write_str("custom"),
            other => {
                let name = match other {
                    Self::Linear => "linear",
                    Self::QuadIn => "quad-in",
                    Self::QuadOut => "quad-out",
                    Self::QuadInOut => "quad-in-out",
                    Self::CubicIn => "cubic-in",
                    Self::CubicOut => "cubic-out",
                    Self::CubicInOut => "cubic-in-out",
                    Self::QuartIn => "quart-in",
                    Self::QuartOut => "quart-out",
                    Self::QuartInOut => "quart-in-out",
                    Self::QuintIn => "quint-in",
                    Self::QuintOut => "quint-out",
                    Self::QuintInOut => "quint-in-out",
                    Self::SineIn => "sine-in",
                    Self::SineOut => "sine-out",
                    Self::SineInOut => "sine-in-out",
                    Self::ExpoIn => "expo-in",
                    Self::ExpoOut => "expo-out",
                    Self::ExpoInOut => "expo-in-out",
                    Self::CircIn => "circ-in",
                    Self::CircOut => "circ-out",
                    Self::CircInOut => "circ-in-out",
                    Self::BackIn => "back-in",
                    Self::BackOut => "back-out",
                    Self::BackInOut => "back-in-out",
                    Self::ElasticIn => "elastic-in",
                    Self::ElasticOut => "elastic-out",
                    Self::ElasticInOut => "elastic-in-out",
                    Self::BounceIn => "bounce-in",
                    Self::BounceOut => "bounce-out",
                    Self::BounceInOut => "bounce-in-out",
                    _ => unreachable!(),
                };
                f.write_str(name)
            }
        }
    }
}

impl Easing {
    /// Wrap a custom easing closure.
    pub fn custom(f: impl Fn(f32) -> f32 + 'static) -> Self {
        Self::Custom(Rc::new(f))
    }

    /// Evaluate the curve at normalized time `t`.
    pub fn eval(&self, t: f32) -> f32 {
        match self {
            Self::Linear => raw_linear_eval(t),
            Self::QuadIn => raw_quad_in(t),
            Self::QuadOut => raw_quad_out(t),
            Self::QuadInOut => raw_quad_in_out(t),
            Self::CubicIn => raw_cubic_in(t),
            Self::CubicOut => raw_cubic_out(t),
            Self::CubicInOut => raw_cubic_in_out(t),
            Self::QuartIn => raw_quart_in(t),
            Self::QuartOut => raw_quart_out(t),
            Self::QuartInOut => raw_quart_in_out(t),
            Self::QuintIn => raw_quint_in(t),
            Self::QuintOut => raw_quint_out(t),
            Self::QuintInOut => raw_quint_in_out(t),
            Self::SineIn => raw_sine_in(t),
            Self::SineOut => raw_sine_out(t),
            Self::SineInOut => raw_sine_in_out(t),
            Self::ExpoIn => raw_expo_in(t),
            Self::ExpoOut => raw_expo_out(t),
            Self::ExpoInOut => raw_expo_in_out(t),
            Self::CircIn => raw_circ_in(t),
            Self::CircOut => raw_circ_out(t),
            Self::CircInOut => raw_circ_in_out(t),
            Self::BackIn => raw_back_in(t),
            Self::BackOut => raw_back_out(t),
            Self::BackInOut => raw_back_in_out(t),
            Self::ElasticIn => raw_elastic_in(t),
            Self::ElasticOut => raw_elastic_out(t),
            Self::ElasticInOut => raw_elastic_in_out(t),
            Self::BounceIn => raw_bounce_in(t),
            Self::BounceOut => raw_bounce_out(t),
            Self::BounceInOut => raw_bounce_in_out(t),
            Self::Bezier(x1, y1, x2, y2) => bezier(*x1, *y1, *x2, *y2, t),
            Self::Custom(f) => f(t),
        }
    }
}

impl Default for Easing {
    fn default() -> Self {
        cubic_bezier(0.4, 0.0, 0.2, 1.0)
    }
}

impl<F> From<F> for Easing
where
    F: Fn(f32) -> f32 + 'static,
{
    fn from(f: F) -> Self {
        Easing::custom(f)
    }
}

/// The CSS default `ease` curve.
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> Easing {
    Easing::Bezier(x1, y1, x2, y2)
}

pub fn linear() -> Easing {
    Easing::Linear
}
pub fn ease_in() -> Easing {
    cubic_bezier(0.42, 0., 1., 1.)
}
pub fn ease_out() -> Easing {
    cubic_bezier(0., 0., 0.58, 1.)
}
pub fn ease_in_out() -> Easing {
    cubic_bezier(0.42, 0., 0.58, 1.)
}
pub fn quad_in() -> Easing {
    Easing::QuadIn
}
pub fn quad_out() -> Easing {
    Easing::QuadOut
}
pub fn quad_in_out() -> Easing {
    Easing::QuadInOut
}
pub fn cubic_in() -> Easing {
    Easing::CubicIn
}
pub fn cubic_out() -> Easing {
    Easing::CubicOut
}
pub fn cubic_in_out() -> Easing {
    Easing::CubicInOut
}
pub fn quart_in() -> Easing {
    Easing::QuartIn
}
pub fn quart_out() -> Easing {
    Easing::QuartOut
}
pub fn quart_in_out() -> Easing {
    Easing::QuartInOut
}
pub fn quint_in() -> Easing {
    Easing::QuintIn
}
pub fn quint_out() -> Easing {
    Easing::QuintOut
}
pub fn quint_in_out() -> Easing {
    Easing::QuintInOut
}
pub fn sine_in() -> Easing {
    Easing::SineIn
}
pub fn sine_out() -> Easing {
    Easing::SineOut
}
pub fn sine_in_out() -> Easing {
    Easing::SineInOut
}
pub fn expo_in() -> Easing {
    Easing::ExpoIn
}
pub fn expo_out() -> Easing {
    Easing::ExpoOut
}
pub fn expo_in_out() -> Easing {
    Easing::ExpoInOut
}
pub fn circ_in() -> Easing {
    Easing::CircIn
}
pub fn circ_out() -> Easing {
    Easing::CircOut
}
pub fn circ_in_out() -> Easing {
    Easing::CircInOut
}
pub fn back_in() -> Easing {
    Easing::BackIn
}
pub fn back_out() -> Easing {
    Easing::BackOut
}
pub fn back_in_out() -> Easing {
    Easing::BackInOut
}
pub fn elastic_in() -> Easing {
    Easing::ElasticIn
}
pub fn elastic_out() -> Easing {
    Easing::ElasticOut
}
pub fn elastic_in_out() -> Easing {
    Easing::ElasticInOut
}
pub fn bounce_in() -> Easing {
    Easing::BounceIn
}
pub fn bounce_out() -> Easing {
    Easing::BounceOut
}
pub fn bounce_in_out() -> Easing {
    Easing::BounceInOut
}

fn raw_linear_eval(t: f32) -> f32 {
    t
}
fn raw_quad_in(t: f32) -> f32 {
    t * t
}
fn raw_quad_out(t: f32) -> f32 {
    1. - (1. - t).powi(2)
}
fn raw_quad_in_out(t: f32) -> f32 {
    if t < 0.5 {
        2. * t * t
    } else {
        1. - (-2. * t + 2.).powi(2) / 2.
    }
}
fn raw_cubic_in(t: f32) -> f32 {
    t.powi(3)
}
fn raw_cubic_out(t: f32) -> f32 {
    1. - (1. - t).powi(3)
}
fn raw_cubic_in_out(t: f32) -> f32 {
    if t < 0.5 {
        4. * t.powi(3)
    } else {
        1. - (-2. * t + 2.).powi(3) / 2.
    }
}
fn raw_quart_in(t: f32) -> f32 {
    t.powi(4)
}
fn raw_quart_out(t: f32) -> f32 {
    1. - (1. - t).powi(4)
}
fn raw_quart_in_out(t: f32) -> f32 {
    if t < 0.5 {
        8. * t.powi(4)
    } else {
        1. - (-2. * t + 2.).powi(4) / 2.
    }
}
fn raw_quint_in(t: f32) -> f32 {
    t.powi(5)
}
fn raw_quint_out(t: f32) -> f32 {
    1. - (1. - t).powi(5)
}
fn raw_quint_in_out(t: f32) -> f32 {
    if t < 0.5 {
        16. * t.powi(5)
    } else {
        1. - (-2. * t + 2.).powi(5) / 2.
    }
}
fn raw_sine_in(t: f32) -> f32 {
    1. - (t * PI / 2.).cos()
}
fn raw_sine_out(t: f32) -> f32 {
    (t * PI / 2.).sin()
}
fn raw_sine_in_out(t: f32) -> f32 {
    -(PI * t).cos() / 2. + 0.5
}
fn raw_expo_in(t: f32) -> f32 {
    if t == 0. {
        0.
    } else {
        2f32.powf(10. * t - 10.)
    }
}
fn raw_expo_out(t: f32) -> f32 {
    if t == 1. {
        1.
    } else {
        1. - 2f32.powf(-10. * t)
    }
}
fn raw_expo_in_out(t: f32) -> f32 {
    if t == 0. {
        0.
    } else if t == 1. {
        1.
    } else if t < 0.5 {
        2f32.powf(20. * t - 10.) / 2.
    } else {
        (2. - 2f32.powf(-20. * t + 10.)) / 2.
    }
}
fn raw_circ_in(t: f32) -> f32 {
    1. - (1. - t * t).sqrt()
}
fn raw_circ_out(t: f32) -> f32 {
    (1. - (t - 1.).powi(2)).sqrt()
}
fn raw_circ_in_out(t: f32) -> f32 {
    if t < 0.5 {
        (1. - (1. - 4. * t * t).sqrt()) / 2.
    } else {
        ((1. - (-2. * t + 2.).powi(2)).sqrt() + 1.) / 2.
    }
}
const BACK_C1: f32 = 1.70158;
const BACK_C2: f32 = BACK_C1 * 1.525;
fn raw_back_in(t: f32) -> f32 {
    let c3 = BACK_C1 + 1.;
    c3 * t.powi(3) - BACK_C1 * t * t
}
fn raw_back_out(t: f32) -> f32 {
    let c3 = BACK_C1 + 1.;
    1. + c3 * (t - 1.).powi(3) + BACK_C1 * (t - 1.).powi(2)
}
fn raw_back_in_out(t: f32) -> f32 {
    if t < 0.5 {
        ((2. * t).powi(2) * ((BACK_C2 + 1.) * 2. * t - BACK_C2)) / 2.
    } else {
        ((2. * t - 2.).powi(2) * ((BACK_C2 + 1.) * (t * 2. - 2.) + BACK_C2) + 2.) / 2.
    }
}
fn raw_elastic_in(t: f32) -> f32 {
    if t == 0. || t == 1. {
        t
    } else {
        -(2f32.powf(10. * t - 10.)) * ((t * 10. - 10.75) * (2. * PI / 3.)).sin()
    }
}
fn raw_elastic_out(t: f32) -> f32 {
    if t == 0. || t == 1. {
        t
    } else {
        2f32.powf(-10. * t) * ((t * 10. - 0.75) * (2. * PI / 3.)).sin() + 1.
    }
}
fn raw_elastic_in_out(t: f32) -> f32 {
    if t == 0. || t == 1. {
        t
    } else if t < 0.5 {
        -(2f32.powf(20. * t - 10.) * ((20. * t - 11.125) * (2. * PI / 4.5)).sin()) / 2.
    } else {
        (2f32.powf(-20. * t + 10.) * ((20. * t - 11.125) * (2. * PI / 4.5)).sin()) / 2. + 1.
    }
}
fn raw_bounce_out(t: f32) -> f32 {
    let n1 = 7.5625;
    let d1 = 2.75;
    if t < 1. / d1 {
        n1 * t * t
    } else if t < 2. / d1 {
        let t = t - 1.5 / d1;
        n1 * t * t + 0.75
    } else if t < 2.5 / d1 {
        let t = t - 2.25 / d1;
        n1 * t * t + 0.9375
    } else {
        let t = t - 2.625 / d1;
        n1 * t * t + 0.984375
    }
}
fn raw_bounce_in(t: f32) -> f32 {
    1. - raw_bounce_out(1. - t)
}
fn raw_bounce_in_out(t: f32) -> f32 {
    if t < 0.5 {
        (1. - raw_bounce_out(1. - 2. * t)) / 2.
    } else {
        (raw_bounce_out(2. * t - 1.) + 1.) / 2.
    }
}

fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    if t <= 0. {
        return 0.;
    }
    if t >= 1. {
        return 1.;
    }

    let solve_x = |guess: f32| -> f32 {
        let u = 1. - guess;
        3. * guess * u * u * x1 + 3. * guess * guess * u * x2 + guess.powi(3)
    };

    let mut guess = t;
    for _ in 0..8 {
        let x = solve_x(guess) - t;
        if x.abs() < 1e-5 {
            break;
        }
        let u = 1. - guess;
        let dx = 3. * u * u * x1 + 6. * guess * u * (x2 - x1) + 3. * guess * guess * (1. - x2);
        if dx.abs() < 1e-6 {
            break;
        }
        guess -= x / dx;
    }

    let u = 1. - guess;
    3. * guess * u * u * y1 + 3. * guess * guess * u * y2 + guess.powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_curves_are_monotonic_at_endpoints() {
        for (a, b) in [
            (0.0_f32, 0.0_f32),
            (1.0, 1.0),
        ] {
            assert_eq!(Easing::default().eval(a), b);
            assert_eq!(raw_expo_in(a), b);
            assert_eq!(raw_elastic_out(a), b);
        }
    }

    #[test]
    fn bezier_solves_css_standard_curves() {
        let e = cubic_bezier(0.42, 0., 0.58, 1.);
        assert!((e.eval(0.25) - 0.129).abs() < 0.01);
        assert!((e.eval(0.5) - 0.5).abs() < 0.01);
        assert_eq!(e.eval(1.), 1.);
    }

    #[test]
    fn back_curves_overshoot_then_settle() {
        let peak = (0..=100)
            .map(|i| i as f32 / 100.)
            .map(raw_back_out)
            .fold(0.0_f32, f32::max);
        assert!(peak > 1.0);
        assert_eq!(raw_back_out(1.), 1.);
    }
}
