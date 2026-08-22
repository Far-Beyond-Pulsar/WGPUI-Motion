use crate::value::{Corner, Scalar, Unit};

use super::Params;

/// Corner radius parameters, each corner independently targetable.
pub trait RadiusParams: Sized {
    fn radius_all(self, px: f32) -> Self;
    fn radius_top_left(self, px: f32) -> Self;
    fn radius_top_right(self, px: f32) -> Self;
    fn radius_bottom_right(self, px: f32) -> Self;
    fn radius_bottom_left(self, px: f32) -> Self;
}

impl RadiusParams for Params {
    fn radius_all(self, px: f32) -> Self {
        let mut out = self;
        for corner in [
            Corner::TopLeft,
            Corner::TopRight,
            Corner::BottomRight,
            Corner::BottomLeft,
        ] {
            out = out.put(Scalar::Radius(corner), Unit::Px, px);
        }
        out
    }

    fn radius_top_left(self, px: f32) -> Self {
        self.put(Scalar::Radius(Corner::TopLeft), Unit::Px, px)
    }

    fn radius_top_right(self, px: f32) -> Self {
        self.put(Scalar::Radius(Corner::TopRight), Unit::Px, px)
    }

    fn radius_bottom_right(self, px: f32) -> Self {
        self.put(Scalar::Radius(Corner::BottomRight), Unit::Px, px)
    }

    fn radius_bottom_left(self, px: f32) -> Self {
        self.put(Scalar::Radius(Corner::BottomLeft), Unit::Px, px)
    }
}
