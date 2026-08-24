//! Per-channel timing: different property groups moving at different speeds,
//! plus transition delays.

use crate::{shared, Story};
use wgpui::{AnyElement, Hsla, IntoElement, ParentElement, Styled, div, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct ChannelsState {
    armed: bool,
}

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.channels;
    let armed = st.armed;

    let toggle = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.channels.armed = !this.pages.channels.armed;
        cx.notify();
    });

    let body = div().flex().flex_col().gap_4()
        .child(shared::section(
            "Split timing",
            "Hover — layout resolves in 140ms while the hue drift takes 900ms.",
            hover_card(),
        ))
        .child(shared::section(
            "Delays",
            "Arm the row: each chip starts 120ms after its neighbor. Delay is per-transition.",
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    shared::chip("chan-arm", if armed { "disarm" } else { "arm" }, armed, toggle),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .children((0..4).map(|i| {
                            div()
                                .id(("delay-chip", i as u64))
                                .w(px(72.))
                                .py_2()
                                .rounded_md()
                                .bg(shared::SURFACE_HI)
                                .text_xs()
                                .text_center()
                                .text_color(shared::MUTED)
                                .motion(("delay-chip-motion", i as u64))
                                // Delay applies on every retarget.
                                .delay(presets::stagger(i, 120.ms()))
                                .duration(240.ms())
                                .curve(back_out())
                                .variant_when(armed, |s| {
                                    s.bg(shared::ACCENT)
                                        .text_color(shared::BG)
                                        .mt(px(-4.))
                                })
                                .variant_when(!armed, |s| {
                                    s.bg(shared::SURFACE_HI).text_color(shared::MUTED)
                                })
                                .child(format!("+{}", i * 120))
                        })),
                ),
        ));

    shared::section(
        "Channels",
        "Timing follows CSS intuition — group properties move together unless overridden.",
        body,
    )
    .into_any_element()
}

fn hover_card() -> impl IntoElement {
    div()
        .id("channel-card")
        .w(px(340.))
        .rounded_xl()
        .p_5()
        .bg(shared::SURFACE_HI)
        .shadow(vec![shared::CARD_SHADOW])
        .cursor_pointer()
        .motion("channel-card-motion")
        .transition(
            Transition::new(140.ms())
                .layout(Duration::from_millis(140))
                .colors(Duration::from_millis(900)),
        )
        .while_hovered(|s| {
            s.w(px(400.)).bg(Hsla {
                h: 0.44,
                ..shared::SURFACE_HI
            })
        })
        .child(
            div()
                .text_sm()
                .text_color(shared::MUTED)
                .whitespace_nowrap()
                .child("hover me"),
        )
}
