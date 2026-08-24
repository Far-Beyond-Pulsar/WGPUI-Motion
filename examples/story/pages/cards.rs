//! Card interactions: hover lift with layered glow, expandable card,
//! selectable grid.

use crate::{Story, shared};
use wgpui::{AnyElement, Hsla, IntoElement, ParentElement, Styled, div, point, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct CardsState {
    expanded: bool,
    selected: [bool; 6],
}

const BASE_SHADOW: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla {
        h: 0.62,
        s: 0.5,
        l: 0.02,
        a: 0.55,
    },
    offset: point(px(0.), px(6.)),
    blur_radius: px(16.),
    spread_radius: px(0.),
};

const GLOW_OFF: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla {
        h: 0.56,
        s: 0.72,
        l: 0.60,
        a: 0.0,
    },
    offset: point(px(0.), px(0.)),
    blur_radius: px(0.),
    spread_radius: px(0.),
};

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.cards;
    let expanded = st.expanded;
    let selected = st.selected;

    let toggle_expand = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.cards.expanded = !this.pages.cards.expanded;
        cx.notify();
    });

    let lift_card = shared::section(
        "Hover lift",
        "The glow blooms on box_shadow[1] while the card lifts — two shadows animating.",
        div()
            .w_full()
            .rounded_lg()
            .bg(shared::SURFACE_HI)
            .p_4()
            .flex()
            .items_center()
            .gap_3()
            .shadow(vec![BASE_SHADOW, GLOW_OFF])
            .cursor_pointer()
            .motion("story-lift-card")
            .transition(Transition::token(MotionToken::SpatialNormal))
            .while_hovered(|s| {
                s.mt(px(-3.)).shadow(vec![
                    BASE_SHADOW,
                    wgpui::BoxShadow {
                        color: Hsla {
                            a: 0.35,
                            ..GLOW_OFF.color
                        },
                        offset: point(px(0.), px(4.)),
                        blur_radius: px(26.),
                        spread_radius: px(2.),
                    },
                ])
            })
            .child(
                div()
                    .w(px(36.))
                    .h(px(36.))
                    .rounded_full()
                    .bg(shared::ACCENT.opacity(0.25))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(shared::ACCENT)
                    .text_sm()
                    .font_weight(wgpui::FontWeight::BOLD)
                    .child("N"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(wgpui::FontWeight::SEMIBOLD)
                            .child("Nebula renderer"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(shared::MUTED)
                            .child("hover me — lift + layered glow"),
                    ),
            ),
    );

    let expandable = shared::section(
        "Expandable",
        "Height, radii and detail-row stagger all retarget together.",
        div()
            .id("story-expand-card")
            .w_full()
            .rounded_lg()
            .bg(shared::SURFACE_HI)
            .overflow_hidden()
            .cursor_pointer()
            .on_click(toggle_expand)
            .motion("story-expand-card")
            .transition(Transition::token(MotionToken::SpatialNormal))
            .variant_when(expanded, |s| s.h(px(180.)))
            .variant_when(!expanded, |s| s.h(px(52.)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(52.))
                    .px_4()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(wgpui::FontWeight::SEMIBOLD)
                            .child("Session details"),
                    )
                    .child(div().ml_auto().text_xs().text_color(shared::MUTED).child(
                        if expanded {
                            "collapse ▲"
                        } else {
                            "expand ▼"
                        },
                    )),
            )
            .children(expanded.then(|| {
                div().px_4().pb_4().flex().flex_col().gap_2().children(
                    [
                        ("Device", "RTX 4090 · 24 GB"),
                        ("Driver", "571.42"),
                        ("Uptime", "3h 12m"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (k, v))| {
                        div()
                            .id(("exp-row", i as u64))
                            .flex()
                            .justify_between()
                            .rounded_md()
                            .bg(shared::SURFACE)
                            .px_3()
                            .py_2()
                            .motion(("exp-row-motion", i as u64))
                            .delay(presets::stagger(i, 60.ms()))
                            .timeline(presets::slide_up(240.ms()))
                            .duration(120.ms())
                            .child(div().text_xs().text_color(shared::MUTED).child(k))
                            .child(div().text_xs().child(v))
                    }),
                )
            })),
    );

    let grid_rows: Vec<AnyElement> = (0..6)
        .map(|i| {
            let on = selected[i];
            let pick = cx.listener(move |this: &mut Story, _, _, cx| {
                this.pages.cards.selected[i] = !this.pages.cards.selected[i];
                cx.notify();
            });
            div()
                .id(("sel-tile", i as u64))
                .w(px(120.))
                .h(px(52.))
                .rounded_md()
                .bg(if on {
                    shared::SURFACE_HI
                } else {
                    shared::SURFACE
                })
                .shadow(vec![if on {
                    wgpui::BoxShadow {
                        blur_radius: px(10.),
                        spread_radius: px(1.),
                        ..shared_ring_color()
                    }
                } else {
                    shared_ring_color()
                }])
                .cursor_pointer()
                .on_click(pick)
                .motion(("sel-tile-motion", i as u64))
                .transition(Transition::token(MotionToken::EffectsNormal))
                .curve(back_out())
                .duration(260.ms())
                .while_hovered(|s| s.opacity(0.85))
                .while_pressed(|s| s.opacity(0.7))
                .child(
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .text_color(if on { shared::TEXT } else { shared::MUTED })
                        .child(format!("Slot {}", i + 1)),
                )
                .into_any_element()
        })
        .collect();

    let grid = shared::section(
        "Multi-select",
        "Selection rings bloom from a zero-blur seed shadow.",
        div().flex().flex_wrap().gap_2().children(grid_rows),
    );

    div()
        .flex()
        .flex_col()
        .gap_4()
        .children(vec![
            lift_card.into_any_element(),
            expandable.into_any_element(),
            grid.into_any_element(),
        ])
        .into_any_element()
}

fn shared_ring_color() -> wgpui::BoxShadow {
    wgpui::BoxShadow {
        color: Hsla {
            h: 0.56,
            s: 0.72,
            l: 0.60,
            a: 0.6,
        },
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(0.),
    }
}
