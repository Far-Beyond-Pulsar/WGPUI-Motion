//! Gesture springs: hover lift, press squash, and momentum through
//! interruptions.

use crate::{Story, shared};
use wgpui::{AnyElement, IntoElement, ParentElement, Styled, div, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct SpringsState {
    launched: bool,
}

const PRESETS: [(&str, Spring); 4] = [
    ("gentle", Spring::GENTLE),
    ("snappy", Spring::SNAPPY),
    ("bouncy", Spring::BOUNCY),
    ("stiff", Spring::STIFF),
];

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.springs;
    let launched = st.launched;

    let buttons = PRESETS.into_iter().enumerate().map(|(i, (name, spring))| {
        div()
            .id(("spring-btn", i as u64))
            .w(px(110.))
            .py_3()
            .rounded_lg()
            .bg(shared::SURFACE_HI)
            .text_color(shared::TEXT)
            .text_center()
            .text_sm()
            .shadow(vec![shared::CARD_SHADOW])
            .cursor_pointer()
            .on_click(|_, _, _| {})
            .motion(("spring-btn-motion", i as u64))
            .transition(Transition::spring(spring))
            .while_hovered(|s| s.mt(px(-3.)).bg(shared::ACCENT_DIM))
            .while_pressed(|s| s.opacity(0.75).mt(px(2.)))
            .child(name)
    });

    let launch = cx.listener(|this: &mut Story, _: &wgpui::ClickEvent, _, cx| {
        this.pages.springs.launched = !this.pages.springs.launched;
        cx.notify();
    });

    let body = div()
        .flex()
        .flex_col()
        .gap_4()
        .child(shared::section(
            "Preset feels",
            "Hover to lift, press to squash. Same anatomy, different springs.",
            div().flex().gap_3().children(buttons),
        ))
        .child(shared::section(
            "Velocity carry",
            "Launch the dot, then click again mid-flight. Rapid retargets inherit momentum.",
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(
                    div()
                        .id("springs-launch")
                        .px_4()
                        .py_2()
                        .rounded_md()
                        .bg(shared::ACCENT)
                        .text_color(shared::BG)
                        .text_sm()
                        .font_weight(wgpui::FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .on_click(launch)
                        .motion("springs-launch-motion")
                        .duration(130.ms())
                        .while_hovered(|s| s.opacity(0.9))
                        .while_pressed(|s| s.opacity(0.72)),
                )
                .child(
                    div().relative().h(px(36.)).flex_1().max_w(px(420.)).child(
                        div()
                            .id("carry-dot")
                            .absolute()
                            .top(px(9.))
                            .left_0()
                            .ml(if launched { px(300.) } else { px(0.) })
                            .w(px(18.))
                            .h(px(18.))
                            .rounded_full()
                            .bg(shared::ACCENT)
                            .motion("carry-dot-motion")
                            .transition(Transition::spring(Spring::bouncy())),
                    ),
                ),
        ));

    shared::section(
        "Springs",
        "Physical springs with real velocity state.",
        body,
    )
    .into_any_element()
}
