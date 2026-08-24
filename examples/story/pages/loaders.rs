//! Loader collection: typing dots, indeterminate sweep, skeleton pulse,
//! determinate progress with a blooming glow.

use std::time::Duration;

use crate::{Story, shared};
use wgpui::{
    AnyElement, Hsla, IntoElement, ParentElement, Styled, div, gradient_color_stop,
    linear_gradient, prelude::*, px, relative,
};
use wgpui_motion::prelude::*;

pub fn page(story: &mut Story, _cx: &mut wgpui::Context<Story>) -> AnyElement {
    let _ = story;

    shared::section(
        "Loaders",
        "Four idioms every app needs — all built from looping timelines.",
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(row("typing dots", "phase-shifted opacity loops", dots()))
            .child(row("sweep", "alternate margin ping-pong", sweep()))
            .child(row("skeleton", "breathing surface pulse", skeleton()))
            .child(row(
                "determinate",
                "back_out overshoot + glow bloom",
                progress(),
            )),
    )
    .into_any_element()
}

fn row(name: &'static str, hint: &'static str, content: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_4()
        .child(
            div()
                .w(px(120.))
                .flex()
                .flex_col()
                .child(div().text_sm().child(name))
                .child(div().text_xs().text_color(shared::MUTED).child(hint)),
        )
        .child(content)
}

fn dots() -> impl IntoElement {
    let period = Duration::from_millis(1100);
    div().flex().gap_2().children((0..3).map(|i| {
        div()
            .id(("load-dot", i as u64))
            .w(px(10.))
            .h(px(10.))
            .rounded_full()
            .bg(shared::ACCENT)
            .motion(("load-dot-motion", i as u64))
            .delay(presets::stagger(i, period / 3))
            .timeline(
                Timeline::new(period)
                    .curve(sine_in_out())
                    .looping()
                    .key(0.00, Params::new().opacity(0.25).margin_top(0.))
                    .key(0.30, Params::new().opacity(1.).margin_top(-5.))
                    .key(0.60, Params::new().opacity(0.25).margin_top(0.))
                    .key(1.00, Params::new().opacity(0.25).margin_top(0.)),
            )
    }))
}

fn sweep() -> impl IntoElement {
    let track = 300.;
    let slab = 76.;
    div()
        .w(px(track))
        .h(px(6.))
        .rounded_full()
        .bg(shared::SURFACE_HI)
        .overflow_hidden()
        .relative()
        .child(
            div()
                .id("load-sweeper")
                .absolute()
                .top_0()
                .left_0()
                .w(px(slab))
                .h_full()
                .rounded_full()
                .bg(linear_gradient(
                    90.,
                    gradient_color_stop(
                        Hsla {
                            a: 0.05,
                            ..shared::ACCENT
                        },
                        0.,
                    ),
                    gradient_color_stop(shared::ACCENT, 1.),
                ))
                .motion("load-sweeper-motion")
                .timeline(
                    Timeline::new(Duration::from_millis(1500))
                        .curve(sine_in_out())
                        .alternate_looping()
                        .key(0.00, Params::new().margin_left(0.))
                        .key(1.00, Params::new().margin_left(track - slab)),
                ),
        )
}

fn breathing() -> Timeline {
    Timeline::new(Duration::from_millis(1600))
        .curve(sine_in_out())
        .alternate_looping()
        .key(0.0, Params::new().opacity(0.55))
        .key(1.0, Params::new().opacity(1.))
}

fn skeleton() -> impl IntoElement {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(28.))
                        .h(px(28.))
                        .rounded_full()
                        .bg(shared::SURFACE_HI),
                )
                .child(div().flex_1().flex().flex_col().gap_1p5().children(
                    [0.85, 0.55].into_iter().enumerate().map(|(i, w)| {
                        div()
                            .id(("sk-line", i as u64))
                            .h(px(7.))
                            .rounded_full()
                            .w(relative(w))
                            .bg(shared::SURFACE_HI)
                            .motion(("sk-line-motion", i as u64))
                            .delay(presets::stagger(i, 120.ms()))
                            .timeline(breathing())
                    }),
                )),
        )
        .child(
            div()
                .id("sk-block")
                .w_full()
                .h(px(36.))
                .rounded_md()
                .bg(shared::SURFACE_HI)
                .motion("sk-block-motion")
                .delay(presets::stagger(2, 120.ms()))
                .timeline(breathing()),
        )
}

fn progress() -> impl IntoElement {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .justify_center()
        .gap_2()
        .max_w(px(360.))
        .child(
            div()
                .w_full()
                .h(px(8.))
                .rounded_full()
                .bg(shared::SURFACE_HI)
                .overflow_hidden()
                .child(
                    div()
                        .id("load-prog")
                        .h_full()
                        .rounded_full()
                        .bg(shared::ACCENT)
                        .motion("load-prog-motion")
                        .curve(back_out())
                        .duration(1400.ms())
                        .enter(|s| s.w(relative(0.03)).opacity(0.9))
                        .base(|s| s.w(relative(0.64)).opacity(1.)),
                ),
        )
        .child(
            div()
                .flex()
                .justify_between()
                .text_xs()
                .text_color(shared::MUTED)
                .child(div().child("compiling shaders"))
                .child(div().text_color(shared::ACCENT).child("64%")),
        )
}
