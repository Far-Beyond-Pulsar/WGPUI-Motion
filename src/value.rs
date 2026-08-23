/// Timing channels, mirroring how CSS groups transition properties.
///
/// Scalars are classified into channels so different groups can move at
/// different speeds: `Transition::colors(...)` retimes exactly the fill
/// channel, and so on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Channel {
    /// Positioning: `inset` offsets.
    Position,
    /// Layout: sizes, aspect ratio, flex factors.
    Layout,
    /// Spacing: margin, padding, gap, border widths.
    Spacing,
    /// Border color.
    Border,
    /// Fill: background color channels.
    Fill,
    /// Text: font metrics and text colors.
    Text,
    /// Effects: opacity, radii, shadows, blurs.
    Effects,
}

/// All channels, in stable order.
pub const ALL_CHANNELS: [Channel; 7] = [
    Channel::Position,
    Channel::Layout,
    Channel::Spacing,
    Channel::Border,
    Channel::Fill,
    Channel::Text,
    Channel::Effects,
];

/// One of two layout axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    Horizontal,
    Vertical,
}

/// One edge of a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Edge {
    Top,
    Right,
    Bottom,
    Left,
}

/// One corner of a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomRight,
    BottomLeft,
}

/// Which color slot a color-channel scalar addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorSlot {
    /// Element background fill (solid fills and the legacy primary tint of
    /// gradients — animating these converges every gradient stop).
    Background,
    /// One gradient stop of the background fill. Index `n` addresses
    /// `background.colors[n]` individually.
    BackgroundStop(usize),
    /// Border color.
    Border,
    /// Text (foreground) color.
    Text,
    /// Text background color.
    TextBackground,
    /// One gradient stop of the text color.
    TextStop(usize),
    /// Box shadow color. Index `n` addresses `box_shadow[n]`.
    Shadow(usize),
}

/// A color channel within a [`ColorSlot`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorChannel {
    Hue,
    Saturation,
    Lightness,
    Alpha,
}

/// The unit a stored length value is expressed in.
///
/// Effects only blend values sharing a unit; crossing units flips discretely
/// at the midpoint, matching CSS discrete-transition behavior.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    /// Logical pixels.
    Px,
    /// Relative fraction of the parent axis (`0.0..=1.0`).
    Fraction,
}

/// A single animated number with its unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Value {
    pub unit: Unit,
    pub amount: f32,
}

impl Value {
    pub const fn px(amount: f32) -> Self {
        Self {
            unit: Unit::Px,
            amount,
        }
    }

    pub const fn fraction(amount: f32) -> Self {
        Self {
            unit: Unit::Fraction,
            amount,
        }
    }

    /// Whether blending toward `other` is meaningful.
    pub fn blendable_with(&self, other: &Value) -> bool {
        self.unit == other.unit
    }

    pub fn blend(&self, to: &Value, t: f32) -> Value {
        Value {
            unit: self.unit,
            amount: self.amount + (to.amount - self.amount) * t,
        }
    }
}

/// Address of one animatable number inside an element's style.
///
/// Every visual property decomposes into these scalars; multi-number params
/// (colors, radii, shadows, edges) expose their sub-fields individually so
/// effects can target any subset — the same way web frameworks treat
/// `border-radius` corners or transform axes as independent properties.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scalar {
    Opacity,
    AspectRatio,
    FlexGrow,
    FlexShrink,
    Blur,
    BackdropBlur,
    ScrollbarWidth,
    FontSize,
    FontWeight,
    LineHeight,
    LetterSpacing,
    Inset(Edge),
    Margin(Edge),
    Padding(Edge),
    BorderWidth(Edge),
    Gap(Axis),
    Size(Axis),
    MinSize(Axis),
    MaxSize(Axis),
    Radius(Corner),
    /// X offset of `box_shadow[n]`.
    ShadowOffsetX(usize),
    /// Y offset of `box_shadow[n]`.
    ShadowOffsetY(usize),
    /// Blur radius of `box_shadow[n]`.
    ShadowBlur(usize),
    /// Spread radius of `box_shadow[n]`.
    ShadowSpread(usize),
    /// Angle of the background linear gradient, in degrees.
    GradientAngle,
    /// Position (0.0..=1.0) of background gradient stop `n`.
    GradientStopPos(usize),
    /// Percentage (0.0..=1.0) of text gradient stop `n`.
    TextStopPos(usize),
    Color(ColorSlot, ColorChannel),
}

impl Scalar {
    /// The timing channel this scalar belongs to.
    pub fn channel(self) -> Channel {
        match self {
            Scalar::Inset(_) => Channel::Position,
            Scalar::Size(_)
            | Scalar::MinSize(_)
            | Scalar::MaxSize(_)
            | Scalar::AspectRatio
            | Scalar::FlexGrow
            | Scalar::FlexShrink => Channel::Layout,
            Scalar::Margin(_) | Scalar::Padding(_) | Scalar::Gap(_) | Scalar::BorderWidth(_) => {
                Channel::Spacing
            }
            Scalar::Color(ColorSlot::Border, _) => Channel::Border,
            Scalar::Color(ColorSlot::Background | ColorSlot::BackgroundStop(_), _) => Channel::Fill,
            Scalar::Color(
                ColorSlot::Text | ColorSlot::TextBackground | ColorSlot::TextStop(_),
                _,
            ) => Channel::Text,
            Scalar::Color(ColorSlot::Shadow(_), _) => Channel::Effects,
            Scalar::FontSize | Scalar::FontWeight | Scalar::LineHeight | Scalar::LetterSpacing => {
                Channel::Text
            }
            // Gradient geometry rides with the fill channel: stops and angles
            // belong to the gradient they describe.
            Scalar::GradientAngle | Scalar::GradientStopPos(_) => Channel::Fill,
            Scalar::TextStopPos(_) => Channel::Text,
            Scalar::Opacity
            | Scalar::Radius(_)
            | Scalar::ShadowOffsetX(_)
            | Scalar::ShadowOffsetY(_)
            | Scalar::ShadowBlur(_)
            | Scalar::ShadowSpread(_)
            | Scalar::Blur
            | Scalar::BackdropBlur
            | Scalar::ScrollbarWidth => Channel::Effects,
        }
    }

    /// Hue channels wrap around; they blend along the shortest arc.
    pub fn is_hue(self) -> bool {
        matches!(self, Scalar::Color(_, ColorChannel::Hue))
    }

    /// Which box-shadow this scalar addresses, if any.
    pub fn shadow_index(self) -> Option<usize> {
        match self {
            Scalar::ShadowOffsetX(i)
            | Scalar::ShadowOffsetY(i)
            | Scalar::ShadowBlur(i)
            | Scalar::ShadowSpread(i) => Some(i),
            Scalar::Color(ColorSlot::Shadow(i), _) => Some(i),
            _ => None,
        }
    }
}

/// An ordered map of scalar addresses to values.
///
/// Deliberately tiny and allocation-light: element style deltas rarely exceed
/// a few dozen entries per frame.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct ValueMap {
    entries: Vec<(Scalar, Value)>,
}

impl ValueMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, scalar: Scalar) -> Option<Value> {
        self.entries
            .iter()
            .find(|(s, _)| *s == scalar)
            .map(|(_, v)| *v)
    }

    pub fn set(&mut self, scalar: Scalar, value: impl Into<Value>) {
        let value = value.into();
        if let Some(slot) = self.entries.iter_mut().find(|(s, _)| *s == scalar) {
            slot.1 = value;
        } else {
            self.entries.push((scalar, value));
        }
    }

    pub fn extend(&mut self, other: &ValueMap) {
        for (scalar, value) in &other.entries {
            self.set(*scalar, *value);
        }
    }

    /// Scalars present here but absent from `other`.
    pub fn keys_not_in(&self, other: &ValueMap) -> Vec<Scalar> {
        self.entries
            .iter()
            .filter(|(s, _)| other.get(*s).is_none())
            .map(|(s, _)| *s)
            .collect()
    }

    pub fn iter(&self) -> impl Iterator<Item = (Scalar, Value)> + '_ {
        self.entries.iter().copied()
    }

    /// Remove every entry for `scalars`.
    pub fn remove_all(&mut self, scalars: &[Scalar]) {
        self.entries.retain(|(s, _)| !scalars.contains(s));
    }
}

impl From<f32> for Value {
    fn from(amount: f32) -> Self {
        Value::px(amount)
    }
}

/// Blend two values for `scalar`, handling hue wrapping and unit mismatches.
pub fn blend_scalar(scalar: Scalar, from: Value, to: Value, t: f32) -> Value {
    if !from.blendable_with(&to) {
        return if t < 0.5 { from } else { to };
    }
    if scalar.is_hue() {
        let mut d = (to.amount - from.amount) % 1.0;
        if d > 0.5 {
            d -= 1.0;
        } else if d < -0.5 {
            d += 1.0;
        }
        return Value {
            unit: from.unit,
            amount: (from.amount + d * t).rem_euclid(1.0),
        };
    }
    from.blend(&to, t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(unused_imports)]
    use crate::value::{Axis, ColorChannel, ColorSlot, Corner, Edge};

    #[test]
    fn map_set_is_upsert() {
        let mut m = ValueMap::new();
        m.set(Scalar::Opacity, 0.5);
        m.set(Scalar::Opacity, 1.0);
        assert_eq!(m.len(), 1);
        assert_eq!(m.get(Scalar::Opacity).unwrap().amount, 1.0);
    }

    #[test]
    fn hue_blends_shortest_path() {
        let from = Value::px(0.9);
        let to = Value::px(0.05);
        let mid = blend_scalar(
            Scalar::Color(ColorSlot::Background, ColorChannel::Hue),
            from,
            to,
            0.5,
        );
        assert!((mid.amount - 0.975).abs() < 1e-4);
    }

    #[test]
    fn unit_mismatch_flips_at_half() {
        let px = Value::px(100.);
        let frac = Value::fraction(0.5);
        let early = blend_scalar(Scalar::Size(Axis::Horizontal), px, frac, 0.25);
        let late = blend_scalar(Scalar::Size(Axis::Horizontal), px, frac, 0.75);
        assert_eq!(early, px);
        assert_eq!(late, frac);
    }

    #[test]
    fn channels_are_classified() {
        assert_eq!(Scalar::Margin(Edge::Left).channel(), Channel::Spacing);
        assert_eq!(
            Scalar::Color(ColorSlot::Background, ColorChannel::Alpha).channel(),
            Channel::Fill
        );
        assert_eq!(Scalar::Radius(Corner::TopLeft).channel(), Channel::Effects);
    }
}
