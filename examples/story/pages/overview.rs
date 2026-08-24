//! Landing page: what the library is, how to read the tour.

use crate::{Story, shared};
use wgpui::{AnyElement, Hsla, IntoElement, ParentElement, Styled, div, point, prelude::*, px};
use wgpui_motion::prelude::*;

const FEATURES: [(&str, &str, usize); 8] = [
    (
        "Implicit transitions",
        "Change styles; everything tweens. CSS mental model, zero animation code.",
        1,
    ),
    (
        "Springs",
        "Real velocity state — interrupt mid-flight and momentum carries.",
        2,
    ),
    (
        "Channels",
        "Layout in 140ms while colors drift for 900ms.",
        3,
    ),
    (
        "Curves",
        "31 named easings + arbitrary cubic-bezier + closures.",
        4,
    ),
    (
        "Timelines",
        "@keyframes with hold/wrap/alternate semantics.",
        5,
    ),
    (
        "Presence",
        "Exit animations that keep elements mounted until settled.",
        10,
    ),
    (
        "Sub-field targets",
        "One corner, one edge, one color channel, one shadow, one gradient stop.",
        16,
    ),
    (
        "Design tokens",
        "Seven named feels shared across an app like color tokens.",
        19,
    ),
];

pub fn page(story: &mut Story, _cx: &mut wgpui::Context<Story>) -> AnyElement {
    let _ = story;

    let cards = FEATURES
        .into_iter()
        .enumerate()
        .map(|(i, (title, body, target))| feature_card(i, title, body, target));

    div()
        .flex()
        .flex_col()
        .gap_4()
        // Hero.
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(shared::pill("v0.1", shared::ACCENT))
                        .child(shared::pill("20 pages", shared::SURFACE_HI)),
                )
                .child(
                    div()
                        .text_2xl()
                        .font_weight(wgpui::FontWeight::BOLD)
                        .child("A complete motion system for WGPUI"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(shared::MUTED)
                        .max_w(px(560.))
                        .child(
                            "Implicit CSS-style transitions, physical springs, keyframe timelines \
                         and gesture variants — rebuilt as a modular effects architecture. \
                         Every demo on this tour is live: click things, hover things, break \
                         animations mid-flight.",
                        ),
                ),
        )
        .child(shared::code_block(&[
            "use wgpui_motion::prelude::*;",
            "",
            "// That's the whole animation:",
            "div()",
            "    .id(\"panel\")",
            "    .motion(\"panel\")",
            "    .duration(240.ms())",
            "    .curve(ease_out())",
            "    .variant_when(open,  |s| s.w(relative(0.35)))",
            "    .variant_when(!open, |s| s.w(px(48.)))",
        ]))
        .child(
            div()
                .text_sm()
                .font_weight(wgpui::FontWeight::SEMIBOLD)
                .text_color(shared::MUTED)
                .child("THE TOUR"),
        )
        .child(div().grid().grid_cols(2).gap_3().children(cards))
        .into_any_element()
}

fn feature_card(
    index: usize,
    title: &'static str,
    body: &'static str,
    target: usize,
) -> impl IntoElement {
    let accent = [shared::ACCENT, shared::OK, shared::WARN, shared::DANGER][index % 4];

    div()
        .id(("feature", index as u64))
        .rounded_lg()
        .bg(shared::SURFACE)
        .p_4()
        .flex()
        .flex_col()
        .gap_1p5()
        .cursor_pointer()
        .shadow(vec![shared::CARD_SHADOW])
        .motion(("feature-motion", index as u64))
        .delay(presets::stagger(index, 40.ms()))
        .timeline(presets::slide_up(320.ms()))
        .transition(Transition::token(MotionToken::SpatialNormal))
        .while_hovered(|s| s.mt(px(-2.)).bg(shared::SURFACE_HI).shadow(vec![lifted()]))
        .while_pressed(|s| s.opacity(0.85).mt(px(0.)))
        .child(
            div()
                .text_sm()
                .font_weight(wgpui::FontWeight::SEMIBOLD)
                .text_color(accent)
                .child(title),
        )
        .child(div().text_xs().text_color(shared::MUTED).child(body))
        .child(
            div()
                .text_xs()
                .text_color(Hsla { a: 0.7, ..accent })
                .child(format!("see: {} →", page_name(target))),
        )
}

fn lifted() -> wgpui::BoxShadow {
    wgpui::BoxShadow {
        color: Hsla {
            h: 0.62,
            s: 0.5,
            l: 0.02,
            a: 0.7,
        },
        offset: point(px(0.), px(10.)),
        blur_radius: px(26.),
        spread_radius: px(0.),
    }
}

fn page_name(target: usize) -> &'static str {
    crate::pages::PAGES
        .get(target)
        .map(|(t, _)| *t)
        .unwrap_or("Overview")
}
