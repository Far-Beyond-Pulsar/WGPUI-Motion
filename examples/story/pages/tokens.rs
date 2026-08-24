//! Design tokens: every MotionToken shuttling the same dot, side by side.

use crate::{Story, shared};
use wgpui::{AnyElement, IntoElement, ParentElement, Styled, div, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct TokensState {
    launched: bool,
}

const TOKENS: [MotionToken; 7] = [
    MotionToken::SpatialFast,
    MotionToken::SpatialNormal,
    MotionToken::SpatialSlow,
    MotionToken::EffectsFast,
    MotionToken::EffectsNormal,
    MotionToken::EffectsSlow,
    MotionToken::Expressive,
];

const NAMES: [&str; 7] = [
    "SpatialFast",
    "SpatialNormal",
    "SpatialSlow",
    "EffectsFast",
    "EffectsNormal",
    "EffectsSlow",
    "Expressive",
];

const NOTES: [&str; 7] = [
    "critical · very quick",
    "slight yield",
    "slower, visible settle",
    "near-instant surface",
    "default effect feel",
    "slow drift",
    "playful overshoot",
];

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let launched = story.pages.tokens.launched;

    let launch = cx.listener(|this: &mut Story, _: &wgpui::ClickEvent, _, cx| {
        this.pages.tokens.launched = !this.pages.tokens.launched;
        cx.notify();
    });

    let rows = TOKENS
        .into_iter()
        .enumerate()
        .map(|(i, _token)| token_row(i, launched));

    shared::section(
        "Design tokens",
        "Seven named feels. Launch them together and compare character.",
        div().flex().flex_col().gap_4().children(vec![
            shared::chip(
                "tokens-launch",
                if launched {
                    "← return"
                } else {
                    "launch all →"
                },
                launched,
                launch,
            )
            .into_any_element(),
            div()
                .flex()
                .flex_col()
                .gap_2()
                .max_w(px(520.))
                .children(rows)
                .into_any_element(),
            shared::code_block(&[
                "// Anywhere a spring fits:",
                ".transition(Transition::token(MotionToken::SpatialNormal))",
                "",
                "// Or derive your own:",
                "Spring::mass_spring(mass, damping_ratio, stiffness)",
            ])
            .into_any_element(),
        ]),
    )
    .into_any_element()
}

fn token_row(index: usize, launched: bool) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            div()
                .w(px(110.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_xs()
                        .font_weight(wgpui::FontWeight::SEMIBOLD)
                        .text_color(shared::TEXT)
                        .child(NAMES[index]),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(shared::MUTED)
                        .child(NOTES[index]),
                ),
        )
        .child(
            div()
                .w(px(320.))
                .h(px(22.))
                .rounded_md()
                .bg(shared::FIELD_BG)
                .relative()
                .overflow_hidden()
                .child(
                    div()
                        .id(("token-dot", index as u64))
                        .absolute()
                        .top(px(4.))
                        .left_0()
                        .ml(if launched { px(290.) } else { px(0.) })
                        .w(px(14.))
                        .h(px(14.))
                        .rounded_full()
                        .bg(if NAMES[index] == "Expressive" {
                            shared::WARN
                        } else {
                            shared::ACCENT
                        })
                        .motion(("token-dot-motion", index as u64))
                        // Each row rides its own token.
                        .transition(Transition::token(TOKENS[index])),
                ),
        )
}
