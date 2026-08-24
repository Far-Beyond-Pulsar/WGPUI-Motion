//! Button zoo: variants, toggle chips, and a loading button.

use crate::{Story, shared};
use wgpui::{AnyElement, Hsla, IntoElement, ParentElement, Styled, div, point, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct ButtonsState {
    toggles: [bool; 4],
    loading: bool,
    done: bool,
}

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.buttons;
    let toggles = st.toggles;
    let loading = st.loading;
    let done = st.done;

    let chip_toggles: Vec<AnyElement> = ["Ray tracing", "Bloom", "Motion blur", "VSync"]
        .into_iter()
        .enumerate()
        .map(|(i, label)| {
            let on = toggles[i];
            let on_click = cx.listener(move |this: &mut Story, _, _, cx| {
                this.pages.buttons.toggles[i] = !this.pages.buttons.toggles[i];
                cx.notify();
            });

            div()
                .id(("tgl", i as u64))
                .pl_3()
                .pr_2()
                .py_1p5()
                .rounded_full()
                .text_xs()
                .cursor_pointer()
                .on_click(on_click)
                .motion(("tgl-motion", i as u64))
                .transition(Transition::token(MotionToken::Expressive))
                .variant_when(on, |s| s.bg(shared::ACCENT).text_color(shared::BG))
                .variant_when(!on, |s| s.bg(shared::SURFACE_HI).text_color(shared::MUTED))
                .while_hovered(|s| s.opacity(0.85))
                .child(
                    div().flex().items_center().gap_1p5().child(label).child(
                        div()
                            .id(("knob", i as u64))
                            .w(px(9.))
                            .h(px(9.))
                            .rounded_full()
                            .bg(if on {
                                shared::BG
                            } else {
                                shared::MUTED.opacity(0.6)
                            })
                            .opacity(if on { 1. } else { 0.7 })
                            .ml(if on { px(2.) } else { px(0.) })
                            .motion(("knob-motion", i as u64))
                            .duration(150.ms())
                            .curve(back_out()),
                    ),
                )
                .into_any_element()
        })
        .collect();

    let on_load = cx.listener(|this: &mut Story, _, _, cx| {
        if this.pages.buttons.loading || this.pages.buttons.done {
            return;
        }
        this.pages.buttons.loading = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1400))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.pages.buttons.loading = false;
                this.pages.buttons.done = true;
                cx.notify();
            });
            cx.background_executor()
                .timer(Duration::from_millis(1600))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.pages.buttons.done = false;
                cx.notify();
            });
        })
        .detach();
    });

    let variants: [(&str, Hsla, Hsla, Spring); 4] = [
        ("Primary", shared::ACCENT, shared::BG, Spring::SNAPPY),
        ("Success", shared::OK, shared::BG, Spring::GENTLE),
        ("Danger", shared::DANGER, shared::BG, Spring::STIFF),
        (
            "Secondary",
            shared::SURFACE_HI,
            shared::TEXT,
            Spring::DEFAULT,
        ),
    ];

    let body =
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(shared::section(
                "Variants",
                "Each variant gets a different press character via its spring preset.",
                div()
                    .flex()
                    .gap_3()
                    .children(variants.into_iter().enumerate().map(
                        |(i, (label, bg, fg, spring))| {
                            div()
                                .id(("btn-variant", i as u64))
                                .px_5()
                                .py_2p5()
                                .rounded_lg()
                                .bg(bg)
                                .text_color(fg)
                                .text_sm()
                                .font_weight(wgpui::FontWeight::SEMIBOLD)
                                .shadow(vec![shared::CARD_SHADOW])
                                .cursor_pointer()
                                .on_click(|_, _, _| {})
                                .motion(("btn-variant-motion", i as u64))
                                .transition(Transition::spring(spring))
                                .while_hovered(|s| {
                                    s.mt(px(-2.)).mb(px(2.)).shadow(vec![wgpui::BoxShadow {
                                        color: Hsla {
                                            h: 0.62,
                                            s: 0.5,
                                            l: 0.02,
                                            a: 0.65,
                                        },
                                        offset: point(px(0.), px(10.)),
                                        blur_radius: px(24.),
                                        spread_radius: px(0.),
                                    }])
                                })
                                .while_pressed(|s| s.mt(px(1.)).opacity(0.8))
                                .child(label)
                        },
                    )),
            ))
            .child(shared::section(
                "Toggle chips",
                "Expressive token — chips pop between states with a visible bounce.",
                div().flex().items_center().gap_2().children(chip_toggles),
            ))
            .child(shared::section(
                "Loading",
                "Label cross-fades into chasing dots, then a success beat, then back.",
                div()
                    .id("story-load-btn")
                    .w(px(220.))
                    .py_2p5()
                    .rounded_lg()
                    .bg(if done {
                        shared::OK
                    } else if loading {
                        shared::SURFACE_HI
                    } else {
                        shared::ACCENT
                    })
                    .text_color(if done || !loading {
                        shared::BG
                    } else {
                        shared::TEXT
                    })
                    .text_sm()
                    .font_weight(wgpui::FontWeight::SEMIBOLD)
                    .text_center()
                    .overflow_hidden()
                    .cursor_pointer()
                    .on_click(on_load)
                    .motion("story-load-btn-motion")
                    .transition(
                        Transition::new(200.ms())
                            .colors(Duration::from_millis(300))
                            .effects(Spring::snappy()),
                    )
                    .while_pressed(|s| s.opacity(0.85))
                    .child(if loading {
                        div()
                            .flex()
                            .justify_center()
                            .gap_1p5()
                            .children((0..3).map(|i| {
                                div()
                                    .id(("busy-dot", i as u64))
                                    .w(px(6.))
                                    .h(px(6.))
                                    .rounded_full()
                                    .bg(shared::ACCENT)
                                    .motion(("busy-dot-motion", i as u64))
                                    .delay(presets::stagger(i, Duration::from_millis(160)))
                                    .timeline(
                                        Timeline::new(Duration::from_millis(700))
                                            .curve(sine_in_out())
                                            .looping()
                                            .key(0.00, Params::new().opacity(0.25))
                                            .key(0.50, Params::new().opacity(1.))
                                            .key(1.00, Params::new().opacity(0.25)),
                                    )
                            }))
                    } else if done {
                        div().child("✓ Done")
                    } else {
                        div().child("Run export")
                    }),
            ));

    shared::section(
        "Buttons",
        "Same anatomy, different springs — feel is a parameter.",
        body,
    )
    .into_any_element()
}
