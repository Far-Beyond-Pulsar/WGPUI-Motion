use crate::value::{ColorChannel, ColorSlot, Scalar, Unit};

use super::Params;

/// Per-shadow fields handed to the [`ShadowParams::shadow_at`] closure.
///
/// Every method records a target for `box_shadow[index]` only — other shadows
/// keep their own values and animate independently.
pub struct ShadowAt {
    params: Params,
    index: usize,
}

impl ShadowAt {
    fn new(index: usize) -> Self {
        Self {
            params: Params::new(),
            index,
        }
    }

    /// X offset of this shadow.
    pub fn offset_x(mut self, px: f32) -> Self {
        self.params = self
            .params
            .put(Scalar::ShadowOffsetX(self.index), Unit::Px, px);
        self
    }

    /// Y offset of this shadow.
    pub fn offset_y(mut self, px: f32) -> Self {
        self.params = self
            .params
            .put(Scalar::ShadowOffsetY(self.index), Unit::Px, px);
        self
    }

    /// Blur radius of this shadow.
    pub fn blur(mut self, px: f32) -> Self {
        self.params = self
            .params
            .put(Scalar::ShadowBlur(self.index), Unit::Px, px);
        self
    }

    /// Spread radius of this shadow.
    pub fn spread(mut self, px: f32) -> Self {
        self.params = self
            .params
            .put(Scalar::ShadowSpread(self.index), Unit::Px, px);
        self
    }

    /// Full HSLA color of this shadow.
    pub fn color(mut self, h: f32, s: f32, l: f32, a: f32) -> Self {
        for (channel, amount) in [
            (ColorChannel::Hue, h),
            (ColorChannel::Saturation, s),
            (ColorChannel::Lightness, l),
            (ColorChannel::Alpha, a),
        ] {
            self.params = self.params.put(
                Scalar::Color(ColorSlot::Shadow(self.index), channel),
                Unit::Px,
                amount,
            );
        }
        self
    }

    /// One HSLA channel of this shadow's color.
    pub fn color_channel(mut self, channel: ColorChannel, amount: f32) -> Self {
        self.params = self.params.put(
            Scalar::Color(ColorSlot::Shadow(self.index), channel),
            Unit::Px,
            amount,
        );
        self
    }

    /// Alpha channel of this shadow's color.
    pub fn alpha(self, a: f32) -> Self {
        self.color_channel(ColorChannel::Alpha, a)
    }
}

/// Box-shadow parameters.
///
/// The flat methods animate `box_shadow[0]`; use [`ShadowParams::shadow_at`]
/// to address any additional shadow by index. Shadows beyond the base style's
/// list are materialized on demand (seeded transparent / duplicated from the
/// last existing one), so glows can grow from nothing.
pub trait ShadowParams: Sized {
    fn shadow_offset_x(self, px: f32) -> Self;
    fn shadow_offset_y(self, px: f32) -> Self;
    fn shadow_blur(self, px: f32) -> Self;
    fn shadow_spread(self, px: f32) -> Self;

    /// Address `box_shadow[index]` individually:
    ///
    /// ```ignore
    /// Params::new().shadow_at(1, |s| s.blur(24.).alpha(0.5))
    /// ```
    fn shadow_at(self, index: usize, f: impl FnOnce(ShadowAt) -> ShadowAt) -> Self;
}

impl ShadowParams for Params {
    fn shadow_offset_x(self, px: f32) -> Self {
        self.put(Scalar::ShadowOffsetX(0), Unit::Px, px)
    }

    fn shadow_offset_y(self, px: f32) -> Self {
        self.put(Scalar::ShadowOffsetY(0), Unit::Px, px)
    }

    fn shadow_blur(self, px: f32) -> Self {
        self.put(Scalar::ShadowBlur(0), Unit::Px, px)
    }

    fn shadow_spread(self, px: f32) -> Self {
        self.put(Scalar::ShadowSpread(0), Unit::Px, px)
    }

    fn shadow_at(self, index: usize, f: impl FnOnce(ShadowAt) -> ShadowAt) -> Self {
        let scoped = f(ShadowAt::new(index));
        let mut merged = self;
        merged.map.extend(&scoped.params.map);
        merged
    }
}
