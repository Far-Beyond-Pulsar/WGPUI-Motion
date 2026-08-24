//! Toast stack: staggered entrances, linear countdown bars with fill-forward
//! holds, and collapse exits — all inside a scoped stage.

use std::time::Duration;

use crate::{Story, shared};
use wgpui::{AnyElement, Hsla, IntoElement, ParentElement, Styled, div, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Info,
    Ok,
    Warn,
}

impl Kind {
    fn color(self) -> Hsla {
        match self {
            Kind::Info => shared::ACCENT,
            Kind::Ok => shared::OK,
            Kind::Warn => shared::WARN,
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

pub struct Toast {
    id: u64,
    kind: Kind,
    title: &'static str,
    body: String,
    leaving: bool,
}

#[derive(Default)]
pub struct ToastsState {
    toasts: Vec<Toast>,
    next_id: u64,
}

const LIFETIME: Duration = Duration::from_secs(4);

impl ToastsState {
    fn push(&mut self, kind: Kind, title: &'static str, body: &str) {
        let id = self.next_id;
        self.next_id += 1;
        self.toasts.push(Toast {
            id,
            kind,
            title,
            body: body.to_owned(),
            leaving: false,
        });
        if self.toasts.iter().filter(|t| !t.leaving).count() > 3
            && let Some(old) = self.toasts.iter_mut().find(|t| !t.leaving)
        {
            old.leaving = true;
        }
    }

    fn begin_exit(&mut self, id: u64) {
        if let Some(t) = self.toasts.iter_mut().find(|t| t.id == id && !t.leaving) {
            t.leaving = true;
        }
    }
}

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let actions: [(Kind, &'static str, &'static str); 3] = [
        (Kind::Info, "info", "Render graph recompiled cleanly."),
        (Kind::Ok, "success", "Scene exported to scene.vgs."),
        (Kind::Warn, "warning", "VRAM pool is at 92% capacity."),
    ];

    let buttons = actions
        .into_iter()
        .enumerate()
        .map(|(i, (kind, label, body))| {
            let on_push = cx.listener(move |this: &mut Story, _, _, cx| {
                this.pages.toasts.push(kind, label, body);
                cx.notify();
            });
            shared::chip(("toast-push", i as u64), label, false, on_push)
        })
        .collect::<Vec<_>>();

    // Build toast cards (free function to keep the borrow checker happy).
    let mut cards: Vec<AnyElement> = Vec::new();
    for toast in story.pages.toasts.toasts.iter() {
        cards.push(toast_card(toast, cx));
    }

    shared::section(
        "Toasts",
        "Countdown bars hold their final frame (fill-forwards) while the card collapses.",
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().flex().gap_2().children(buttons))
            .child(
                shared::stage(300.).child(
                    div()
                        .absolute()
                        .top_3()
                        .right_3()
                        .w(px(320.))
                        .flex()
                        .flex_col()
                        // No container gap: spacing rides on each card so
                        // exits reclaim it (see lists page note).
                        .children(cards),
                ),
            ),
    )
    .into_any_element()
}

fn toast_card(toast: &Toast, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let id = toast.id;
    let leaving = toast.leaving;

    div()
        .id(("toast", id))
        .w_full()
        .h(px(72.))
        .rounded_lg()
        .bg(shared::SURFACE)
        .shadow(vec![shared::CARD_SHADOW])
        .overflow_hidden()
        .motion(("toast-motion", id))
        .transition(Transition::token(MotionToken::SpatialNormal))
        .enter(|s| s.mt(px(80.)).opacity(0.).mb(px(6.)))
        .base(|s| s.mt(px(0.)).opacity(1.).mb(px(6.)))
        .timeline(presets::slide_up(340.ms()))
        .exit_when(leaving, |s| s.h(px(0.)).opacity(0.).mt(px(-4.)).mb(px(0.)))
        .on_exit_complete(cx.listener(move |this, _: &(), _, cx| {
            this.pages.toasts.toasts.retain(|t| t.id != id);
            cx.notify();
        }))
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
                        .child(shared::pill(toast.kind.label(), toast.kind.color()))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(wgpui::FontWeight::SEMIBOLD)
                                .child(toast.title),
                        )
                        .child({
                            let dismiss = cx.listener(move |this, _, _, cx| {
                                this.pages.toasts.begin_exit(id);
                                cx.notify();
                            });
                            div()
                                .id(("dismiss", id))
                                .ml_auto()
                                .w(px(18.))
                                .h(px(18.))
                                .rounded_full()
                                .bg(shared::SURFACE_HI)
                                .text_xs()
                                .text_color(shared::MUTED)
                                .text_center()
                                .cursor_pointer()
                                .on_click(dismiss)
                                .motion(("dismiss-motion", id))
                                .duration(120.ms())
                                .while_hovered(|s| s.bg(shared::DANGER).text_color(shared::TEXT))
                                .child("×")
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(shared::MUTED)
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(toast.body.clone()),
                ),
        )
        .child(countdown_bar(id, toast.kind.color(), cx))
        .into_any_element()
}

fn countdown_bar(id: u64, color: Hsla, cx: &mut wgpui::Context<Story>) -> impl IntoElement {
    div()
        .id(("countdown", id))
        .w_full()
        .h(px(3.))
        .bg(shared::SURFACE_HI)
        .overflow_hidden()
        .child(
            div()
                .id(("bar-motion", id))
                .h_full()
                .w_full()
                .bg(color)
                .motion(("bar-inner-motion", id))
                .timeline(
                    Timeline::new(LIFETIME)
                        .curve(linear())
                        .key(0.0, Params::new().width(1.))
                        .key(1.0, Params::new().width(0.)),
                )
                .on_settle(cx.listener(move |this, _: &(), _, cx| {
                    // Lifetime over → start the collapse.
                    this.pages.toasts.begin_exit(id);
                    cx.notify();
                })),
        )
}
