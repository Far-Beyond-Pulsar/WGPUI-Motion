//! The physics lab: springs racing, momentum carried through retargets, and
//! mass visibly slowing a body down.
//!
//! Everything here is implicit — flipping booleans retargets margins, the
//! engine spawns velocity-carrying springs, and rapid clicking demonstrates
//! interruption semantics for free. The chase ball wanders autonomously on a
//! timer so the bouncy spring is always mid-interruption somewhere.

use std::time::Duration;

use wgpui::{
    App, Application, Bounds, Hsla, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, point, prelude::*, px, size,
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

const TRACK_W: f32 = 420.;
const DOT: f32 = 28.;
const TRAVEL: f32 = TRACK_W - DOT;
const PLAY_W: f32 = 460.;
const PLAY_H: f32 = 220.;

/// (label, token) pairs raced side by side.
const RACERS: [(&str, MotionToken); 4] = [
    ("SpatialFast", MotionToken::SpatialFast),
    ("SpatialNormal", MotionToken::SpatialNormal),
    ("Expressive", MotionToken::Expressive),
    ("SpatialSlow", MotionToken::SpatialSlow),
];

struct PhysicsLab {
    /// false → dots at the start line, true → at the finish.
    launched: bool,
    /// Chase-ball target in playground coordinates.
    chase_x: f32,
    chase_y: f32,
    wander_seed: u64,
    wandering: bool,
}

impl Default for PhysicsLab {
    fn default() -> Self {
        Self {
            launched: false,
            chase_x: PLAY_W / 2. - 20.,
            chase_y: PLAY_H / 2. - 20.,
            wander_seed: 0x9E3779B97F4A7C15,
            wandering: false,
        }
    }
}

impl PhysicsLab {
    /// Kick off the wander loop exactly once.
    fn ensure_wandering(&mut self, cx: &mut wgpui::Context<Self>) {
        if self.wandering {
            return;
        }
        self.wandering = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(1400))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    // Tiny xorshift so the demo has zero dependencies.
                    let mut s = this.wander_seed;
                    s ^= s << 13;
                    s ^= s >> 7;
                    s ^= s << 17;
                    this.wander_seed = s;
                    let fx = ((s >> 8) % 1000) as f32 / 1000.;
                    let fy = ((s >> 24) % 1000) as f32 / 1000.;
                    this.chase_x = 12. + fx * (PLAY_W - 64.);
                    this.chase_y = 12. + fy * (PLAY_H - 64.);
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

impl Render for PhysicsLab {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        self.ensure_wandering(cx);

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
                    .w(px(TRACK_W + 48.))
                    .flex()
                    .flex_col()
                    .gap_5()
                    .child(self.header())
                    .child(self.race(cx))
                    .child(self.mass_compare())
                    .child(self.chase_playground()),
            )
    }
}

impl PhysicsLab {
    fn header(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xl()
                    .font_weight(wgpui::FontWeight::BOLD)
                    .child("Physics lab"),
            )
            .child(
                div().text_sm().text_color(MUTED).child(
                    "Launch, then reverse mid-flight — velocity carries into every retarget.",
                ),
            )
    }

    // -------------------------------------------------------------- race

    fn race(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let launched = self.launched;

        div()
            .rounded_lg()
            .bg(SURFACE)
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .id("race-toggle")
                    .w(px(150.))
                    .py_2()
                    .rounded_md()
                    .bg(ACCENT)
                    .text_color(BG)
                    .text_sm()
                    .font_weight(wgpui::FontWeight::SEMIBOLD)
                    .text_center()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.launched = !this.launched;
                        cx.notify();
                    }))
                    .motion("race-toggle-motion")
                    .duration(130.ms())
                    .while_hovered(|s| s.opacity(0.9))
                    .while_pressed(|s| s.opacity(0.75))
                    .child(if launched {
                        "← reverse"
                    } else {
                        "launch →"
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .children(RACERS.iter().copied().enumerate().map(
                        move |(i, (label, token))| {
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .w(px(96.))
                                        .text_xs()
                                        .text_color(MUTED)
                                        .whitespace_nowrap()
                                        .child(label),
                                )
                                .child(
                                    div().w(px(TRACK_W - 108.)).h(px(DOT)).relative().child(
                                        div()
                                            .id(("racer-dot", i))
                                            .absolute()
                                            .top(px((DOT - 14.) / 2.))
                                            .left_0()
                                            .ml(if launched { px(TRAVEL - 108.) } else { px(0.) })
                                            .w(px(14.))
                                            .h(px(14.))
                                            .rounded_full()
                                            .bg(ACCENT)
                                            .motion(("racer-motion", i))
                                            // Each row races on its own token spring.
                                            .transition(Transition::token(token)),
                                    ),
                                )
                        },
                    )),
            )
    }

    // ------------------------------------------------------ mass compare

    fn mass_compare(&self) -> impl IntoElement {
        let launched = self.launched;

        div()
            .rounded_lg()
            .bg(SURFACE)
            .p_4()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_xs()
                    .text_color(MUTED)
                    .child("same stiffness · mass 1 vs mass 4"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children([1., 4.].into_iter().enumerate().map(|(i, mass)| {
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .w(px(96.))
                                    .text_xs()
                                    .text_color(MUTED)
                                    .child(format!("mass {mass:.0}")),
                            )
                            .child(
                                div().w(px(TRACK_W - 108.)).h(px(DOT)).relative().child(
                                    div()
                                        .id(("mass-dot", i))
                                        .absolute()
                                        .top(px((DOT - 14.) / 2.))
                                        .left_0()
                                        .ml(if launched { px(TRAVEL - 108.) } else { px(0.) })
                                        .w(px(14.))
                                        .h(px(14.))
                                        .rounded_full()
                                        .bg(Hsla {
                                            l: if i == 0 { 0.60 } else { 0.42 },
                                            ..ACCENT
                                        })
                                        .motion(("mass-motion", i))
                                        // Identical ratio+stiffness; only inertia differs.
                                        .transition(Transition::spring(Spring::mass_spring(
                                            mass, 0.85, 240.,
                                        ))),
                                ),
                            )
                    })),
            )
    }

    // ------------------------------------------------------------- chase

    /// The ball's margins retarget every ~1.4 s; the bouncy spring spends its
    /// life interrupting itself, which is exactly where spring motion shines.
    fn chase_playground(&self) -> impl IntoElement {
        let x = self.chase_x;
        let y = self.chase_y;

        div()
            .id("playground")
            .w_full()
            .h(px(PLAY_H))
            .max_w(px(PLAY_W))
            .rounded_lg()
            .bg(SURFACE)
            .overflow_hidden()
            .relative()
            .child(
                div()
                    .absolute()
                    .bottom_2()
                    .right_3()
                    .text_xs()
                    .text_color(MUTED)
                    .child("bouncy · retargeting every 1.4s"),
            )
            .child(
                div()
                    .id("ball")
                    .absolute()
                    .top_0()
                    .left_0()
                    .ml(px(x))
                    .mt(px(y))
                    .w(px(40.))
                    .h(px(40.))
                    .rounded_full()
                    .bg(ACCENT)
                    .shadow(vec![wgpui::BoxShadow {
                        color: Hsla { a: 0.4, ..ACCENT },
                        offset: point(px(0.), px(6.)),
                        blur_radius: px(18.),
                        spread_radius: px(0.),
                    }])
                    .motion("ball-motion")
                    .transition(Transition::spring(Spring::bouncy())),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(600.), px(760.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| PhysicsLab::default()),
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
