use crate::value::{ColorChannel, ColorSlot, Scalar, Unit};

use super::Params;

/// Color parameters.
///
/// Colors are HSLA (`0.0..=1.0` per channel) and every channel is an
/// independent animation target — animate just the alpha for hover fades,
/// or just the hue for accent shifts, exactly like web color transitions.
pub trait ColorParams: Sized {
    fn bg(self, h: f32, s: f32, l: f32, a: f32) -> Self;
    fn bg_hue(self, h: f32) -> Self;
    fn bg_sat(self, s: f32) -> Self;
    fn bg_light(self, l: f32) -> Self;
    fn bg_alpha(self, a: f32) -> Self;
    fn border_color(self, h: f32, s: f32, l: f32, a: f32) -> Self;
    fn border_alpha(self, a: f32) -> Self;
    fn text_color(self, h: f32, s: f32, l: f32, a: f32) -> Self;
    fn text_alpha(self, a: f32) -> Self;
    fn text_bg(self, h: f32, s: f32, l: f32, a: f32) -> Self;
    fn shadow_color_alpha(self, a: f32) -> Self;
}

fn slot(
    self_: Params,
    slot: ColorSlot,
    h: f32,
    s: f32,
    l: f32,
    a: f32,
) -> Params {
    self_
        .put(Scalar::Color(slot, ColorChannel::Hue), Unit::Px, h)
        .put(Scalar::Color(slot, ColorChannel::Saturation), Unit::Px, s)
        .put(Scalar::Color(slot, ColorChannel::Lightness), Unit::Px, l)
        .put(Scalar::Color(slot, ColorChannel::Alpha), Unit::Px, a)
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
        self.put(Scalar::Color(ColorSlot::Text, ColorChannel::Alpha), Unit::Px, a)
    }

    fn text_bg(self, h: f32, s: f32, l: f32, a: f32) -> Self {
        slot(self, ColorSlot::TextBackground, h, s, l, a)
    }

    fn shadow_color_alpha(self, a: f32) -> Self {
        self.put(
            Scalar::Color(ColorSlot::Shadow, ColorChannel::Alpha),
            Unit::Px,
            a,
        )
    }
}
