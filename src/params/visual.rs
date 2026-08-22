use crate::value::{Scalar, Unit};

use super::Params;

/// Visual effects parameters: opacity and blurs.
pub trait VisualParams: Sized {
    fn opacity(self, v: f32) -> Self;
    /// Gaussian blur on the element's own content.
    fn blur(self, px: f32) -> Self;
    /// Blur on the content rendered behind the element (backdrop-filter).
    fn backdrop_blur(self, px: f32) -> Self;
}

impl VisualParams for Params {
    fn opacity(self, v: f32) -> Self {
        self.put(Scalar::Opacity, Unit::Px, v)
    }

    fn blur(self, px: f32) -> Self {
        self.put(Scalar::Blur, Unit::Px, px)
    }

    fn backdrop_blur(self, px: f32) -> Self {
        self.put(Scalar::BackdropBlur, Unit::Px, px)
    }
}
