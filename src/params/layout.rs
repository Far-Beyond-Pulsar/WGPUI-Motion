use crate::value::{Axis, Scalar, Unit};

use super::Params;

/// Size and flex layout parameters.
pub trait LayoutParams: Sized {
    fn width(self, fraction: f32) -> Self;
    fn height(self, fraction: f32) -> Self;
    fn width_px(self, px: f32) -> Self;
    fn height_px(self, px: f32) -> Self;
    fn min_width_px(self, px: f32) -> Self;
    fn min_height_px(self, px: f32) -> Self;
    fn max_width_px(self, px: f32) -> Self;
    fn max_height_px(self, px: f32) -> Self;
    fn aspect_ratio(self, ratio: f32) -> Self;
    fn flex_grow(self, v: f32) -> Self;
    fn flex_shrink(self, v: f32) -> Self;
}

impl LayoutParams for Params {
    fn width(self, fraction: f32) -> Self {
        self.put(Scalar::Size(Axis::Horizontal), Unit::Fraction, fraction)
    }

    fn height(self, fraction: f32) -> Self {
        self.put(Scalar::Size(Axis::Vertical), Unit::Fraction, fraction)
    }

    fn width_px(self, px: f32) -> Self {
        self.put(Scalar::Size(Axis::Horizontal), Unit::Px, px)
    }

    fn height_px(self, px: f32) -> Self {
        self.put(Scalar::Size(Axis::Vertical), Unit::Px, px)
    }

    fn min_width_px(self, px: f32) -> Self {
        self.put(Scalar::MinSize(Axis::Horizontal), Unit::Px, px)
    }

    fn min_height_px(self, px: f32) -> Self {
        self.put(Scalar::MinSize(Axis::Vertical), Unit::Px, px)
    }

    fn max_width_px(self, px: f32) -> Self {
        self.put(Scalar::MaxSize(Axis::Horizontal), Unit::Px, px)
    }

    fn max_height_px(self, px: f32) -> Self {
        self.put(Scalar::MaxSize(Axis::Vertical), Unit::Px, px)
    }

    fn aspect_ratio(self, ratio: f32) -> Self {
        self.put(Scalar::AspectRatio, Unit::Px, ratio)
    }

    fn flex_grow(self, v: f32) -> Self {
        self.put(Scalar::FlexGrow, Unit::Px, v)
    }

    fn flex_shrink(self, v: f32) -> Self {
        self.put(Scalar::FlexShrink, Unit::Px, v)
    }
}
