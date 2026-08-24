//! Gradient control: per-stop hues, stop positions, and gradient angle.

use std::time::Duration;

use crate::{shared, Story};
use wgpui::{
    AnyElement, Hsla, IntoElement, ParentElement, Styled, div, gradient_color_stop,
    linear_gradient, prelude::*, px,
};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct GradientsState {
    spin_stops: bool,
    shift_pos: bool,
    angle_steps: u32,
}

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.gradients;
    let (spin, shift, angle_steps) = (st.spin_stops, st.shift_pos, st.angle_steps);

    let toggle_spin = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.gradients.spin_stops = !this.pages.gradients.spin_stops;
        cx.notify();
    });
    let toggle_shift = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.gradients.shift_pos = !this.pages.gradients.shift_pos;
        cx.notify();
    });
    let spin_angle = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.gradients.angle_steps += 1;
        cx.notify();
    });

    // The angle target advances 90° per click; hue blending takes the
    // shortest arc and angles interpolate linearly.
    let angle = (angle_steps % 8) * 45;
    let angle_f = angle as f32;

    let bar = div()
        .id("grad-bar")
        .w_full()
        .h(px(64.))
        .rounded_lg()
        .overflow_hidden()
        .motion("grad-bar-motion")
        .transition(
            Transition::new(160.ms())
                .colors(Duration::from_millis(900))
                .effects(Spring::snappy()),
        )
        .bg(linear_gradient(
            angle_f,
            gradient_color_stop(shared::ACCENT, 0.),
            gradient_color_stop(Hsla { h: 0.85, s: 0.72, l: 0.60, a: 1. }, 1.),
        ))
        .timeline(grad_timeline(spin, shift))
        .child(div());

    let body = div()
        .flex()
        .flex_col()
        .gap_4()
        .child(bar)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(shared::chip("grad-spin", "spin stop[1] hue", spin, toggle_spin))
                .child(shared::chip("grad-shift", "slide positions", shift, toggle_shift))
                .child(shared::chip("grad-angle", "rotate +45°", false, spin_angle))
                .child(
                    div()
                        .text_xs()
                        .text_color(shared::MUTED)
                        .child(format!("angle {angle}°")),
                ),
        )
        .child(shared::code_block(&[
            "// Per-stop targeting:",
            "Params::new()",
            "    .stop_at(1, |s| s.hue(0.44))       // one stop's hue",
            "    .stop_at(1, |s| s.position(0.8))   // slide a stop",
            "Params::new().raw(Scalar::GradientAngle, 270.)",
        ]));

    shared::section(
        "Gradients",
        "Stops, positions and the angle are independent animation targets.",
        body,
    )
    .into_any_element()
}

/// One timeline slot, composed from whichever loops are active: stop[1]'s
/// hue drifts on a 5 s loop while its position ping-pongs on a shorter one.
fn grad_timeline(spin: bool, shift: bool) -> Timeline {
    if !spin && !shift {
        // Instantly-done empty timeline: no output, no frames.
        return Timeline::new(Duration::from_millis(1));
    }
    let mut tl = if spin {
        Timeline::new(Duration::from_secs(5))
            .curve(linear())
            .looping()
    } else {
        Timeline::new(Duration::from_millis(2400))
            .curve(sine_in_out())
            .alternate_looping()
    };

    if spin {
        tl = tl
            .key(0.00, Params::new().stop_at(1, |s| s.hue(0.85)))
            .key(0.33, Params::new().stop_at(1, |s| s.hue(0.65)))
            .key(0.66, Params::new().stop_at(1, |s| s.hue(0.05)))
            .key(1.00, Params::new().stop_at(1, |s| s.hue(0.85)));
    }
    if shift {
        let pos = |p: f32| Params::new().stop_at(1, move |s| s.position(p));
        tl = tl.key(0.0, pos(1.)).key(1.0, pos(0.35));
    }
    tl
}
