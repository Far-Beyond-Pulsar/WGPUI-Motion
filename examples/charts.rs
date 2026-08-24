//! Animated charts: a bar chart whose bars spring between datasets, a
//! gradient hero bar demonstrating per-stop hue animation, and a progress
//! ring built from a looping timeline.
//!
//! Bars are bottom-anchored via `items_end`, so animating `height` reads as
//! "value change" rather than "box resize".

use std::time::Duration;

use wgpui::{
    App, Application, Bounds, Hsla, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, gradient_color_stop, linear_gradient, prelude::*, px,
    relative, size,
};
use wgpui_motion::prelude::*;

const BG: Hsla = Hsla {
    h: 0.62,
    s: 0.30,
    l: 0.06,
    a: 1.,
};
const SURFACE: Hsla = Hsla {
    h: 0.62,
    s: 0.26,
    l: 0.105,
    a: 1.,
};
const SURFACE_HI: Hsla = Hsla {
    h: 0.62,
    s: 0.28,
    l: 0.16,
    a: 1.,
};
const ACCENT: Hsla = Hsla {
    h: 0.56,
    s: 0.72,
    l: 0.60,
    a: 1.,
};
const TEXT: Hsla = Hsla {
    h: 0.,
    s: 0.,
    l: 0.93,
    a: 1.,
};
const MUTED: Hsla = Hsla {
    h: 0.,
    s: 0.,
    l: 0.70,
    a: 0.55,
};

const DATASETS: [&str; 3] = ["Week", "Month", "Quarter"];

/// Three datasets (values in 0.0..=1.0 of the plot height).
const DATA: [[f32; 8]; 3] = [
    [0.30, 0.55, 0.40, 0.80, 0.65, 0.35, 0.70, 0.50],
    [0.55, 0.35, 0.75, 0.45, 0.90, 0.60, 0.42, 0.82],
    [0.72, 0.88, 0.52, 0.95, 0.38, 0.78, 0.66, 0.92],
];

#[derive(Default)]
struct Charts {
    dataset: usize,
}

impl Render for Charts {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .id("root")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .bg(BG)
            .text_color(TEXT)
            .font_family(".SystemUIFont")
            .child(
                div()
                    .w(px(560.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(self.header())
                    .child(self.dataset_switcher(cx))
                    .child(self.bar_chart())
                    .child(
                        div()
                            .flex()
                            .gap_4()
                            .child(self.hero_bar())
                            .child(self.ring()),
                    ),
            )
    }
}

impl Charts {
    fn header(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xl()
                    .font_weight(wgpui::FontWeight::BOLD)
                    .child("Animated analytics"),
            )
            .child(
                div().text_sm().text_color(MUTED).child(
                    "Bars spring to new values; retarget mid-flight and momentum carries over.",
                ),
            )
    }

    fn dataset_switcher(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let selected = self.dataset;

        div()
            .flex()
            .gap_2()
            .children(DATASETS.into_iter().enumerate().map(move |(i, label)| {
                div()
                    .id(("ds", i))
                    .px_3()
                    .py_1p5()
                    .rounded_md()
                    .text_xs()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dataset = i;
                        cx.notify();
                    }))
                    .motion(("ds-motion", i))
                    .duration(140.ms())
                    .variant_when(i == selected, |s| s.bg(ACCENT).text_color(BG))
                    .variant_when(i != selected, |s| s.bg(SURFACE_HI).text_color(MUTED))
                    .while_hovered(|s| s.opacity(0.85))
                    .while_pressed(|s| s.opacity(0.7))
                    .child(label)
            }))
    }

    fn bar_chart(&self) -> impl IntoElement {
        let data = DATA[self.dataset];

        div()
            .w_full()
            .rounded_lg()
            .bg(SURFACE)
            .p_4()
            // Bottom-anchor: growing height pushes up from the floor.
            .flex()
            .items_end()
            .gap_2()
            .children(data.into_iter().enumerate().map(|(i, value)| {
                // Whole-pixel heights + `.snap_px()` keep every edge on an
                // exact pixel boundary for the whole animation.
                let height = (24. + value * 144.).round();
                let hot = value > 0.75;

                // Static full-height cell pins the bar's base; only the
                // inner bar's height animates.
                div()
                    .id(("cell", i))
                    .flex_1()
                    .h(px(168.))
                    .flex()
                    .items_end()
                    .child(
                        div()
                            .id(("bar", i))
                            .w_full()
                            .h(px(height))
                            .rounded_t_sm()
                            .bg(if hot { ACCENT } else { SURFACE_HI })
                            .overflow_hidden()
                            .motion(("bar-motion", i))
                            .snap_px()
                            // Bouncy spring sells "live data".
                            .transition(Transition::token(MotionToken::SpatialNormal))
                            // Entrance: grow in with a stagger.
                            .enter(|s| s.h(px(6.)).opacity(0.))
                            .base(|s| s.opacity(1.))
                            .delay(presets::stagger(i, 35.ms()))
                            .timeline(presets::fade_in(300.ms()))
                            .while_hovered(|s| s.bg(Hsla { h: 0.48, ..ACCENT })),
                    )
            }))
    }

    /// Hero gradient bar: the fill is a two-stop linear gradient and the
    /// second stop's hue drifts on a loop — per-stop gradient animation
    /// straight through the implicit pipeline.
    fn hero_bar(&self) -> impl IntoElement {
        div()
            .flex_1()
            .h(px(96.))
            .rounded_lg()
            .bg(SURFACE)
            .p_4()
            .flex()
            .flex_col()
            .justify_center()
            .gap_2()
            .child(div().text_xs().text_color(MUTED).child("throughput"))
            .child(
                div()
                    .id("hero")
                    .w_full()
                    .h(px(18.))
                    .rounded_full()
                    .overflow_hidden()
                    .motion("hero-motion")
                    .transition(Transition::new(160.ms()).colors(Duration::from_millis(1200)))
                    // The base style declares the gradient; the timeline below
                    // sweeps stop 1's hue through the shortest arc forever.
                    .bg(linear_gradient(
                        90.,
                        gradient_color_stop(ACCENT, 0.),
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
                            .key(0.25, Params::new().stop_at(1, |s| s.hue(0.32)))
                            .key(0.50, Params::new().stop_at(1, |s| s.hue(0.56)))
                            .key(0.75, Params::new().stop_at(1, |s| s.hue(0.68)))
                            .key(1.00, Params::new().stop_at(1, |s| s.hue(0.44))),
                    )
                    .child(div()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(MUTED)
                    .child("gradient stop[1] hue · animated per stop"),
            )
    }

    /// Progress ring: a rounded bar that fills to 72% on an overshoot curve,
    /// then breathes its glow. (A true arc needs canvas; the motion story is
    /// identical.)
    fn ring(&self) -> impl IntoElement {
        div()
            .flex_1()
            .h(px(96.))
            .rounded_lg()
            .bg(SURFACE)
            .p_4()
            .flex()
            .flex_col()
            .justify_center()
            .gap_2()
            .child(div().text_xs().text_color(MUTED).child("budget"))
            .child(
                div()
                    .w_full()
                    .h(px(10.))
                    .rounded_full()
                    .bg(SURFACE_HI)
                    .overflow_hidden()
                    .child(
                        div()
                            .id("ring-fill")
                            .h_full()
                            .rounded_full()
                            .bg(ACCENT)
                            .motion("ring-fill-motion")
                            .curve(back_out())
                            .duration(900.ms())
                            .delay(150.ms())
                            // Width fraction of the track; overshoot lands exactly.
                            .enter(|s| s.w(relative(0.02)))
                            .base(|s| s.w(relative(0.72)))
                            .child(div()),
                    ),
            )
            .child(div().text_xs().text_color(MUTED).child("72% used"))
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(720.), px(600.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Charts::default()),
        )
        .expect("failed to open window");

        cx.activate(true);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
    });
}
