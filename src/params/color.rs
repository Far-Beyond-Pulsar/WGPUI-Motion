use crate::value::{ColorChannel, ColorSlot, Scalar, Unit};

use super::Params;

/// Which gradient a [`StopAt`] builder addresses.
#[derive(Clone, Copy)]
enum StopKind {
    Background(usize),
    Text(usize),
}

/// Per-stop fields handed to the [`ColorParams::stop_at`] /
/// [`ColorParams::text_stop_at`] closures.
///
/// Every method records a target for one gradient stop only; sibling stops
/// keep their own values. Positions are fractions in `0.0..=1.0`.
pub struct StopAt {
    params: Params,
    kind: StopKind,
}

impl StopAt {
    fn new(kind: StopKind) -> Self {
        Self {
            params: Params::new(),
            kind,
        }
    }

    fn put(&mut self, channel: ColorChannel, amount: f32) {
        let slot = match self.kind {
            StopKind::Background(i) => ColorSlot::BackgroundStop(i),
            StopKind::Text(i) => ColorSlot::TextStop(i),
        };
        self.params
            .record(Scalar::Color(slot, channel), Unit::Px, amount);
    }

    /// Full HSLA color of this stop.
    pub fn color(mut self, h: f32, s: f32, l: f32, a: f32) -> Self {
        for (channel, amount) in [
            (ColorChannel::Hue, h),
            (ColorChannel::Saturation, s),
            (ColorChannel::Lightness, l),
            (ColorChannel::Alpha, a),
        ] {
            self.put(channel, amount);
        }
        self
    }

    /// One HSLA channel of this stop's color.
    pub fn color_channel(mut self, channel: ColorChannel, amount: f32) -> Self {
        self.put(channel, amount);
        self
    }

    /// Hue of this stop (blends along the shortest arc).
    pub fn hue(self, h: f32) -> Self {
        self.color_channel(ColorChannel::Hue, h)
    }

    /// Saturation of this stop.
    pub fn sat(self, s: f32) -> Self {
        self.color_channel(ColorChannel::Saturation, s)
    }

    /// Lightness of this stop.
    pub fn light(self, l: f32) -> Self {
        self.color_channel(ColorChannel::Lightness, l)
    }

    /// Alpha of this stop.
    pub fn alpha(self, a: f32) -> Self {
        self.color_channel(ColorChannel::Alpha, a)
    }

    /// Position (background stops) or percentage (text stops) of this stop,
    /// as a fraction in `0.0..=1.0` — the web-style offset along the
    /// gradient line.
    pub fn position(mut self, at: f32) -> Self {
        match self.kind {
            StopKind::Background(i) => {
                self.params
                    .record(Scalar::GradientStopPos(i), Unit::Fraction, at.clamp(0., 1.));
            }
            StopKind::Text(i) => {
                self.params
                    .record(Scalar::TextStopPos(i), Unit::Fraction, at.clamp(0., 1.));
            }
        }
        self
    }
}

/// Color parameters.
///
/// Colors are HSLA (`0.0..=1.0` per channel) and every channel is an
/// independent animation target — animate just the alpha for hover fades,
/// or just the hue for accent shifts, exactly like web color transitions.
///
/// Gradient fills decompose further: animating the flat `bg_*` channels
/// converges every stop toward the animated tint (documented legacy
/// behavior), while [`ColorParams::stop_at`] targets individual stops and
/// their positions.
pub trait ColorParams: Sized {
    fn bg(self, h: f32, s: f32, l: f32, a: f32) -> Self;
    fn bg_hue(self, h: f32) -> Self;
    fn bg_sat(self, s: f32) -> Self;
    fn bg_light(self, l: f32) -> Self;
    fn bg_alpha(self, a: f32) -> Self;

    /// Address one background gradient stop individually:
    ///
    /// ```ignore
    /// Params::new().stop_at(1, |s| s.hue(0.9).position(0.8))
    /// ```
    ///
    /// The angle of a linear gradient is addressable via
    /// [`Params::raw`](crate::params::Params::raw)`(Scalar::GradientAngle, degrees)`.
    fn stop_at(self, index: usize, f: impl FnOnce(StopAt) -> StopAt) -> Self;

    /// Address one text-gradient stop individually.
    fn text_stop_at(self, index: usize, f: impl FnOnce(StopAt) -> StopAt) -> Self;

    fn border_color(self, h: f32, s: f32, l: f32, a: f32) -> Self;
    fn border_alpha(self, a: f32) -> Self;
    fn text_color(self, h: f32, s: f32, l: f32, a: f32) -> Self;
    fn text_alpha(self, a: f32) -> Self;
    fn text_bg(self, h: f32, s: f32, l: f32, a: f32) -> Self;
    fn shadow_color_alpha(self, a: f32) -> Self;
}

fn slot(self_: Params, slot: ColorSlot, h: f32, s: f32, l: f32, a: f32) -> Params {
    self_
        .put(Scalar::Color(slot, ColorChannel::Hue), Unit::Px, h)
        .put(Scalar::Color(slot, ColorChannel::Saturation), Unit::Px, s)
        .put(Scalar::Color(slot, ColorChannel::Lightness), Unit::Px, l)
        .put(Scalar::Color(slot, ColorChannel::Alpha), Unit::Px, a)
}

fn merge(mut base: Params, scoped: StopAt) -> Params {
    base.map.extend(&scoped.params.map);
    base
}

impl ColorParams for Params {
    fn bg(self, h: f32, s: f32, l: f32, a: f32) -> Self {
        slot(self, ColorSlot::Background, h, s, l, a)
    }

    fn bg_hue(self, h: f32) -> Self {
        self.put(
            Scalar::Color(ColorSlot::Background, ColorChannel::Hue),
            Unit::Px,
            h,
        )
    }

    fn bg_sat(self, s: f32) -> Self {
        self.put(
            Scalar::Color(ColorSlot::Background, ColorChannel::Saturation),
            Unit::Px,
            s,
        )
    }

    fn bg_light(self, l: f32) -> Self {
        self.put(
            Scalar::Color(ColorSlot::Background, ColorChannel::Lightness),
            Unit::Px,
            l,
        )
    }

    fn bg_alpha(self, a: f32) -> Self {
        self.put(
            Scalar::Color(ColorSlot::Background, ColorChannel::Alpha),
            Unit::Px,
            a,
        )
    }

    fn stop_at(self, index: usize, f: impl FnOnce(StopAt) -> StopAt) -> Self {
        let scoped = f(StopAt::new(StopKind::Background(index)));
        merge(self, scoped)
    }

    fn text_stop_at(self, index: usize, f: impl FnOnce(StopAt) -> StopAt) -> Self {
        let scoped = f(StopAt::new(StopKind::Text(index)));
        merge(self, scoped)
    }

    fn border_color(self, h: f32, s: f32, l: f32, a: f32) -> Self {
        slot(self, ColorSlot::Border, h, s, l, a)
    }

    fn border_alpha(self, a: f32) -> Self {
        self.put(
            Scalar::Color(ColorSlot::Border, ColorChannel::Alpha),
            Unit::Px,
            a,
        )
    }

    fn text_color(self, h: f32, s: f32, l: f32, a: f32) -> Self {
        slot(self, ColorSlot::Text, h, s, l, a)
    }

    fn text_alpha(self, a: f32) -> Self {
        self.put(
            Scalar::Color(ColorSlot::Text, ColorChannel::Alpha),
            Unit::Px,
            a,
        )
    }

    fn text_bg(self, h: f32, s: f32, l: f32, a: f32) -> Self {
        slot(self, ColorSlot::TextBackground, h, s, l, a)
    }

    fn shadow_color_alpha(self, a: f32) -> Self {
        self.put(
            Scalar::Color(ColorSlot::Shadow(0), ColorChannel::Alpha),
            Unit::Px,
            a,
        )
    }
}
