//! The single module that translates between WGPUI style refinements and the
//! numeric [`Scalar`] substrate. Everything else in the crate is pure math.

use wgpui::{
    AbsoluteLength, Background, BackgroundTag, BoxShadow, DefiniteLength, EdgesRefinement, Fill,
    Filter, Hsla, Length, StyleRefinement, TextColor, TextColorTag, point, px,
};

use crate::value::{
    Axis, Channel, ColorChannel, ColorSlot, Corner, Edge, Scalar, Unit, Value, ValueMap,
};

/// Resolve a [`Length`] into a unit-tagged value, or `None` when it cannot
/// animate (auto lengths are discrete).
fn length_to_value(length: &Length, rem: f32) -> Option<Value> {
    match length {
        Length::Definite(definite) => definite_to_value(definite, rem),
        Length::Auto => None,
    }
}

fn definite_to_value(definite: &DefiniteLength, rem: f32) -> Option<Value> {
    match definite {
        DefiniteLength::Absolute(AbsoluteLength::Pixels(p)) => Some(Value::px(f32::from(*p))),
        DefiniteLength::Absolute(AbsoluteLength::Rems(r)) => Some(Value::px(r.0 * rem)),
        DefiniteLength::Fraction(f) => Some(Value::fraction(*f)),
    }
}

fn absolute_to_value(absolute: &AbsoluteLength, rem: f32) -> Value {
    match absolute {
        AbsoluteLength::Pixels(p) => Value::px(f32::from(*p)),
        AbsoluteLength::Rems(r) => Value::px(r.0 * rem),
    }
}

fn value_to_length(value: Value) -> Length {
    match value.unit {
        Unit::Px => Length::Definite(DefiniteLength::Absolute(AbsoluteLength::Pixels(px(
            value.amount
        )))),
        Unit::Fraction => Length::Definite(DefiniteLength::Fraction(value.amount)),
    }
}

fn value_to_definite(value: Value) -> DefiniteLength {
    match value.unit {
        Unit::Px => DefiniteLength::Absolute(AbsoluteLength::Pixels(px(value.amount))),
        Unit::Fraction => DefiniteLength::Fraction(value.amount),
    }
}

/// Representative color of a background fill: the solid color for solid and
/// pattern fills, the first stop for gradients.
fn bg_primary_color(bg: &Background) -> Hsla {
    match bg.tag {
        BackgroundTag::Solid | BackgroundTag::PatternSlash => bg.solid,
        BackgroundTag::LinearGradient | BackgroundTag::RadialGradient => bg.colors[0].color,
    }
}

fn text_color_primary(color: &TextColor) -> Hsla {
    match color.tag {
        TextColorTag::Solid => color.solid,
        TextColorTag::LinearGradient => color.colors[0].color,
    }
}

fn write_color_channels(map: &mut ValueMap, slot: ColorSlot, color: Hsla) {
    map.set(Scalar::Color(slot, ColorChannel::Hue), Value::px(color.h));
    map.set(
        Scalar::Color(slot, ColorChannel::Saturation),
        Value::px(color.s),
    );
    map.set(
        Scalar::Color(slot, ColorChannel::Lightness),
        Value::px(color.l),
    );
    map.set(Scalar::Color(slot, ColorChannel::Alpha), Value::px(color.a));
}

/// Decompose a target refinement into its animatable scalars.
pub fn decompose(style: &StyleRefinement, rem: f32) -> ValueMap {
    let mut out = ValueMap::new();

    if let Some(opacity) = style.opacity {
        out.set(Scalar::Opacity, Value::px(opacity));
    }
    if let Some(ratio) = style.aspect_ratio {
        out.set(Scalar::AspectRatio, Value::px(ratio));
    }

    macro_rules! edge_lengths {
        ($refinement:expr, $ctor:expr) => {
            for (edge, value) in [
                (Edge::Top, &$refinement.top),
                (Edge::Right, &$refinement.right),
                (Edge::Bottom, &$refinement.bottom),
                (Edge::Left, &$refinement.left),
            ] {
                if let Some(v) = value.as_ref().and_then(|v| length_to_value(v, rem)) {
                    out.set($ctor(edge), v);
                }
            }
        };
    }

    edge_lengths!(style.inset, Scalar::Inset);
    edge_lengths!(style.margin, Scalar::Margin);

    for (edge, value) in [
        (Edge::Top, &style.padding.top),
        (Edge::Right, &style.padding.right),
        (Edge::Bottom, &style.padding.bottom),
        (Edge::Left, &style.padding.left),
    ] {
        if let Some(v) = value.as_ref().and_then(|d| definite_to_value(d, rem)) {
            out.set(Scalar::Padding(edge), v);
        }
    }

    for (edge, value) in [
        (Edge::Top, &style.border_widths.top),
        (Edge::Right, &style.border_widths.right),
        (Edge::Bottom, &style.border_widths.bottom),
        (Edge::Left, &style.border_widths.left),
    ] {
        if let Some(v) = value.as_ref().map(|a| absolute_to_value(a, rem)) {
            out.set(Scalar::BorderWidth(edge), v);
        }
    }

    for (axis, value) in [
        (Axis::Horizontal, &style.gap.width),
        (Axis::Vertical, &style.gap.height),
    ] {
        if let Some(v) = value.as_ref().and_then(|d| definite_to_value(d, rem)) {
            out.set(Scalar::Gap(axis), v);
        }
    }

    macro_rules! size_lengths {
        ($refinement:expr, $ctor:expr) => {
            for (axis, value) in [
                (Axis::Horizontal, &$refinement.width),
                (Axis::Vertical, &$refinement.height),
            ] {
                if let Some(v) = value.as_ref().and_then(|v| length_to_value(v, rem)) {
                    out.set($ctor(axis), v);
                }
            }
        };
    }

    size_lengths!(style.size, Scalar::Size);
    size_lengths!(style.min_size, Scalar::MinSize);
    size_lengths!(style.max_size, Scalar::MaxSize);

    if let Some(v) = style.flex_grow {
        out.set(Scalar::FlexGrow, Value::px(v));
    }
    if let Some(v) = style.flex_shrink {
        out.set(Scalar::FlexShrink, Value::px(v));
    }

    for (corner, value) in [
        (Corner::TopLeft, &style.corner_radii.top_left),
        (Corner::TopRight, &style.corner_radii.top_right),
        (Corner::BottomRight, &style.corner_radii.bottom_right),
        (Corner::BottomLeft, &style.corner_radii.bottom_left),
    ] {
        if let Some(v) = value.as_ref() {
            out.set(Scalar::Radius(corner), absolute_to_value(v, rem));
        }
    }

    if let Some(Fill::Color(bg)) = &style.background {
        // Legacy primary decomposition first: animating these channels keeps
        // converging every gradient stop toward the animated tint.
        write_color_channels(&mut out, ColorSlot::Background, bg_primary_color(bg));
        if matches!(
            bg.tag,
            BackgroundTag::LinearGradient | BackgroundTag::RadialGradient
        ) {
            // Gradient-aware decomposition: per-stop colors, positions and the
            // angle are individually addressable, web-style.
            out.set(Scalar::GradientAngle, Value::px(bg.param0));
            for (index, stop) in bg.colors.iter().enumerate() {
                write_color_channels(&mut out, ColorSlot::BackgroundStop(index), stop.color);
                out.set(
                    Scalar::GradientStopPos(index),
                    Value::fraction(stop.position),
                );
            }
        }
    }
    if let Some(border) = style.border_color {
        write_color_channels(&mut out, ColorSlot::Border, border);
    }

    if let Some(shadows) = &style.box_shadow {
        for (index, shadow) in shadows.iter().enumerate() {
            out.set(
                Scalar::ShadowOffsetX(index),
                Value::px(f32::from(shadow.offset.x)),
            );
            out.set(
                Scalar::ShadowOffsetY(index),
                Value::px(f32::from(shadow.offset.y)),
            );
            out.set(
                Scalar::ShadowBlur(index),
                Value::px(f32::from(shadow.blur_radius)),
            );
            out.set(
                Scalar::ShadowSpread(index),
                Value::px(f32::from(shadow.spread_radius)),
            );
            write_color_channels(&mut out, ColorSlot::Shadow(index), shadow.color);
        }
    }

    if let Some(Filter::Blur(radius)) = style.filter.as_ref().and_then(|f| f.first()) {
        out.set(Scalar::Blur, Value::px(f32::from(*radius)));
    }
    if let Some(Filter::Blur(radius)) = style.backdrop_filter.as_ref().and_then(|f| f.first()) {
        out.set(Scalar::BackdropBlur, Value::px(f32::from(*radius)));
    }

    if let Some(text) = &style.text {
        if let Some(color) = &text.color {
            write_color_channels(&mut out, ColorSlot::Text, text_color_primary(color));
            if color.tag == TextColorTag::LinearGradient {
                for (index, stop) in color.colors.iter().enumerate() {
                    write_color_channels(&mut out, ColorSlot::TextStop(index), stop.color);
                    out.set(Scalar::TextStopPos(index), Value::fraction(stop.percentage));
                }
            }
        }
        if let Some(color) = text.background_color {
            write_color_channels(&mut out, ColorSlot::TextBackground, color);
        }
        if let Some(size) = text.font_size {
            out.set(Scalar::FontSize, absolute_to_value(&size, rem));
        }
        if let Some(weight) = text.font_weight {
            out.set(Scalar::FontWeight, Value::px(weight.0));
        }
        if let Some(spacing) = text.letter_spacing {
            out.set(Scalar::LetterSpacing, Value::px(spacing));
        }
    }

    out
}

fn set_edge(edges: &mut EdgesRefinement<Length>, edge: Edge, value: Value) {
    let slot = match edge {
        Edge::Top => &mut edges.top,
        Edge::Right => &mut edges.right,
        Edge::Bottom => &mut edges.bottom,
        Edge::Left => &mut edges.left,
    };
    *slot = Some(value_to_length(value));
}

fn set_definite_edge(edges: &mut EdgesRefinement<DefiniteLength>, edge: Edge, value: Value) {
    let slot = match edge {
        Edge::Top => &mut edges.top,
        Edge::Right => &mut edges.right,
        Edge::Bottom => &mut edges.bottom,
        Edge::Left => &mut edges.left,
    };
    *slot = Some(value_to_definite(value));
}

fn apply_hsla(target: &mut Hsla, channel: ColorChannel, amount: f32) {
    match channel {
        ColorChannel::Hue => target.h = amount,
        ColorChannel::Saturation => target.s = amount,
        ColorChannel::Lightness => target.l = amount,
        ColorChannel::Alpha => target.a = amount,
    }
}

/// Access `box_shadow[index]`, materializing shadows on demand so effects can
/// target a glow the base style never declared:
///
/// - No shadows at all → seed one transparent zero shadow.
/// - Index beyond the list → extend by duplicating the last existing shadow,
///   so layered glows start from the element's current look and animate
///   coherently instead of popping in from nothing.
fn shadow_slot(style: &mut StyleRefinement, index: usize) -> Option<&mut BoxShadow> {
    let shadows = style.box_shadow.get_or_insert_with(Vec::new);
    if shadows.is_empty() {
        shadows.push(BoxShadow {
            color: Hsla::transparent_black(),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(0.),
        });
    }
    while shadows.len() <= index {
        let last = shadows.last()?.clone();
        shadows.push(last);
    }
    shadows.get_mut(index)
}

fn apply_background_channel(bg: &mut Background, channel: ColorChannel, amount: f32) {
    match bg.tag {
        BackgroundTag::Solid | BackgroundTag::PatternSlash => {
            apply_hsla(&mut bg.solid, channel, amount)
        }
        // Gradients converge toward the animated tint: every stop receives
        // the channel value so multi-stop fills animate coherently.
        BackgroundTag::LinearGradient | BackgroundTag::RadialGradient => {
            for stop in &mut bg.colors {
                apply_hsla(&mut stop.color, channel, amount);
            }
            apply_hsla(&mut bg.solid, channel, amount);
        }
    }
}

fn apply_text_color_channel(color: &mut TextColor, channel: ColorChannel, amount: f32) {
    match color.tag {
        TextColorTag::Solid => apply_hsla(&mut color.solid, channel, amount),
        TextColorTag::LinearGradient => {
            for stop in &mut color.colors {
                apply_hsla(&mut stop.color, channel, amount);
            }
        }
    }
}

/// Write animated scalar values onto a refinement.
///
/// Only scalars present in `values` are touched; everything else keeps its
/// current state, letting callers layer effect output over a snapped target.
pub fn apply_values(style: &mut StyleRefinement, values: &ValueMap) {
    for (scalar, value) in values.iter() {
        match scalar {
            Scalar::Opacity => style.opacity = Some(value.amount),
            Scalar::AspectRatio => style.aspect_ratio = Some(value.amount),
            Scalar::FlexGrow => style.flex_grow = Some(value.amount),
            Scalar::FlexShrink => style.flex_shrink = Some(value.amount),

            Scalar::Inset(edge) => set_edge(&mut style.inset, edge, value),
            Scalar::Margin(edge) => set_edge(&mut style.margin, edge, value),
            Scalar::Padding(edge) => set_definite_edge(&mut style.padding, edge, value),
            Scalar::Gap(axis) => {
                let slot = match axis {
                    Axis::Horizontal => &mut style.gap.width,
                    Axis::Vertical => &mut style.gap.height,
                };
                *slot = Some(value_to_definite(value));
            }
            Scalar::BorderWidth(edge) => {
                let slot = match edge {
                    Edge::Top => &mut style.border_widths.top,
                    Edge::Right => &mut style.border_widths.right,
                    Edge::Bottom => &mut style.border_widths.bottom,
                    Edge::Left => &mut style.border_widths.left,
                };
                *slot = Some(AbsoluteLength::Pixels(px(value.amount)));
            }

            Scalar::Size(axis) => {
                let slot = match axis {
                    Axis::Horizontal => &mut style.size.width,
                    Axis::Vertical => &mut style.size.height,
                };
                *slot = Some(value_to_length(value));
            }
            Scalar::MinSize(axis) => {
                let slot = match axis {
                    Axis::Horizontal => &mut style.min_size.width,
                    Axis::Vertical => &mut style.min_size.height,
                };
                *slot = Some(value_to_length(value));
            }
            Scalar::MaxSize(axis) => {
                let slot = match axis {
                    Axis::Horizontal => &mut style.max_size.width,
                    Axis::Vertical => &mut style.max_size.height,
                };
                *slot = Some(value_to_length(value));
            }

            Scalar::Radius(corner) => {
                let slot = match corner {
                    Corner::TopLeft => &mut style.corner_radii.top_left,
                    Corner::TopRight => &mut style.corner_radii.top_right,
                    Corner::BottomRight => &mut style.corner_radii.bottom_right,
                    Corner::BottomLeft => &mut style.corner_radii.bottom_left,
                };
                *slot = Some(AbsoluteLength::Pixels(px(value.amount)));
            }

            Scalar::Color(slot, channel) => match slot {
                ColorSlot::Background => {
                    if let Some(Fill::Color(bg)) = style.background.as_mut() {
                        apply_background_channel(bg, channel, value.amount);
                    }
                }
                ColorSlot::BackgroundStop(index) => {
                    if let Some(Fill::Color(bg)) = style.background.as_mut()
                        && let Some(stop) = bg.colors.get_mut(index)
                    {
                        apply_hsla(&mut stop.color, channel, value.amount);
                    }
                }
                ColorSlot::Border => {
                    if let Some(border) = style.border_color.as_mut() {
                        apply_hsla(border, channel, value.amount);
                    }
                }
                ColorSlot::Text => {
                    if let Some(color) = style.text.as_mut().and_then(|t| t.color.as_mut()) {
                        apply_text_color_channel(color, channel, value.amount);
                    }
                }
                ColorSlot::TextStop(index) => {
                    if let Some(color) = style.text.as_mut().and_then(|t| t.color.as_mut())
                        && let Some(stop) = color.colors.get_mut(index)
                    {
                        apply_hsla(&mut stop.color, channel, value.amount);
                    }
                }
                ColorSlot::TextBackground => {
                    if let Some(color) = style
                        .text
                        .as_mut()
                        .and_then(|t| t.background_color.as_mut())
                    {
                        apply_hsla(color, channel, value.amount);
                    }
                }
                ColorSlot::Shadow(index) => {
                    if let Some(shadow) = shadow_slot(style, index) {
                        apply_hsla(&mut shadow.color, channel, value.amount);
                    }
                }
            },

            Scalar::ShadowOffsetX(index) => {
                if let Some(shadow) = shadow_slot(style, index) {
                    shadow.offset.x = px(value.amount);
                }
            }
            Scalar::ShadowOffsetY(index) => {
                if let Some(shadow) = shadow_slot(style, index) {
                    shadow.offset.y = px(value.amount);
                }
            }
            Scalar::ShadowBlur(index) => {
                if let Some(shadow) = shadow_slot(style, index) {
                    shadow.blur_radius = px(value.amount);
                }
            }
            Scalar::ShadowSpread(index) => {
                if let Some(shadow) = shadow_slot(style, index) {
                    shadow.spread_radius = px(value.amount);
                }
            }

            Scalar::GradientAngle => {
                if let Some(Fill::Color(bg)) = style.background.as_mut()
                    && bg.tag == BackgroundTag::LinearGradient
                {
                    bg.param0 = value.amount;
                }
            }
            Scalar::GradientStopPos(index) => {
                if let Some(Fill::Color(bg)) = style.background.as_mut()
                    && let Some(stop) = bg.colors.get_mut(index)
                {
                    stop.position = value.amount;
                }
            }
            Scalar::TextStopPos(index) => {
                if let Some(color) = style.text.as_mut().and_then(|t| t.color.as_mut())
                    && let Some(stop) = color.colors.get_mut(index)
                {
                    stop.percentage = value.amount;
                }
            }

            Scalar::Blur => match style.filter.as_mut().and_then(|f| f.first_mut()) {
                Some(Filter::Blur(radius)) => *radius = px(value.amount),
                _ => style.filter = Some(vec![Filter::Blur(px(value.amount))]),
            },
            Scalar::BackdropBlur => {
                match style.backdrop_filter.as_mut().and_then(|f| f.first_mut()) {
                    Some(Filter::Blur(radius)) => *radius = px(value.amount),
                    _ => style.backdrop_filter = Some(vec![Filter::Blur(px(value.amount))]),
                }
            }

            Scalar::FontSize => {
                let text = style.text.get_or_insert_with(Default::default);
                text.font_size = Some(AbsoluteLength::Pixels(px(value.amount)));
            }
            Scalar::FontWeight => {
                let text = style.text.get_or_insert_with(Default::default);
                text.font_weight = Some(wgpui::FontWeight(value.amount));
            }
            Scalar::LetterSpacing => {
                let text = style.text.get_or_insert_with(Default::default);
                text.letter_spacing = Some(value.amount);
            }

            Scalar::ScrollbarWidth | Scalar::LineHeight => {}
        }
    }
}

/// Scalars that changed between two decomposed targets, grouped by channel.
pub fn changed_channels(prev: &ValueMap, next: &ValueMap) -> Vec<(Channel, Vec<Scalar>)> {
    let mut by_channel: Vec<(Channel, Vec<Scalar>)> = Vec::new();

    let mut push_change = |channel: Channel, scalar: Scalar| {
        if let Some(group) = by_channel.iter_mut().find(|(c, _)| *c == channel) {
            group.1.push(scalar);
        } else {
            by_channel.push((channel, vec![scalar]));
        }
    };

    for (scalar, next_value) in next.iter() {
        match prev.get(scalar) {
            Some(prev_value) if prev_value != next_value => push_change(scalar.channel(), scalar),
            None => push_change(scalar.channel(), scalar),
            _ => {}
        }
    }

    by_channel.sort_by_key(|(c, _)| channel_rank(*c));
    by_channel.retain(|(_, s)| !s.is_empty());
    by_channel
}

fn channel_rank(channel: Channel) -> u8 {
    match channel {
        Channel::Position => 0,
        Channel::Layout => 1,
        Channel::Spacing => 2,
        Channel::Border => 3,
        Channel::Fill => 4,
        Channel::Text => 5,
        Channel::Effects => 6,
    }
}
