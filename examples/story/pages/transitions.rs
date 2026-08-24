//! Implicit CSS-style transitions: change styles, everything tweens.

use crate::{shared, Story};
use wgpui::{
    AnyElement, Hsla, IntoElement, ParentElement, Styled, div, prelude::*, px, relative,
};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct TransitionsState {
    panel_open: bool,
    chip_alt: bool,
}

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.transitions;
    let open = st.panel_open;
    let alt = st.chip_alt;

    let toggle = {
        let on_toggle = cx.listener(|this: &mut Story, _, _, cx| {
            this.pages.transitions.panel_open = !this.pages.transitions.panel_open;
            cx.notify();
        });
        let on_chip = cx.listener(|this: &mut Story, _, _, cx| {
            this.pages.transitions.chip_alt = !this.pages.transitions.chip_alt;
            cx.notify();
        });

        div()
            .flex()
            .flex_col()
            .gap_4()
            // The canonical demo.
            .child(shared::section(
                "One boolean",
                "The button only flips model state — every style below tweens on its own.",
                div().flex().flex_col().gap_3().children(vec![
                    toggle_button(open, on_toggle).into_any_element(),
                    animated_panel(open).into_any_element(),
                ]),
            ))
            // when/unless + build-time conditionals.
            .child(shared::section(
                "Build-time conditionals",
                ".when / .unless compose any builder chain; .variant_when animates in and out.",
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(chip_row(alt, on_chip))
                    .child(
                        div()
                            .text_xs()
                            .text_color(shared::MUTED)
                            .child(if alt {
                                "padding 12 · radius 10"
                            } else {
                                "padding 6 · radius 20"
                            }),
                    ),
            ))
            .into_any_element()
    };

    shared::section("Transitions", "Interrupt freely — retargets restart from the displayed value.", toggle)
        .into_any_element()
}

fn toggle_button(open: bool, on_click: impl Fn(&wgpui::ClickEvent, &mut wgpui::Window, &mut wgpui::App) + 'static) -> impl IntoElement {
    div()
        .id("trans-toggle")
        .w(px(150.))
        .py_2()
        .rounded_md()
        .bg(shared::ACCENT_DIM)
        .text_color(shared::TEXT)
        .text_center()
        .text_sm()
        .cursor_pointer()
        .on_click(on_click)
        .motion("trans-toggle-motion")
        .duration(160.ms())
        .curve(ease_out())
        .variant_when(!open, |s| s.bg(shared::SURFACE_HI))
        .child(if open { "Close panel" } else { "Open panel" })
}

fn animated_panel(open: bool) -> impl IntoElement {
    div()
        .id("trans-panel")
        .h(px(84.))
        .rounded_lg()
        .flex()
        .items_center()
        .px_4()
        .overflow_hidden()
        .bg(Hsla { h: 0.62, s: 0.26, l: 0.105, a: 1. })
        .motion("trans-panel-motion")
        // Geometry moves fast; background color drifts slowly.
        .transition(Transition::new(320.ms()).colors(Duration::from_millis(700)))
        .variant_when(open, |s| s.w(relative(1.)).bg(shared::ACCENT_DIM).rounded(px(12.)))
        .variant_when(!open, |s| {
            s.w(relative(0.14)).bg(shared::SURFACE_HI).rounded(px(24.))
        })
        .child(
            div()
                .text_sm()
                .whitespace_nowrap()
                .child(if open {
                    "width · radius and background animate independently"
                } else {
                    ""
                }),
        )
}

fn chip_row(alt: bool, on_chip: impl Fn(&wgpui::ClickEvent, &mut wgpui::Window, &mut wgpui::App) + 'static) -> impl IntoElement {
    div()
        .id("trans-chip")
        .px_4()
        .py_2()
        .bg(shared::SURFACE_HI)
        .text_color(shared::TEXT)
        .text_sm()
        .rounded_md()
        .cursor_pointer()
        .on_click(on_chip)
        .motion("trans-chip-motion")
        .duration(200.ms())
        .when(alt, |m| m.variant_when(true, |s| s.p_3().rounded(px(10.))))
        .unless(alt, |m| m.variant_when(true, |s| s.p_1p5().rounded(px(20.))))
        .while_hovered(|s| s.bg(shared::ACCENT_DIM))
        .child("click to reflow me")
}
