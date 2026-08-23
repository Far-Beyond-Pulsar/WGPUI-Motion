//! Style parameters — the unit every effect speaks.
//!
//! [`Params`] is a chained builder over independently-targetable style
//! numbers. Multi-number properties (colors, radii, edges, shadows) expose
//! their sub-fields individually, web-style: `bg_alpha(0.4)` animates only
//! the alpha channel, `radius_top_left(8.)` only one corner.
//!
//! The surface is split into one module per property family behind extension
//! traits (`LayoutParams`, `SpacingParams`, ...). Downstream crates can add
//! their own families the same way by writing scalars through
//! [`Params::raw`].

mod color;
mod core;
mod corner;
mod layout;
mod shadow;
mod spacing;
mod text;
mod visual;

pub use color::{ColorParams, StopAt};
pub use corner::RadiusParams;
pub use layout::LayoutParams;
pub use shadow::{ShadowAt, ShadowParams};
pub use spacing::SpacingParams;
pub use text::TextParams;
pub use visual::VisualParams;

use crate::value::ValueMap;

/// A set of style parameters to animate toward.
///
/// ```
/// use wgpui_motion::prelude::*;
///
/// let p = Params::new()
///     .opacity(0.5)
///     .width_px(120.)
///     .radius_top_left(8.);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Params {
    pub(crate) map: ValueMap,
}

impl Params {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// The recorded targets as a value map.
    pub fn map(&self) -> &ValueMap {
        &self.map
    }

    /// Wrap an existing value map as params.
    pub fn from_values(map: ValueMap) -> Self {
        Self { map }
    }
}
