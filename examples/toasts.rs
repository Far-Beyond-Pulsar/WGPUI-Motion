//! Stacked toast notifications.
//!
//! Each toast enters with a staggered slide, shows a countdown bar that
//! shrinks linearly over its lifetime, and — when the bar finishes —
//! collapses away via an exit animation. The removal from the model happens
//! in `on_settle` of the countdown (motion finished = time's up) and in
//! `on_exit_complete` of the collapsing card.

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

const KIND_INFO: Hsla = Hsla {
    h: 0.56,
    s: 0.72,
    l: 0.60,
    a: 1.,
};
const KIND_OK: Hsla = Hsla {
    h: 0.36,
    s: 0.60,
    l: 0.52,
    a: 1.,
};
const KIND_WARN: Hsla = Hsla {
    h: 0.11,
    s: 0.85,
    l: 0.58,
    a: 1.,
};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Info,
    Ok,
    Warn,
}

impl Kind {
    fn color(self) -> Hsla {
        match self {
            Kind::Info => KIND_INFO,
            Kind::Ok => KIND_OK,
            Kind::Warn => KIND_WARN,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Kind::Info => "INFO",
            Kind::Ok => "DONE",
            Kind::Warn => "WARN",
        }
    }
}

struct Toast {
    id: u64,
    kind: Kind,
    title: &'static str,
    body: String,
    /// The card is animating out; it stays mounted until settled.
    leaving: bool,
}

#[derive(Default)]
struct Toasts {
    toasts: Vec<Toast>,
    next_id: u64,
}

const TOAST_LIFETIME: Duration = Duration::from_secs(4);

impl Toasts {
    fn push(&mut self, kind: Kind, title: &'static str, body: &str, cx: &mut wgpui::Context<Self>) {
        let id = self.next_id;
        self.next_id += 1;
        self.toasts.push(Toast {
            id,
            kind,
            title,
            body: body.to_owned(),
            leaving: false,
        });
        // Cap the stack: retire the oldest visible toast.
        if self.toasts.iter().filter(|t| !t.leaving).count() > 4
            && let Some(old) = self.toasts.iter_mut().find(|t| !t.leaving)
        {
            old.leaving = true;
        }
        cx.notify();
    }

    fn begin_exit(&mut self, id: u64, cx: &mut wgpui::Context<Self>) {
        if let Some(t) = self.toasts.iter_mut().find(|t| t.id == id && !t.leaving) {
            t.leaving = true;
            cx.notify();
        }
    }

    fn finish_exit(&mut self, id: u64, cx: &mut wgpui::Context<Self>) {
        self.toasts.retain(|t| t.id != id);
        cx.notify();
    }
}

impl Render for Toasts {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let mut cards = Vec::new();
        for (i, toast) in self.toasts.iter().enumerate() {
            // Erase the element type per iteration so the mutable `cx`
            // reborrow ends with the statement.
            cards.push(toast_card(toast, i, cx).into_any_element());
        }

        div()
            .id("root")
            .size_full()
            .bg(BG)
            .text_color(TEXT)
            .font_family(".SystemUIFont")
            .child(
                div()
                    .absolute()
                    .top_4()
                    .right_4()
                    .w(px(340.))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(cards),
            )
            .child(self.toolbar(cx))
    }
}

impl Toasts {
    fn toolbar(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let actions: [(&str, Kind, &str); 3] = [
            ("Push info", Kind::Info, "Render graph recompiled cleanly."),
            ("Push success", Kind::Ok, "Scene exported to scene.vgs."),
            ("Push warning", Kind::Warn, "VRAM pool is at 92% capacity."),
        ];

        div()
            .absolute()
            .bottom_6()
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .gap_2()
            .children(
                actions
                    .into_iter()
                    .enumerate()
                    .map(|(i, (label, kind, body))| {
                        div()
                            .id(("push", i as u64))
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .bg(SURFACE_HI)
                            .text_sm()
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.push(kind, label_for(kind), body, cx)
                            }))
                            .motion(("push-motion", i as u64))
                            .transition(Transition::token(MotionToken::EffectsNormal))
                            .while_hovered(|s| s.bg(ACCENT.opacity(0.35)))
                            .while_pressed(|s| s.opacity(0.75))
                            .child(label)
                    }),
            )
    }
}

/// Builds one toast card. A free function so the render loop can iterate
/// `self.toasts` while handing `cx` to each card's listeners.
fn toast_card(toast: &Toast, index: usize, cx: &mut wgpui::Context<Toasts>) -> impl IntoElement {
    let id = toast.id;
    let leaving = toast.leaving;
    let _ = index;

    div()
        .id(("toast", id))
        .w_full()
        .h(px(76.))
        .rounded_lg()
        .bg(SURFACE)
        .shadow(vec![wgpui::BoxShadow {
            color: Hsla {
                h: 0.62,
                s: 0.5,
                l: 0.02,
                a: 0.5,
            },
            offset: point(px(0.), px(8.)),
            blur_radius: px(22.),
            spread_radius: px(0.),
        }])
        .overflow_hidden()
        .motion(("toast-motion", id))
        .transition(Transition::token(MotionToken::SpatialNormal))
        // Entrance: slides in below its slot with a per-index stagger.
        .enter(|s| s.mt(px(84.)).opacity(0.))
        .base(|s| s.mt(px(0.)).opacity(1.))
        .timeline(presets::slide_up(360.ms()))
        // Exit: collapse height + fade; removed on completion.
        .exit_when(leaving, |s| s.h(px(0.)).opacity(0.).mt(px(-8.)))
        .on_exit_complete(cx.listener(move |this, _: &(), _, cx| this.finish_exit(id, cx)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .px_3()
                .pt_2()
                .pb_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .px_1p5()
                                .py_0p5()
                                .rounded_sm()
                                .bg(toast.kind.color().opacity(0.22))
                                .text_xs()
                                .font_weight(wgpui::FontWeight::BOLD)
                                .text_color(toast.kind.color())
                                .child(toast.kind.label()),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(wgpui::FontWeight::SEMIBOLD)
                                .child(toast.title),
                        )
                        // Manual dismiss.
                        .child(
                            div()
                                .id(("dismiss", id))
                                .ml_auto()
                                .w(px(20.))
                                .h(px(20.))
                                .rounded_full()
                                .bg(SURFACE_HI)
                                .text_xs()
                                .text_color(MUTED)
                                .text_center()
                                .cursor_pointer()
                                .on_click(
                                    cx.listener(move |this, _, _, cx| this.begin_exit(id, cx)),
                                )
                                .motion(("dismiss-motion", id))
                                .duration(120.ms())
                                .while_hovered(|s| {
                                    s.bg(Hsla { a: 1., ..KIND_WARN }).text_color(TEXT)
                                })
                                .child("×"),
                        ),
                )
                .child(div().text_xs().text_color(MUTED).child(toast.body.clone())),
        )
        // Countdown strip pinned to the bottom edge of the card.
        .child(countdown_bar(id, toast.kind.color(), cx))
}

/// A linear lifetime bar. When its timeline settles (width reaches zero),
/// `on_settle` starts the exit.
fn countdown_bar(id: u64, color: Hsla, cx: &mut wgpui::Context<Toasts>) -> impl IntoElement {
    div()
        .id(("countdown", id))
        .w_full()
        .h(px(3.))
        .bg(SURFACE_HI)
        .overflow_hidden()
        .child(
            div()
                .id(("bar-motion", id))
                .h_full()
                .w_full()
                .bg(color)
                .motion(("bar-inner-motion", id))
                // Lifetime runs linearly from full to empty width.
                .timeline(
                    Timeline::new(TOAST_LIFETIME)
                        .curve(linear())
                        .key(0.0, Params::new().width(1.))
                        .key(1.0, Params::new().width(0.)),
                )
                .on_settle(cx.listener(move |this, _: &(), _, cx| {
                    // Countdown finished → begin collapse.
                    this.begin_exit(id, cx);
                })),
        )
}

fn label_for(kind: Kind) -> &'static str {
    match kind {
        Kind::Info => "Push info",
        Kind::Ok => "Push success",
        Kind::Warn => "Push warning",
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(720.), px(480.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Toasts::default()),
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
