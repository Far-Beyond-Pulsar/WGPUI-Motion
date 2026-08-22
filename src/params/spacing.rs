use crate::value::{Axis, Edge, Scalar, Unit};

use super::Params;

/// Box-edge spacing parameters: inset, margin, padding, border widths, gap.
///
/// Every edge is independently targetable — the longhand form of the CSS
/// `margin: t r b l` shorthand.
pub trait SpacingParams: Sized {
    fn inset_top(self, px: f32) -> Self;
    fn inset_right(self, px: f32) -> Self;
    fn inset_bottom(self, px: f32) -> Self;
    fn inset_left(self, px: f32) -> Self;
    fn margin_top(self, px: f32) -> Self;
    fn margin_right(self, px: f32) -> Self;
    fn margin_bottom(self, px: f32) -> Self;
    fn margin_left(self, px: f32) -> Self;
    fn padding_top(self, px: f32) -> Self;
    fn padding_right(self, px: f32) -> Self;
    fn padding_bottom(self, px: f32) -> Self;
    fn padding_left(self, px: f32) -> Self;
    fn border_width_top(self, px: f32) -> Self;
    fn border_width_right(self, px: f32) -> Self;
    fn border_width_bottom(self, px: f32) -> Self;
    fn border_width_left(self, px: f32) -> Self;
    fn gap_x(self, px: f32) -> Self;
    fn gap_y(self, px: f32) -> Self;
}

impl SpacingParams for Params {
    fn inset_top(self, px: f32) -> Self {
        self.put(Scalar::Inset(Edge::Top), Unit::Px, px)
    }

    fn inset_right(self, px: f32) -> Self {
        self.put(Scalar::Inset(Edge::Right), Unit::Px, px)
    }

    fn inset_bottom(self, px: f32) -> Self {
        self.put(Scalar::Inset(Edge::Bottom), Unit::Px, px)
    }

    fn inset_left(self, px: f32) -> Self {
        self.put(Scalar::Inset(Edge::Left), Unit::Px, px)
    }

    fn margin_top(self, px: f32) -> Self {
        self.put(Scalar::Margin(Edge::Top), Unit::Px, px)
    }

    fn margin_right(self, px: f32) -> Self {
        self.put(Scalar::Margin(Edge::Right), Unit::Px, px)
    }

    fn margin_bottom(self, px: f32) -> Self {
        self.put(Scalar::Margin(Edge::Bottom), Unit::Px, px)
    }

    fn margin_left(self, px: f32) -> Self {
        self.put(Scalar::Margin(Edge::Left), Unit::Px, px)
    }

    fn padding_top(self, px: f32) -> Self {
        self.put(Scalar::Padding(Edge::Top), Unit::Px, px)
    }

    fn padding_right(self, px: f32) -> Self {
        self.put(Scalar::Padding(Edge::Right), Unit::Px, px)
    }

    fn padding_bottom(self, px: f32) -> Self {
        self.put(Scalar::Padding(Edge::Bottom), Unit::Px, px)
    }

    fn padding_left(self, px: f32) -> Self {
        self.put(Scalar::Padding(Edge::Left), Unit::Px, px)
    }

    fn border_width_top(self, px: f32) -> Self {
        self.put(Scalar::BorderWidth(Edge::Top), Unit::Px, px)
    }

    fn border_width_right(self, px: f32) -> Self {
        self.put(Scalar::BorderWidth(Edge::Right), Unit::Px, px)
    }

    fn border_width_bottom(self, px: f32) -> Self {
        self.put(Scalar::BorderWidth(Edge::Bottom), Unit::Px, px)
    }

    fn border_width_left(self, px: f32) -> Self {
        self.put(Scalar::BorderWidth(Edge::Left), Unit::Px, px)
    }

    fn gap_x(self, px: f32) -> Self {
        self.put(Scalar::Gap(Axis::Horizontal), Unit::Px, px)
    }

    fn gap_y(self, px: f32) -> Self {
        self.put(Scalar::Gap(Axis::Vertical), Unit::Px, px)
    }
}
