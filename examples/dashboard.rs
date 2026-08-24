//! The dashboard: a composite mini-app where every subsystem works together.
//!
//! - Presence dot breathing on a loop
//! - Notification badge popping on the Expressive token with each event
//! - Stat bars springing to fresh values on refresh
//! - A live activity feed: staggered entrances, AnimatePresence-style exits
//!   when the feed overflows, all driven by a background timer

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
const OK: Hsla = Hsla {
    h: 0.36,
    s: 0.60,
    l: 0.52,
    a: 1.,
};
const WARN: Hsla = Hsla {
    h: 0.11,
    s: 0.85,
    l: 0.58,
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

const CARD_SHADOW: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla {
        h: 0.62,
        s: 0.5,
        l: 0.02,
        a: 0.55,
    },
    offset: point(px(0.), px(8.)),
    blur_radius: px(22.),
    spread_radius: px(0.),
};

const FEED_CAP: usize = 5;
/// Space between activity rows, carried by the rows themselves.
const FEED_SPACING: f32 = 6.;
/// Stat-bar track height in logical px. Bars are sized in whole pixels
/// against this so animated edges never land on fractional coordinates.
const TRACK_H: f32 = 40.;

struct Event {
    id: u64,
    label: String,
    tint: Hsla,
    leaving: bool,
}

struct Dashboard {
    events: Vec<Event>,
    next_id: u64,
    unread: u32,
    /// One-shot flag: badge timeline replays once per new event.
    badge_pulse: bool,
    stats: [[f32; 4]; 3],
    feeding: bool,
    seed: u64,
}

impl Default for Dashboard {
    fn default() -> Self {
        Self {
            events: Vec::new(),
            next_id: 0,
            unread: 0,
            badge_pulse: false,
            stats: [
                [0.42, 0.68, 0.30, 0.85],
                [0.60, 0.35, 0.72, 0.50],
                [0.25, 0.90, 0.48, 0.66],
            ],
            feeding: false,
            seed: 0x853C49E6748FEA9B,
        }
    }
}

impl Dashboard {
    fn rng(&mut self) -> f32 {
        let mut s = self.seed;
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        self.seed = s;
        ((s >> 16) % 1000) as f32 / 1000.
    }

    fn push_event(&mut self, cx: &mut wgpui::Context<Self>) {
        let pick = (self.rng() * 3.) as usize % 3;
        let (label, tint) = match pick {
            0 => ("Build finished", OK),
            1 => ("Cache warmed", ACCENT),
            _ => ("Pool pressure high", WARN),
        };
        let id = self.next_id;
        self.next_id += 1;
        let index = (self.rng() * 12.) as usize;
        self.events.push(Event {
            id,
            label: format!("{label} · job-{index}"),
            tint,
            leaving: false,
        });
        self.unread += 1;
        self.badge_pulse = true;

        // Overflow: retire the oldest live row through its exit animation.
        let live = self.events.iter().filter(|e| !e.leaving).count();
        if live > FEED_CAP
            && let Some(oldest) = self.events.iter_mut().find(|e| !e.leaving)
        {
            oldest.leaving = true;
        }
        cx.notify();
    }

    /// Kick off the feed loop exactly once. With `WGPUI_MOTION_AUTO_DEMO=1`
    /// the stats also shuffle themselves and the app quits after ~10 s so the
    /// demo can run unattended (and be probed via `WGPUI_MOTION_DEBUG`).
    fn ensure_feeding(&mut self, cx: &mut wgpui::Context<Self>) {
        if self.feeding {
            return;
        }
        self.feeding = true;

        // Seed the feed so the first paint already staggers in.
        for _ in 0..3 {
            self.push_event_quiet();
        }

        let auto_demo = std::env::var("WGPUI_MOTION_AUTO_DEMO").is_ok();

        cx.spawn(async move |this, cx| {
            let mut elapsed = Duration::ZERO;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(2400))
                    .await;
                elapsed += Duration::from_millis(2400);
                let quit = auto_demo && elapsed >= Duration::from_secs(10);
                let _ = this.update(cx, |this, cx| {
                    this.push_event(cx);
                    if auto_demo {
                        for row in 0..3 {
                            for col in 0..4 {
                                this.stats[row][col] = 0.15 + this.rng() * 0.85;
                            }
                        }
                    }
                    if quit {
                        cx.quit();
                    } else {
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    fn push_event_quiet(&mut self) {
        let id = self.next_id;
        self.next_id += 1;
        let pick = id % 3;
        let (label, tint) = match pick {
            0 => ("Build finished", OK),
            1 => ("Cache warmed", ACCENT),
            _ => ("Pool pressure high", WARN),
        };
        self.events.push(Event {
            id,
            label: format!("{label} · job-{id}"),
            tint,
            leaving: false,
        });
    }
}

impl Render for Dashboard {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        self.ensure_feeding(cx);

        // Consume the one-shot badge pulse: this frame samples `true` (the
        // pop replays), the next samples `false`, arming the next edge.
        let badge_pulse = self.badge_pulse;
        self.badge_pulse = false;

        div()
            .id("root")
            .size_full()
            .bg(BG)
            .text_color(TEXT)
            .font_family(".SystemUIFont")
            .flex()
            .justify_center()
            .child(
                div()
                    .w(px(680.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_6()
                    .overflow_y_scroll()
                    .child(self.top_bar(cx, badge_pulse))
                    .child(self.stat_cards())
                    .child(self.activity_card(cx)),
            )
    }
}

impl Dashboard {
    // ------------------------------------------------------------ top bar

    fn top_bar(&self, cx: &mut wgpui::Context<Self>, pulse: bool) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .child(
                div().flex().items_center().gap_2p5().child(
                    div()
                        .id("presence")
                        .w(px(10.))
                        .h(px(10.))
                        .rounded_full()
                        .bg(OK)
                        .motion("presence-motion")
                        .timeline(presets::pulse(0.45, 1., Duration::from_millis(1800)).looping()),
                ),
            )
            .child(
                div()
                    .ml_2()
                    .text_base()
                    .font_weight(wgpui::FontWeight::SEMIBOLD)
                    .child("Mission control"),
            )
            .child(
                div()
                    .ml_3()
                    .text_xs()
                    .text_color(MUTED)
                    .child("all systems nominal"),
            )
            // Bell + badge.
            .child(
                div()
                    .id("bell")
                    .ml_auto()
                    .relative()
                    .w(px(38.))
                    .h(px(38.))
                    .rounded_md()
                    .bg(SURFACE)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.unread = 0;
                        cx.notify();
                    }))
                    .motion("bell-motion")
                    .duration(120.ms())
                    .while_hovered(|s| s.bg(SURFACE_HI))
                    .while_pressed(|s| s.opacity(0.75))
                    .child(div().text_sm().child("🔔"))
                    .children((self.unread > 0).then(|| {
                        div()
                            .id("badge")
                            .absolute()
                            .top(px(-5.))
                            .right(px(-5.))
                            .min_w(px(18.))
                            .h(px(18.))
                            .px_1()
                            .rounded_full()
                            .bg(WARN)
                            .text_xs()
                            .font_weight(wgpui::FontWeight::BOLD)
                            .text_color(BG)
                            .flex()
                            .items_center()
                            .justify_center()
                            .motion("badge-motion")
                            .transition(Transition::token(MotionToken::Expressive))
                            .timeline(presets::pop_in(360.ms()))
                            // One-shot replay edge per new event.
                            .replay_timeline_when(pulse)
                            .child(format!("{}", self.unread.min(9)))
                    })),
            )
    }

    // --------------------------------------------------------- stat cards

    fn stat_cards(&self) -> impl IntoElement {
        let titles = ["Throughput", "Latency p99", "Error budget"];
        let units = ["k ops/s", "ms", "%"];

        div()
            .flex()
            .gap_4()
            .children(titles.iter().enumerate().map(|(row, title)| {
                let data = self.stats[row];
                let unit = units[row];
                let accent_hue = [0.56, 0.44, 0.11][row];
                // Map a 0..1 value onto the fixed-height track in whole
                // pixels; `snap_px` keeps mid-flight values integral too.
                let bar_px = |v: f32| (v.clamp(0.06, 1.) * TRACK_H).round().max(2.);

                div()
                    .id(("stat", row))
                    .flex_1()
                    .rounded_lg()
                    .bg(SURFACE)
                    .shadow(vec![CARD_SHADOW])
                    .p_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .overflow_hidden()
                    .motion(("stat-motion", row))
                    // Entrance is opacity+blur only: a margin-based slide
                    // would translate the whole card — and every bar base
                    // inside it — during the stagger.
                    .enter(|s| s.opacity(0.).blur(6.))
                    .base(|s| s.opacity(1.).blur(0.))
                    .delay(presets::stagger(row, 70.ms()))
                    .timeline(presets::pop_in(420.ms()))
                    .transition(Transition::token(MotionToken::EffectsNormal))
                    .while_hovered(|s| s.mt(px(-2.)))
                    .child(
                        div()
                            .text_xs()
                            .text_color(MUTED)
                            .whitespace_nowrap()
                            .child(*title),
                    )
                    // Track of fixed height; each cell is full-height and
                    // bottom-aligned, pinning its bar's base. Only the inner
                    // bar's `height` animates, and in whole pixels (with
                    // `.snap_px()` rounding mid-flight values) so the layout
                    // engine's position/size rounding can never make the
                    // bottom edge flip between adjacent pixels.
                    .child(div().flex().items_end().gap_1p5().h(px(TRACK_H)).children(
                        data.into_iter().enumerate().map(|(i, v)| {
                            div()
                                .id(("cell", row * 10 + i))
                                .flex_1()
                                .h_full()
                                .flex()
                                .items_end()
                                .child(
                                    div()
                                        .id(("stat-bar", row * 10 + i))
                                        .w_full()
                                        .h(px(bar_px(v)))
                                        .rounded_t_sm()
                                        .bg(Hsla {
                                            h: accent_hue,
                                            s: 0.65,
                                            l: 0.58,
                                            a: 1.,
                                        })
                                        .motion(("stat-bar-motion", row * 10 + i))
                                        .snap_px()
                                        // Bars spring to their new value.
                                        .transition(Transition::spring(Spring::snappy()))
                                        .while_hovered(|s| s.opacity(0.8)),
                                )
                        }),
                    ))
                    .child(
                        div()
                            .text_xl()
                            .font_weight(wgpui::FontWeight::BOLD)
                            .child(format!("{:.1}{unit}", data.iter().sum::<f32>() * 10.)),
                    )
            }))
    }

    // ------------------------------------------------------ activity feed

    fn refresh_row(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .font_weight(wgpui::FontWeight::SEMIBOLD)
                    .child("Activity"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(MUTED)
                    .child("auto-feeds every few seconds"),
            )
            .child(
                div()
                    .id("refresh")
                    .ml_auto()
                    .px_3()
                    .py_1p5()
                    .rounded_sm()
                    .bg(SURFACE_HI)
                    .text_xs()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        // Fresh bar targets; the springs do the rest.
                        for row in 0..3 {
                            for col in 0..4 {
                                this.stats[row][col] = 0.15 + this.rng() * 0.85;
                            }
                        }
                        cx.notify();
                    }))
                    .motion("refresh-motion")
                    .duration(120.ms())
                    .while_hovered(|s| s.bg(ACCENT_DIM_LOCAL))
                    .while_pressed(|s| s.opacity(0.7))
                    .child("↻ shuffle stats"),
            )
            .child(
                div()
                    .id("add-event")
                    .px_3()
                    .py_1p5()
                    .rounded_sm()
                    .bg(ACCENT)
                    .text_color(BG)
                    .text_xs()
                    .font_weight(wgpui::FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.push_event(cx)))
                    .motion("add-event-motion")
                    .duration(120.ms())
                    .while_hovered(|s| s.opacity(0.88))
                    .while_pressed(|s| s.opacity(0.72))
                    .child("+ event"),
            )
    }

    fn activity_card(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let mut rows = Vec::new();
        for (i, event) in self.events.iter().enumerate() {
            let id = event.id;
            let leaving = event.leaving;

            let mut row = div()
                .id(("event", id))
                .h(px(40.))
                .rounded_md()
                .bg(SURFACE_HI)
                .overflow_hidden()
                .flex()
                .items_center()
                .motion(("event-motion", id))
                .transition(Transition::token(MotionToken::SpatialNormal))
                // Spacing rides on the row so exits reclaim every pixel.
                .enter(|s| s.opacity(0.).mt(px(26.)).mb(px(FEED_SPACING)))
                .base(|s| s.opacity(1.).mt(px(0.)).mb(px(FEED_SPACING)))
                .delay(presets::stagger(i.min(FEED_CAP), 50.ms()))
                .timeline(presets::slide_up(300.ms()))
                .exit_when(leaving, |s| s.h(px(0.)).opacity(0.).mt(px(-4.)).mb(px(0.)))
                .on_exit_complete(cx.listener(move |this, _: &(), _, cx| {
                    this.events.retain(|e| e.id != id);
                    cx.notify();
                }));

            if !leaving {
                row = row
                    .child(
                        div()
                            .pl_3()
                            .pr_2()
                            .child(div().w(px(8.)).h(px(8.)).rounded_full().bg(event.tint)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .child(event.label.clone()),
                    )
                    .child(
                        div()
                            .ml_auto()
                            .pr_3()
                            .text_xs()
                            .text_color(MUTED)
                            .child("just now"),
                    );
            }

            rows.push(row.into_any_element());
        }

        div()
            .rounded_lg()
            .bg(SURFACE)
            .shadow(vec![CARD_SHADOW])
            .p_4()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.refresh_row(cx))
            .child(div().flex().flex_col().children(rows))
    }
}

const ACCENT_DIM_LOCAL: Hsla = Hsla {
    h: 0.56,
    s: 0.45,
    l: 0.22,
    a: 1.,
};

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(760.), px(600.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Dashboard::default()),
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
