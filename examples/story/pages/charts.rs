//! Animated analytics: springy bars, per-stop gradient hero, budget fill.

use crate::{Story, shared};
use wgpui::{
    AnyElement, Hsla, IntoElement, ParentElement, Styled, div, gradient_color_stop,
    linear_gradient, prelude::*, px, relative,
};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct ChartsState {
    dataset: usize,
}

const DATASETS: [&str; 3] = ["Week", "Month", "Quarter"];
const DATA: [[f32; 8]; 3] = [
    [0.30, 0.55, 0.40, 0.80, 0.65, 0.35, 0.70, 0.50],
    [0.55, 0.35, 0.75, 0.45, 0.90, 0.60, 0.42, 0.82],
    [0.72, 0.88, 0.52, 0.95, 0.38, 0.78, 0.66, 0.92],
];
const TRACK_H: f32 = 132.;

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let dataset = story.pages.charts.dataset;
    let data = DATA[dataset];

    let switcher = div()
        .flex()
        .gap_2()
        .children(DATASETS.into_iter().enumerate().map(|(i, label)| {
            shared::chip(("chart-ds", i as u64), label, i == dataset, {
                cx.listener(move |this: &mut Story, _, _, cx| {
                    this.pages.charts.dataset = i;
                    cx.notify();
                })
            })
        }));

    // Whole-pixel heights + snap_px: edges never shimmer mid-spring.
    let bars = div()
        .w_full()
        .rounded_md()
        .bg(shared::FIELD_BG)
        .p_4()
        .flex()
        .items_end()
        .gap_2()
        .children(data.into_iter().enumerate().map(|(i, value)| {
            let height = (value * TRACK_H).round().max(6.);
            let hot = value > 0.75;

            div()
                .id(("chart-cell", i as u64))
                .flex_1()
                .h(px(TRACK_H))
                .flex()
                .items_end()
                .child(
                    div()
                        .id(("chart-bar", i as u64))
                        .w_full()
                        .h(px(height))
                        .rounded_t_sm()
                        .bg(if hot {
                            shared::ACCENT
                        } else {
                            shared::SURFACE_HI
                        })
                        .overflow_hidden()
                        .motion(("chart-bar-motion", i as u64))
                        .snap_px()
                        .transition(Transition::token(MotionToken::SpatialNormal))
                        .enter(|s| s.h(px(4.)).opacity(0.))
                        .base(|s| s.opacity(1.))
                        .delay(presets::stagger(i, 35.ms()))
                        .timeline(presets::fade_in(300.ms()))
                        .while_hovered(|s| {
                            s.bg(Hsla {
                                h: 0.48,
                                ..shared::ACCENT
                            })
                        }),
                )
        }));

    let hero = div()
        .flex_1()
        .flex()
        .flex_col()
        .justify_center()
        .gap_2()
        .child(
            div()
                .text_xs()
                .text_color(shared::MUTED)
                .child("throughput"),
        )
        .child(
            div()
                .id("hero-bar")
                .w_full()
                .h(px(16.))
                .rounded_full()
                .overflow_hidden()
                .motion("hero-bar-motion")
                .transition(Transition::new(160.ms()).colors(Duration::from_millis(1200)))
                .bg(linear_gradient(
                    90.,
                    gradient_color_stop(shared::ACCENT, 0.),
                    gradient_color_stop(
                        Hsla {
                            h: 0.44,
                            s: 0.72,
                            l: 0.60,
                            a: 1.,
                        },
                        1.,
                    ),
                ))
                .timeline(
                    Timeline::new(Duration::from_secs(6))
                        .curve(linear())
                        .looping()
                        .key(0.00, Params::new().stop_at(1, |s| s.hue(0.44)))
                        .key(0.25, Params::new().stop_at(1, |s| s.hue(0.30)))
                        .key(0.50, Params::new().stop_at(1, |s| s.hue(0.56)))
                        .key(0.75, Params::new().stop_at(1, |s| s.hue(0.70)))
                        .key(1.00, Params::new().stop_at(1, |s| s.hue(0.44))),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(shared::MUTED)
                .child("gradient stop[1] hue · animated per stop"),
        );

    let budget = div()
        .flex_1()
        .flex()
        .flex_col()
        .justify_center()
        .gap_2()
        .child(div().text_xs().text_color(shared::MUTED).child("budget"))
        .child(
            div()
                .w_full()
                .h(px(8.))
                .rounded_full()
                .bg(shared::SURFACE_HI)
                .overflow_hidden()
                .child(
                    div()
                        .id("budget-fill")
                        .h_full()
                        .rounded_full()
                        .bg(shared::ACCENT)
                        .motion("budget-fill-motion")
                        .curve(back_out())
                        .duration(900.ms())
                        .delay(120.ms())
                        .enter(|s| s.w(relative(0.03)))
                        .base(|s| s.w(relative(0.72))),
                ),
        )
        .child(div().text_xs().text_color(shared::MUTED).child("72% used"));

    let body = div().flex().flex_col().gap_4().children(vec![
        switcher.into_any_element(),
        bars.into_any_element(),
        div()
            .flex()
            .gap_4()
            .child(hero)
            .child(budget)
            .into_any_element(),
    ]);

    shared::section(
        "Charts",
        "Springy data changes; retarget mid-flight for momentum.",
        body,
    )
    .into_any_element()
}
