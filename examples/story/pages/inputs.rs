//! Form micro-interactions: focus ring blooming from a second shadow,
//! floating label, strength meter, submit morph and error shake.

use std::time::Duration;

use crate::{Story, shared};
use wgpui::{AnyElement, Hsla, IntoElement, ParentElement, Styled, div, point, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default, PartialEq, Clone, Copy)]
enum Submit {
    #[default]
    Idle,
    Success,
}

#[derive(Default)]
pub struct InputsState {
    focused: bool,
    filled: bool,
    error_pending: bool,
    submit: Submit,
    strength: usize,
}

const CRISP_SHADOW: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla {
        h: 0.62,
        s: 0.5,
        l: 0.02,
        a: 0.45,
    },
    offset: point(px(0.), px(2.)),
    blur_radius: px(6.),
    spread_radius: px(0.),
};

const RING_OFF: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla {
        h: 0.56,
        s: 0.72,
        l: 0.60,
        a: 1.,
    },
    offset: point(px(0.), px(0.)),
    blur_radius: px(0.),
    spread_radius: px(0.),
};

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.inputs;
    let focused = st.focused;
    let filled = st.filled;
    let error = st.error_pending;
    let ok = st.submit == Submit::Success;

    // Consume one-shot flags.
    st.error_pending = false;
    if ok && st.submit == Submit::Success {
        // Revert handled by timer below.
    }

    let toggle_focus = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.inputs.focused = !this.pages.inputs.focused;
        cx.notify();
    });
    let autofill = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.inputs.filled = true;
        cx.notify();
    });
    let clear = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.inputs.filled = false;
        this.pages.inputs.submit = Submit::Idle;
        cx.notify();
    });
    let cycle_strength = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.inputs.strength = (this.pages.inputs.strength + 1) % 5;
        cx.notify();
    });
    let submit = cx.listener(|this: &mut Story, _, _, cx| {
        let st = &mut this.pages.inputs;
        if !st.filled {
            st.error_pending = true;
            cx.notify();
            return;
        }
        if st.submit != Submit::Success {
            st.submit = Submit::Success;
            cx.notify();
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1800))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.pages.inputs.submit = Submit::Idle;
                    this.pages.inputs.filled = false;
                    cx.notify();
                });
            })
            .detach();
        }
    });

    let floating = focused || filled;
    let hue = 0.36 - st.strength as f32 * 0.08;
    let seg_color = Hsla {
        h: hue,
        s: 0.65,
        l: 0.52,
        a: 1.,
    };
    let strength = st.strength;

    let body = div()
        .flex()
        .flex_col()
        .gap_4()
        .max_w(px(480.))
        .child(
            // Field with focus ring living in box_shadow[1].
            div()
                .id("in-field")
                .w_full()
                .h(px(52.))
                .rounded_md()
                .bg(shared::FIELD_BG)
                .shadow(vec![CRISP_SHADOW])
                .cursor_text()
                .on_click(toggle_focus)
                .motion("in-field-motion")
                .transition(Transition::token(MotionToken::EffectsNormal))
                .variant_when(focused, |s| {
                    s.bg(shared::SURFACE_HI).shadow(vec![
                        CRISP_SHADOW,
                        wgpui::BoxShadow {
                            color: Hsla {
                                a: 0.45,
                                ..RING_OFF.color
                            },
                            offset: RING_OFF.offset,
                            blur_radius: px(14.),
                            spread_radius: px(1.),
                        },
                    ])
                })
                .variant_when(!focused, |s| s.shadow(vec![CRISP_SHADOW, RING_OFF]))
                .variant_when(error, |s| s.bg(shared::DANGER.opacity(0.18)))
                .timeline(shake_x())
                .replay_timeline_when(error)
                .child(
                    div()
                        .id("in-label")
                        .pl_3()
                        .motion("in-label-motion")
                        .transition(Transition::token(MotionToken::EffectsFast))
                        .variant_when(!floating, |s| s.text_size(px(14.)).mt(px(15.)))
                        .variant_when(floating, |s| s.text_size(px(10.)).mt(px(6.)))
                        .text_color(if floating {
                            shared::ACCENT
                        } else {
                            shared::MUTED
                        })
                        .child("PROJECT NAME"),
                )
                .child(
                    div()
                        .pl_3()
                        .mt(px(-16.))
                        .flex()
                        .items_center()
                        .h(px(20.))
                        .child(if filled {
                            div()
                                .text_sm()
                                .text_color(shared::TEXT)
                                .child("nebula-renderer")
                        } else {
                            div().child("")
                        })
                        .children(focused.then(|| {
                            div()
                                .id("caret")
                                .w(px(2.))
                                .h(px(14.))
                                .ml(px(1.))
                                .bg(shared::ACCENT)
                                .motion("caret-motion")
                                .timeline(
                                    presets::pulse(0.1, 1., Duration::from_millis(900)).looping(),
                                )
                        })),
                ),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .gap_2()
                .child(shared::chip("autofill", "autofill", false, autofill))
                .child(shared::chip("clear-all", "clear", false, clear)),
        )
        .child(shared::section(
            "Load meter",
            "Segments fill on back_out; the label cross-fades between states.",
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(shared::chip("cycle", "cycle load", false, cycle_strength))
                .child(div().flex_1().flex().gap_1().children((0..4).map(move |i| {
                    div()
                        .id(("meter-seg", i as u64))
                        .h(px(6.))
                        .flex_1()
                        .rounded_full()
                        .bg(shared::FIELD_BG)
                        .overflow_hidden()
                        .motion(("meter-seg-motion", i as u64))
                        .duration(260.ms())
                        .curve(back_out())
                        .variant_when(i < strength, move |s| s.bg(seg_color))
                })))
                .child(
                    div()
                        .w(px(48.))
                        .text_xs()
                        .text_color(shared::MUTED)
                        .motion("meter-label")
                        .duration(150.ms())
                        .child(match strength {
                            0 => "idle",
                            1 => "light",
                            2 => "fair",
                            3 => "heavy",
                            _ => "peak",
                        }),
                ),
        ))
        .child(
            div()
                .id("in-submit")
                .w_full()
                .py_2p5()
                .rounded_md()
                .bg(if ok { shared::OK } else { shared::ACCENT })
                .text_color(shared::BG)
                .text_sm()
                .font_weight(wgpui::FontWeight::SEMIBOLD)
                .text_center()
                .cursor_pointer()
                .on_click(submit)
                .motion("in-submit-motion")
                .transition(Transition::token(MotionToken::EffectsNormal))
                .while_hovered(|s| s.opacity(0.9))
                .while_pressed(|s| s.opacity(0.75))
                .child(if ok { "✓ Submitted" } else { "Submit" }),
        );

    shared::section(
        "Inputs",
        "Focus ring grows from a second box-shadow that never existed at rest.",
        body,
    )
    .into_any_element()
}

fn shake_x() -> Timeline {
    Timeline::new(Duration::from_millis(360))
        .curve(linear())
        .key(0.0, Params::new().margin_left(0.))
        .key(0.2, Params::new().margin_left(-7.))
        .key(0.4, Params::new().margin_left(7.))
        .key(0.6, Params::new().margin_left(-4.))
        .key(0.8, Params::new().margin_left(2.))
        .key(1.0, Params::new().margin_left(0.))
}
