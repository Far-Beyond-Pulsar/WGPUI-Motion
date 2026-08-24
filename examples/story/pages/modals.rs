//! Modals: full AnimatePresence lifecycle scoped to a stage.

use crate::{Story, shared};
use wgpui::{AnyElement, Hsla, IntoElement, ParentElement, Styled, div, point, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct ModalsState {
    dialog_mounted: bool,
    dialog_leaving: bool,
    sheet_mounted: bool,
    sheet_leaving: bool,
}

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.modals;
    let (d_open, d_leaving) = (st.dialog_mounted, st.dialog_leaving);
    let (s_open, s_leaving) = (st.sheet_mounted, st.sheet_leaving);

    let open_dialog = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.modals.dialog_mounted = true;
        this.pages.modals.dialog_leaving = false;
        cx.notify();
    });
    let close_dialog = cx.listener(|this: &mut Story, _, _, cx| {
        if this.pages.modals.dialog_mounted && !this.pages.modals.dialog_leaving {
            this.pages.modals.dialog_leaving = true;
            cx.notify();
        }
    });
    let open_sheet = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.modals.sheet_mounted = true;
        this.pages.modals.sheet_leaving = false;
        cx.notify();
    });
    let close_sheet = cx.listener(|this: &mut Story, _, _, cx| {
        if this.pages.modals.sheet_mounted && !this.pages.modals.sheet_leaving {
            this.pages.modals.sheet_leaving = true;
            cx.notify();
        }
    });

    shared::section(
        "Modals",
        "Overlays mount in an absolute layer — the page behind never reflows.",
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(shared::chip(
                        "open-dialog",
                        "open dialog",
                        d_open,
                        open_dialog,
                    ))
                    .child(shared::chip("open-sheet", "open sheet", s_open, open_sheet)),
            )
            .child(
                // The demo stage acts as a mini-window.
                shared::stage(340.)
                    .child(
                        div()
                            .p_4()
                            .text_xs()
                            .text_color(shared::MUTED)
                            .child("page content — watch it stay perfectly still"),
                    )
                    .children(d_open.then(|| {
                        div()
                            .id("dialog-layer")
                            .absolute()
                            .inset_0()
                            .child(scrim(d_leaving, close_dialog))
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(dialog_card(d_leaving, cx)),
                            )
                    }))
                    .children(s_open.then(|| {
                        div()
                            .id("sheet-layer")
                            .absolute()
                            .inset_0()
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .justify_end()
                            .child(sheet(s_leaving, close_sheet))
                    })),
            ),
    )
    .into_any_element()
}

fn scrim(
    leaving: bool,
    on_click: impl Fn(&(), &mut wgpui::Window, &mut wgpui::App) + 'static,
) -> impl IntoElement {
    let dim_hidden = Hsla {
        h: 0.62,
        s: 0.30,
        l: 0.03,
        a: 0.0,
    };
    let dim_shown = Hsla {
        h: 0.62,
        s: 0.30,
        l: 0.03,
        a: 0.72,
    };

    div()
        .id("modal-scrim")
        .absolute()
        .inset_0()
        .bg(dim_shown)
        .cursor_pointer()
        .on_mouse_down(
            wgpui::MouseButton::Left,
            move |_: &wgpui::MouseDownEvent, window, cx| {
                on_click(&(), window, cx);
            },
        )
        .motion("modal-scrim-motion")
        .duration(220.ms())
        .curve(ease_out())
        .enter(move |s| s.bg(dim_hidden))
        .exit_when(leaving, move |s| s.bg(dim_hidden))
}

fn dialog_card(leaving: bool, cx: &mut wgpui::Context<Story>) -> impl IntoElement {
    let on_cancel = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.modals.dialog_leaving = true;
        cx.notify();
    });
    let on_confirm = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.modals.dialog_leaving = true;
        cx.notify();
    });

    let shadow = wgpui::BoxShadow {
        color: Hsla {
            h: 0.62,
            s: 0.5,
            l: 0.02,
            a: 0.6,
        },
        offset: point(px(0.), px(12.)),
        blur_radius: px(36.),
        spread_radius: px(0.),
    };

    div()
        .id("dialog-card")
        .w(px(360.))
        .rounded_xl()
        .bg(shared::SURFACE_HI)
        .shadow(vec![shadow])
        .overflow_hidden()
        .motion("dialog-card-motion")
        .transition(Transition::token(MotionToken::SpatialNormal))
        .enter(|s| s.opacity(0.).mt(px(14.)).blur(8.))
        .base(|s| s.opacity(1.).mt(px(0.)).blur(0.))
        .timeline(presets::pop_in(420.ms()))
        .exit_when(leaving, |s| s.opacity(0.).mt(px(10.)).blur(6.))
        // The overlay stays mounted at its collapsed pose while `leaving` is
        // true; reopening flips the condition back and everything tweens in.
        .on_exit_complete(|_, _, _| {})
        .child(div().flex().flex_col().gap_2().p_5().children(vec![
                div()
                    .text_base()
                    .font_weight(wgpui::FontWeight::SEMIBOLD)
                    .child("Delete workspace?"),
                div().text_sm().text_color(shared::MUTED).child(
                    "This removes every scene, shader and cache entry. There is no undo.",
                ),
            ]))
        .child(
            div()
                .flex()
                .justify_end()
                .gap_2()
                .px_5()
                .pb_5()
                .child(
                    div()
                        .id("dlg-cancel")
                        .px_4()
                        .py_2()
                        .rounded_md()
                        .bg(shared::SURFACE)
                        .text_sm()
                        .cursor_pointer()
                        .on_click(on_cancel)
                        .motion("dlg-cancel-motion")
                        .duration(120.ms())
                        .while_hovered(|s| s.bg(shared::ACCENT_DIM))
                        .child("Cancel"),
                )
                .child(
                    div()
                        .id("dlg-confirm")
                        .px_4()
                        .py_2()
                        .rounded_md()
                        .bg(shared::DANGER)
                        .text_sm()
                        .font_weight(wgpui::FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .on_click(on_confirm)
                        .motion("dlg-confirm-motion")
                        .transition(Transition::token(MotionToken::EffectsFast))
                        .while_hovered(|s| s.opacity(0.85))
                        .while_pressed(|s| s.opacity(0.7))
                        .child("Delete"),
                ),
        )
}

fn sheet(
    leaving: bool,
    close: impl Fn(&wgpui::ClickEvent, &mut wgpui::Window, &mut wgpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id("sheet-card")
        .w_full()
        .h(px(200.))
        .rounded_t_xl()
        .bg(shared::SURFACE_HI)
        .overflow_hidden()
        .motion("sheet-card-motion")
        .transition(Transition::token(MotionToken::SpatialSlow))
        .enter(|s| s.mt(px(210.)).opacity(0.6))
        .base(|s| s.mt(px(0.)).opacity(1.))
        .exit_when(leaving, |s| s.mt(px(210.)).opacity(0.6))
        .on_exit_complete(move |_, _, _| {})
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p_5()
                .h_full()
                .child(
                    div()
                        .w(px(44.))
                        .h(px(4.))
                        .rounded_full()
                        .bg(shared::MUTED)
                        .mx_auto(),
                )
                .child(
                    div()
                        .text_sm()
                        .font_weight(wgpui::FontWeight::SEMIBOLD)
                        .child("Export options"),
                )
                .child(
                    div().flex().gap_2().children(
                        ["PNG", "WEBP", "KTX2"]
                            .into_iter()
                            .enumerate()
                            .map(|(i, fmt)| {
                                div()
                                    .id(("fmt-chip", i as u64))
                                    .px_3()
                                    .py_1p5()
                                    .rounded_md()
                                    .bg(shared::SURFACE)
                                    .text_xs()
                                    .cursor_pointer()
                                    .on_click(|_, _, _| {})
                                    .motion(("fmt-chip-motion", i as u64))
                                    .duration(140.ms())
                                    .while_hovered(|s| s.bg(shared::ACCENT_DIM))
                                    .while_pressed(|s| s.opacity(0.75))
                                    .child(fmt)
                            }),
                    ),
                )
                .child(
                    div()
                        .id("sheet-done")
                        .mt_auto()
                        .px_4()
                        .py_2()
                        .rounded_md()
                        .bg(shared::ACCENT)
                        .text_color(shared::BG)
                        .text_xs()
                        .font_weight(wgpui::FontWeight::SEMIBOLD)
                        .text_center()
                        .cursor_pointer()
                        .on_click(close)
                        .motion("sheet-done-motion")
                        .while_hovered(|s| s.opacity(0.9))
                        .child("Done"),
                ),
        )
}
