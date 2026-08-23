use std::time::Duration;

use crate::{
    effects::{Effect, Forever, Repeated, Timeline, TimelineEffect},
    params::{ColorParams, Params, ShadowParams, SpacingParams, VisualParams},
};

// Ready-made motion pieces composed from the public API — read their source
// as canonical usage examples.

/// Fade from fully transparent to natural opacity.
///
/// ```ignore
/// card.motion("card").timeline(presets::fade_in(400.ms()))
/// ```
pub fn fade_in(duration: Duration) -> Timeline {
    Timeline::new(duration)
        .curve(crate::easing::ease_out())
        .key(0.0, Params::new().opacity(0.))
        .key(1.0, Params::new())
}

/// Fade out to fully transparent — the exit companion of [`fade_in`].
///
/// Pair with `.replay_timeline_when(leaving)` or drive via a variant overlay.
pub fn fade_out(duration: Duration) -> Timeline {
    Timeline::new(duration)
        .curve(crate::easing::ease_in())
        .key(0.0, Params::new())
        .key(1.0, Params::new().opacity(0.))
}

/// Pop in: fade plus de-blur on an overshoot curve.
pub fn pop_in(duration: Duration) -> Timeline {
    Timeline::new(duration)
        .curve(crate::easing::back_out())
        .key(0.0, Params::new().opacity(0.).blur(6.))
        .key(1.0, Params::new().opacity(1.).blur(0.))
}

/// Pop out: blur up and fade — the exit companion of [`pop_in`].
pub fn pop_out(duration: Duration) -> Timeline {
    Timeline::new(duration)
        .curve(crate::easing::back_in())
        .key(0.0, Params::new().opacity(1.).blur(0.))
        .key(1.0, Params::new().opacity(0.).blur(6.))
}

fn slide(direction: fn(f32) -> Params, distance: f32, duration: Duration) -> Timeline {
    Timeline::new(duration)
        .curve(crate::easing::expo_out())
        .key(0.0, direction(distance).opacity(0.))
        .key(1.0, direction(0.).opacity(1.))
}

fn slide_out(direction: fn(f32) -> Params, distance: f32, duration: Duration) -> Timeline {
    Timeline::new(duration)
        .curve(crate::easing::expo_in())
        .key(0.0, direction(0.).opacity(1.))
        .key(1.0, direction(distance).opacity(0.))
}

/// Slide up into place.
pub fn slide_up(duration: Duration) -> Timeline {
    slide(|dy| Params::new().margin_bottom(-dy), 16., duration)
}

/// Slide down into place.
pub fn slide_down(duration: Duration) -> Timeline {
    slide(|dy| Params::new().margin_top(-dy), 16., duration)
}

/// Slide in from the left.
pub fn slide_right(duration: Duration) -> Timeline {
    slide(|dx| Params::new().margin_left(-dx), 24., duration)
}

/// Exit companions of the slide entrances. Each displaces toward the named
/// direction as it fades (`slide_out_up` leaves through the top edge).
pub fn slide_out_up(duration: Duration) -> Timeline {
    slide_out(|dy| Params::new().margin_top(-dy), 16., duration)
}

/// Slide out downward.
pub fn slide_out_down(duration: Duration) -> Timeline {
    slide_out(|dy| Params::new().margin_bottom(-dy), 16., duration)
}

/// Slide out to the left.
pub fn slide_out_left(duration: Duration) -> Timeline {
    slide_out(|dx| Params::new().margin_right(-dx), 24., duration)
}

/// Slide out to the right.
pub fn slide_out_right(duration: Duration) -> Timeline {
    slide_out(|dx| Params::new().margin_left(-dx), 24., duration)
}

/// Attention shake — trigger with `.replay_timeline_when(invalid)`.
pub fn shake(duration: Duration) -> Timeline {
    let offsets = [0., -8., 8., -5., 3., 0.];
    let marks = [0., 0.2, 0.4, 0.6, 0.8, 1.];
    let mut tl = Timeline::new(duration).curve(crate::easing::linear());
    for (at, dx) in marks.into_iter().zip(offsets) {
        tl = tl.key(at, Params::new().margin_left(dx));
    }
    tl
}

/// Breathing opacity between `min` and `max`.
///
/// Chain `.looping()` or `.alternate_looping()` as desired.
pub fn pulse(min: f32, max: f32, period: Duration) -> Timeline {
    Timeline::new(period)
        .curve(crate::easing::sine_in_out())
        .key(0.0, Params::new().opacity(min))
        .key(0.5, Params::new().opacity(max))
        .key(1.0, Params::new().opacity(min))
}

/// Pulsing glow around the element's existing shadow color.
///
/// The base style must already carry a `box_shadow` whose color provides the
/// hue; this animates its alpha, blur and spread.
pub fn glow_pulse(
    min_alpha: f32,
    max_alpha: f32,
    min_blur: f32,
    max_blur: f32,
    period: Duration,
) -> Timeline {
    Timeline::new(period)
        .curve(crate::easing::sine_in_out())
        .key(
            0.0,
            Params::new()
                .shadow_color_alpha(min_alpha)
                .shadow_blur(min_blur),
        )
        .key(
            1.0,
            Params::new()
                .shadow_color_alpha(max_alpha)
                .shadow_blur(max_blur),
        )
}

/// A running timeline as a plain effect — useful for custom hosts.
pub fn play(timeline: Timeline) -> impl Effect {
    TimelineEffect::new(timeline)
}

/// Loop a timeline forever as a plain effect.
pub fn loop_forever(timeline: Timeline) -> impl Effect {
    Forever::new(TimelineEffect::new(timeline))
}

/// Play a timeline `times` times as a plain effect.
pub fn play_times(times: u32, timeline: Timeline) -> impl Effect {
    Repeated::new(times, TimelineEffect::new(timeline))
}

/// Per-index delay for staggered list entrances.
///
/// ```ignore
/// items.enumerate().map(|(i, item)| {
///     item.motion(("row", i))
///         .delay(presets::stagger(i, 40.ms()))
///         .timeline(presets::slide_up(300.ms()))
/// })
/// ```
pub fn stagger(index: usize, step: Duration) -> Duration {
    step.saturating_mul(index as u32)
}
