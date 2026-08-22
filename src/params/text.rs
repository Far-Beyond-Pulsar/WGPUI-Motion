use crate::value::{Scalar, Unit};

use super::Params;

/// Typography parameters.
///
/// Font size and line height are expressed in logical pixels; font weight on
/// the standard 100..=900 scale; letter spacing in em units.
pub trait TextParams: Sized {
    fn font_size(self, px: f32) -> Self;
    fn font_weight(self, weight: f32) -> Self;
    fn letter_spacing(self, em: f32) -> Self;
}

impl TextParams for Params {
    fn font_size(self, px: f32) -> Self {
        self.put(Scalar::FontSize, Unit::Px, px)
    }

    fn font_weight(self, weight: f32) -> Self {
        self.put(Scalar::FontWeight, Unit::Px, weight)
    }

    fn letter_spacing(self, em: f32) -> Self {
        self.put(Scalar::LetterSpacing, Unit::Px, em)
    }
}
