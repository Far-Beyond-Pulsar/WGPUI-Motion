use crate::value::{Scalar, Unit};

use super::Params;

/// Box-shadow parameters. The primary (first) shadow is animated; additional
/// shadows follow along by keeping their relative offsets.
pub trait ShadowParams: Sized {
    fn shadow_offset_x(self, px: f32) -> Self;
    fn shadow_offset_y(self, px: f32) -> Self;
    fn shadow_blur(self, px: f32) -> Self;
    fn shadow_spread(self, px: f32) -> Self;
}

impl ShadowParams for Params {
    fn shadow_offset_x(self, px: f32) -> Self {
        self.put(Scalar::ShadowOffsetX, Unit::Px, px)
    }

    fn shadow_offset_y(self, px: f32) -> Self {
        self.put(Scalar::ShadowOffsetY, Unit::Px, px)
    }

    fn shadow_blur(self, px: f32) -> Self {
        self.put(Scalar::ShadowBlur, Unit::Px, px)
    }

    fn shadow_spread(self, px: f32) -> Self {
        self.put(Scalar::ShadowSpread, Unit::Px, px)
    }
}
