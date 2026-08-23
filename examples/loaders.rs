//! A loader collection: typing dots, an indeterminate sweep, a skeleton
//! pulse, and a determinate bar with springy overshoot — four idioms every
//! app needs, all built from timelines.

use std::time::Duration;

use wgpui::{
    App, Application, Bounds, Hsla, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, gradient_color_stop, linear_gradient, point, prelude::*, px,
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

struct Loaders;

impl Default for Loaders {
    fn default() -> Self {
        Self
    }
}

impl Render for Loaders {
    fn render(&mut self, _window: &mut Window, _cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .id("root")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(BG)
            .text_color(TEXT)
            .font_family(".SystemUIFont")
            .child(
                div()
                    .text_xl()
                    .font_weight(wgpui::FontWeight::BOLD)
                    .child("Loader collection"),
            )
            .child(self.typing_dots())
            .child(self.sweep())
            .child(self.skeleton())
            .child(self.determinate())
    }
}

impl Loaders {
    fn card(&self, label: &'static str, content: impl IntoElement) -> impl IntoElement {
        div()
            .w(px(420.))
            .rounded_lg()
            .bg(SURFACE)
            .p_5()
            .flex()
            .items_center()
            .gap_5()
            .child(content)
            .child(div().text_sm().text_color(MUTED).child(label))
    }

    /// Three dots chasing each other: one looping opacity timeline shared by
    /// all dots, phase-shifted with per-index delays.
    fn typing_dots(&self) -> impl IntoElement {
        let period = Duration::from_millis(1100);

        self.card(
            "phase-shifted opacity loops",
            div().flex().gap_2().children((0..3).map(|i| {
                div()
                    .id(("dot", i))
                    .w(px(12.))
                    .h(px(12.))
                    .rounded_full()
                    .bg(ACCENT)
                    .motion(("dot-motion", i))
                    .delay(presets::stagger(i, period / 3))
                    .timeline(
                        Timeline::new(period)
                            .curve(sine_in_out())
                            .looping()
                            .key(0.00, Params::new().opacity(0.25).margin_top(0.))
                            .key(0.30, Params::new().opacity(1.).margin_top(-6.))
                            .key(0.60, Params::new().opacity(0.25).margin_top(0.))
                            .key(1.00, Params::new().opacity(0.25).margin_top(0.)),
                    )
            })),
        )
    }

    /// Indeterminate sweep: a bright slab ping-pongs across the track via
    /// alternating margin-left keyframes.
    fn sweep(&self) -> impl IntoElement {
        let track_w = 320.;

        self.card(
            "alternate margin sweep",
            div()
                .w(px(track_w))
                .h(px(6.))
                .rounded_full()
                .bg(SURFACE_HI)
                .overflow_hidden()
                .relative()
                .child(
                    div()
                        .id("sweeper")
                        .absolute()
                        .top_0()
                        .left_0()
                        .w(px(84.))
                        .h_full()
                        .rounded_full()
                        .bg(linear_gradient(
                            90.,
                            gradient_color_stop(gradient_stop_a(), 0.),
                            gradient_color_stop(gradient_stop_b(), 1.),
                        ))
                        // Ping-pong across the track via alternate looping.
                        .motion("sweeper-motion")
                        .timeline(
                            Timeline::new(Duration::from_millis(1500))
                                .curve(sine_in_out())
                                .alternate_looping()
                                .key(0.00, Params::new().margin_left(0.))
                                .key(1.00, Params::new().margin_left(track_w - 84.)),
                        ),
                ),
        )
    }

    /// Skeleton loading state: placeholder blocks breathing their lightness.
    fn skeleton(&self) -> impl IntoElement {
        self.card(
            "breathing surface pulse",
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
                        .child(div().w(px(32.)).h(px(32.)).rounded_full().bg(SURFACE_HI))
                        .child(div().flex_1().flex().flex_col().gap_1p5().children(
                            [0.85, 0.55].into_iter().enumerate().map(|(i, w)| {
                                div()
                                    .id(("sk-line", i))
                                    .h(px(8.))
                                    .rounded_full()
                                    .w(relative(w))
                                    .bg(SURFACE_HI)
                                    .motion(("sk-line-motion", i))
                                    .delay(presets::stagger(i, 120.ms()))
                                    .timeline(breathing_surface())
                            }),
                        )),
                )
                .child(
                    div()
                        .id("sk-block")
                        .w_full()
                        .h(px(44.))
                        .rounded_md()
                        .bg(SURFACE_HI)
                        .motion("sk-block-motion")
                        .delay(presets::stagger(2, 120.ms()))
                        .timeline(breathing_surface()),
                ),
        )
    }

    /// Determinate progress that overshoots its target (back-out), then a
    /// glow on shadow[1] blooms from nothing — the engine materializes the
    /// missing shadow as a transparent seed, so the enter pose can hold the
    /// "off" state and base holds the "on" state.
    fn determinate(&self) -> impl IntoElement {
        div()
            .flex_1()
            .flex()
            .flex_col()
            .justify_center()
            .gap_2()
            .child(
                div()
                    .w_full()
                    .h(px(10.))
                    .rounded_full()
                    .bg(SURFACE_HI)
                    .child(
                        div()
                            .id("prog-fill")
                            .h_full()
                            .rounded_full()
                            .bg(ACCENT)
                            .motion("prog-fill-motion")
                            .curve(back_out())
                            .duration(1400.ms())
                            .enter(|s| s.w(relative(0.03)).shadow(vec![FILL_CORE, GLOW_OFF]))
                            .base(|s| s.w(relative(0.64)).shadow(vec![FILL_CORE, GLOW_ON]))
                            .child(div()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(div().text_xs().text_color(MUTED).child("compiling shaders"))
                    .child(div().text_xs().text_color(ACCENT).child("64%")),
            )
    }
}

const FILL_CORE: wgpui::BoxShadow = wgpui::BoxShadow {
    color: ACCENT,
    offset: point(px(0.), px(0.)),
    blur_radius: px(0.),
    spread_radius: px(0.),
};

const GLOW_OFF: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla { a: 0.0, ..ACCENT },
    offset: point(px(0.), px(0.)),
    blur_radius: px(0.),
    spread_radius: px(0.),
};

const GLOW_ON: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla { a: 0.6, ..ACCENT },
    offset: point(px(0.), px(0.)),
    blur_radius: px(18.),
    spread_radius: px(2.),
};

fn breathing_surface() -> Timeline {
    Timeline::new(Duration::from_millis(1600))
        .curve(sine_in_out())
        .alternate_looping()
        .key(0.0, Params::new().opacity(0.55))
        .key(1.0, Params::new().opacity(1.))
}

fn gradient_stop_a() -> Hsla {
    Hsla {
        h: 0.56,
        s: 0.72,
        l: 0.60,
        a: 0.05,
    }
}

fn gradient_stop_b() -> Hsla {
    ACCENT
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(600.), px(560.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Loaders),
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
