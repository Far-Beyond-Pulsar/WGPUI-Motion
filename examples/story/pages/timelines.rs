//! Keyframe timeline playground: loops, breathing glows, shake-on-demand,
//! and a replayable pop-in.

use crate::{Story, shared};
use wgpui::{AnyElement, Hsla, IntoElement, ParentElement, Styled, div, point, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct TimelinesState {
    replay_pop: bool,
    error: bool,
}

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.timelines;

    let on_replay = cx.listener(|this: &mut Story, _, _, cx| {
        // One-shot edge: set true this frame, cleared below.
        this.pages.timelines.replay_pop = true;
        cx.notify();
    });
    let pop_edge = st.replay_pop;
    st.replay_pop = false;

    let error = st.error;
    // Consume the one-shot shake flag.
    let fire_error = st.error;
    st.error = false;
    let _ = fire_error;

    let on_shake = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.timelines.error = true;
        cx.notify();
    });

    let body = div()
        .flex()
        .flex_col()
        .gap_4()
        .child(shared::section(
            "Loops",
            "Infinite timelines keep the frame ticker alive only while they run.",
            typing_dots(),
        ))
        .child(shared::section(
            "Breathing glow",
            "Alternate looping ping-pongs shadow alpha and blur around the base color.",
            glow_card(),
        ))
        .child(shared::section(
            "Replay on demand",
            "replay_timeline_when fires on every false -> true edge. Shake!",
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .id("shake-btn")
                        .px_4()
                        .py_2()
                        .rounded_md()
                        .bg(shared::DANGER)
                        .text_color(shared::TEXT)
                        .text_sm()
                        .font_weight(wgpui::FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .on_click(on_shake)
                        .motion("shake-btn-motion")
                        .transition(Transition::token(MotionToken::EffectsFast))
                        .timeline(shake_timeline())
                        .replay_timeline_when(error)
                        .while_pressed(|s| s.opacity(0.8))
                        .child("trigger shake"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(shared::MUTED)
                        .child("margin-left keyframes, linear curve"),
                ),
        ))
        .child(shared::section(
            "Pop-in",
            "Click to replay: enter pose + back_out keyframes + fill-forward hold.",
            div().flex().items_center().gap_3().children(vec![
                shared::chip("pop-replay", "replay", false, on_replay).into_any_element(),
                pop_card(pop_edge).into_any_element(),
            ]),
        ));

    shared::section(
        "Timelines",
        "@keyframes in Rust — sampled keyframes with hold/wrap/alternate modes.",
        body,
    )
    .into_any_element()
}

fn typing_dots() -> impl IntoElement {
    let period = Duration::from_millis(1100);

    div().flex().gap_2().children((0..3).map(|i| {
        div()
            .id(("dot", i as u64))
            .w(px(12.))
            .h(px(12.))
            .rounded_full()
            .bg(shared::ACCENT)
            .motion(("dot-motion", i as u64))
            .delay(presets::stagger(i, period / 3))
            .timeline(
                Timeline::new(period)
                    .curve(sine_in_out())
                    .looping()
                    .key(0.00, Params::new().opacity(0.25).margin_top(0.))
                    .key(0.30, Params::new().opacity(1.).margin_top(-6.))
                    .key(0.60, Params::new().opacity(0.25).margin_top(0.))
                    .key(1.00, Params::new().opacity(0.25).margin_top(0.)),
            )
    }))
}

fn glow_card() -> impl IntoElement {
    div()
        .id("glow-card")
        .w(px(220.))
        .rounded_lg()
        .bg(shared::SURFACE_HI)
        .p_4()
        .shadow(vec![wgpui::BoxShadow {
            color: Hsla {
                h: 0.56,
                s: 0.72,
                l: 0.6,
                a: 0.15,
            },
            offset: point(px(0.), px(0.)),
            blur_radius: px(14.),
            spread_radius: px(1.),
        }])
        .motion("glow-card-motion")
        .timeline(
            Timeline::new(Duration::from_millis(1600))
                .curve(sine_in_out())
                .alternate_looping()
                .key(
                    0.0,
                    Params::new()
                        .shadow_color_alpha(0.10)
                        .shadow_blur(8.)
                        .shadow_spread(0.),
                )
                .key(
                    1.0,
                    Params::new()
                        .shadow_color_alpha(0.45)
                        .shadow_blur(28.)
                        .shadow_spread(2.),
                ),
        )
        .child(div().text_sm().child("breathing"))
}

fn shake_timeline() -> Timeline {
    Timeline::new(Duration::from_millis(420))
        .curve(linear())
        .key(0.00, Params::new().margin_left(0.))
        .key(0.20, Params::new().margin_left(-8.))
        .key(0.40, Params::new().margin_left(8.))
        .key(0.60, Params::new().margin_left(-5.))
        .key(0.80, Params::new().margin_left(3.))
        .key(1.00, Params::new().margin_left(0.))
}

fn pop_card(replay: bool) -> impl IntoElement {
    div()
        .id("pop-card")
        .w(px(180.))
        .h(px(72.))
        .rounded_lg()
        .bg(shared::SURFACE_HI)
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .cursor_pointer()
        .motion("pop-card-motion")
        .enter(|s| s.opacity(0.).blur(6.))
        .base(|s| s.opacity(1.).blur(0.))
        .timeline(presets::pop_in(500.ms()))
        .replay_timeline_when(replay)
        .while_hovered(|s| s.bg(shared::ACCENT_DIM))
        .child(div().text_sm().text_color(shared::MUTED).child("pop!"))
}
