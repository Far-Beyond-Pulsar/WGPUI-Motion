//! Modal dialogs with full enter *and* exit choreography.
//!
//! The close path demonstrates the AnimatePresence-style pattern: the dialog
//! and scrim stay mounted while `leaving` is true, animate toward their
//! collapsed poses, and are removed from the model only when
//! `on_exit_complete` fires.

use wgpui::{
    App, Application, Bounds, Hsla, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, point, prelude::*, px, size,
};
use wgpui_motion::prelude::*;

const BG_DIM: Hsla = Hsla {
    h: 0.62,
    s: 0.30,
    l: 0.03,
    a: 0.0,
};
const BG_DIM_SHOWN: Hsla = Hsla {
    h: 0.62,
    s: 0.30,
    l: 0.03,
    a: 0.72,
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
const ACCENT_DIM: Hsla = Hsla {
    h: 0.56,
    s: 0.45,
    l: 0.22,
    a: 1.,
};
const DANGER: Hsla = Hsla {
    h: 0.99,
    s: 0.65,
    l: 0.55,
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
        a: 0.6,
    },
    offset: point(px(0.), px(12.)),
    blur_radius: px(36.),
    spread_radius: px(0.),
};

#[derive(Default)]
struct Modals {
    // Center dialog lifecycle: mounted = rendered at all; leaving = animating out.
    dialog_mounted: bool,
    dialog_leaving: bool,

    // Bottom sheet lifecycle.
    sheet_mounted: bool,
    sheet_leaving: bool,
}

impl Modals {
    fn open_dialog(&mut self, cx: &mut wgpui::Context<Self>) {
        self.dialog_mounted = true;
        self.dialog_leaving = false;
        cx.notify();
    }

    fn close_dialog(&mut self, cx: &mut wgpui::Context<Self>) {
        if self.dialog_mounted && !self.dialog_leaving {
            self.dialog_leaving = true;
            cx.notify();
        }
    }

    fn open_sheet(&mut self, cx: &mut wgpui::Context<Self>) {
        self.sheet_mounted = true;
        self.sheet_leaving = false;
        cx.notify();
    }

    fn close_sheet(&mut self, cx: &mut wgpui::Context<Self>) {
        if self.sheet_mounted && !self.sheet_leaving {
            self.sheet_leaving = true;
            cx.notify();
        }
    }
}

impl Render for Modals {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let dialog_visible = self.dialog_mounted;
        let dialog_leaving = self.dialog_leaving;
        let sheet_visible = self.sheet_mounted;
        let sheet_leaving = self.sheet_leaving;

        // Page content lives in its own layer and NEVER changes size when a
        // dialog mounts — overlays are absolute siblings on top, so mounting
        // or removing them cannot displace the centered flow (the classic
        // justify_center recenter-jump).
        div()
            .id("root")
            .size_full()
            .relative()
            .bg(SURFACE)
            .text_color(TEXT)
            .font_family(".SystemUIFont")
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(wgpui::FontWeight::BOLD)
                            .child("Modals & presence"),
                    )
                    .child(
                        div().text_sm().text_color(MUTED).child(
                            "Entrances play on mount; exits keep the element mounted until settled.",
                        ),
                    )
                    .child(self.launch_button("Open dialog", false, cx))
                    .child(self.launch_button("Open bottom sheet", true, cx)),
            )
            // Overlay layers: mounted/unmounted freely, layout-inert.
            .children(dialog_visible.then(|| {
                div()
                    .id("dialog-layer")
                    .absolute()
                    .inset_0()
                    .child(self.scrim(dialog_leaving, cx))
                    .child(
                        // Centering wrapper for the card; the card's entrance
                        // margin shifts inside this wrapper only.
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(self.dialog(dialog_leaving, cx)),
                    )
            }))
            .children(sheet_visible.then(|| {
                // Full-screen clipping layer pinned to the bottom: the
                // sheet's margin offset genuinely pushes it offscreen here,
                // so the slide-up entrance reads correctly.
                div()
                    .id("sheet-layer")
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .child(self.sheet(sheet_leaving, cx))
            }))
    }
}

impl Modals {
    fn launch_button(
        &self,
        label: &'static str,
        sheet: bool,
        cx: &mut wgpui::Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(("launch", sheet as u64))
            .px_5()
            .py_2()
            .rounded_lg()
            .bg(if sheet { ACCENT_DIM } else { ACCENT })
            .text_color(if sheet { TEXT } else { SURFACE })
            .text_sm()
            .font_weight(wgpui::FontWeight::SEMIBOLD)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                if sheet {
                    this.open_sheet(cx);
                } else {
                    this.open_dialog(cx);
                }
            }))
            .motion(("launch-motion", sheet as u64))
            .transition(Transition::token(MotionToken::EffectsFast))
            .while_hovered(|s| s.opacity(0.88))
            .while_pressed(|s| s.opacity(0.75))
            .child(label)
    }

    /// Full-screen dim layer behind dialogs. Fades in on mount, fades out on
    /// dismissal; its exit completion is coordinated with the card by the
    /// shared `leaving` flag (both finish together).
    fn scrim(&self, leaving: bool, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .id("scrim")
            .size_full()
            .absolute()
            .inset_0()
            .bg(BG_DIM_SHOWN)
            .cursor_pointer()
            .on_mouse_down(
                wgpui::MouseButton::Left,
                cx.listener(|this, _: &wgpui::MouseDownEvent, _, cx| {
                    // Clicking the scrim dismisses.
                    this.close_dialog(cx);
                }),
            )
            .motion("scrim-motion")
            .duration(220.ms())
            .curve(ease_out())
            .enter(|s| s.bg(BG_DIM))
            .exit_when(leaving, |s| s.bg(BG_DIM))
            .on_exit_complete(|_, window, _| window.refresh())
    }

    fn dialog(&self, leaving: bool, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .id("dialog")
            .w(px(420.))
            .rounded_xl()
            .bg(SURFACE_HI)
            .shadow(vec![CARD_SHADOW])
            .overflow_hidden()
            .motion("dialog-motion")
            // Entrance: pop in from a blurred, shifted-down pose. Scalars in
            // the enter pose are restated here so they animate rather than snap.
            .enter(|s| s.opacity(0.).mt(px(14.)).blur(8.))
            .base(|s| s.opacity(1.).mt(px(0.)).blur(0.))
            .timeline(presets::pop_in(420.ms()))
            // Every retarget uses expressive spatial springs.
            .transition(Transition::token(MotionToken::SpatialNormal))
            .exit_when(leaving, |s| s.opacity(0.).mt(px(10.)).blur(6.))
            .on_exit_complete(cx.listener(|this, _: &(), _, cx| {
                this.dialog_mounted = false;
                this.dialog_leaving = false;
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_6()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(wgpui::FontWeight::SEMIBOLD)
                            .child("Delete workspace?"),
                    )
                    .child(div().text_sm().text_color(MUTED).child(
                        "This removes every scene, shader and cache entry. There is no undo.",
                    )),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .px_6()
                    .pb_6()
                    .child(
                        div()
                            .id("cancel")
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .bg(SURFACE)
                            .text_sm()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx)))
                            .motion("cancel-motion")
                            .duration(120.ms())
                            .while_hovered(|s| s.bg(ACCENT_DIM))
                            .child("Cancel"),
                    )
                    .child(
                        div()
                            .id("confirm")
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .bg(DANGER)
                            .text_sm()
                            .font_weight(wgpui::FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx)))
                            .motion("confirm-motion")
                            .transition(Transition::token(MotionToken::EffectsFast))
                            .while_hovered(|s| s.opacity(0.85))
                            .while_pressed(|s| s.opacity(0.7))
                            .child("Delete"),
                    ),
            )
    }

    fn sheet(&self, leaving: bool, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .id("sheet")
            .w_full()
            .h(px(240.))
            .rounded_t_xl()
            .bg(SURFACE_HI)
            .shadow(vec![CARD_SHADOW])
            .overflow_hidden()
            .motion("sheet-motion")
            .transition(Transition::token(MotionToken::SpatialSlow))
            // Entrance: rises into place (restated in base so it animates).
            .enter(|s| s.mt(px(260.)).opacity(0.6))
            .base(|s| s.mt(px(0.)).opacity(1.))
            .exit_when(leaving, |s| s.mt(px(260.)).opacity(0.6))
            .on_exit_complete(cx.listener(|this, _: &(), _, cx| {
                this.sheet_mounted = false;
                this.sheet_leaving = false;
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_6()
                    .child(
                        div()
                            .w(px(44.))
                            .h(px(4.))
                            .rounded_full()
                            .bg(MUTED)
                            .mx_auto(),
                    )
                    .child(
                        div()
                            .text_base()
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
                                        .id(("fmt", i as u64))
                                        .px_4()
                                        .py_2()
                                        .rounded_md()
                                        .bg(SURFACE)
                                        .text_sm()
                                        .cursor_pointer()
                                        .on_click(|_, _, _| {})
                                        .motion(("fmt-motion", i as u64))
                                        .transition(Transition::token(MotionToken::EffectsNormal))
                                        .while_hovered(|s| s.bg(ACCENT_DIM))
                                        .while_pressed(|s| s.opacity(0.75))
                                        .child(fmt)
                                }),
                        ),
                    )
                    .child(
                        div()
                            .id("sheet-close")
                            .mt_auto()
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .bg(ACCENT)
                            .text_color(SURFACE)
                            .text_sm()
                            .font_weight(wgpui::FontWeight::SEMIBOLD)
                            .text_center()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.close_sheet(cx)))
                            .motion("sheet-close-motion")
                            .transition(Transition::token(MotionToken::EffectsFast))
                            .while_hovered(|s| s.opacity(0.9))
                            .child("Done"),
                    ),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(760.), px(520.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Modals::default()),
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
