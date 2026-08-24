//! Whole-palette theme morph, scoped to a demo frame.

use crate::{Story, shared};
use wgpui::{AnyElement, Hsla, IntoElement, ParentElement, Styled, div, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct ThemeState {
    light: bool,
    accent_hue: f32,
}

// Dark palette.
const DARK_BG: Hsla = Hsla {
    h: 0.62,
    s: 0.30,
    l: 0.06,
    a: 1.,
};
const DARK_SURFACE: Hsla = Hsla {
    h: 0.62,
    s: 0.26,
    l: 0.105,
    a: 1.,
};
const DARK_SURFACE_HI: Hsla = Hsla {
    h: 0.62,
    s: 0.28,
    l: 0.16,
    a: 1.,
};
const DARK_TEXT: Hsla = Hsla {
    h: 0.,
    s: 0.,
    l: 0.93,
    a: 1.,
};

// Light palette — warm so hue drift is visible.
const LIGHT_BG: Hsla = Hsla {
    h: 0.09,
    s: 0.35,
    l: 0.94,
    a: 1.,
};
const LIGHT_SURFACE: Hsla = Hsla {
    h: 0.10,
    s: 0.40,
    l: 0.88,
    a: 1.,
};
const LIGHT_SURFACE_HI: Hsla = Hsla {
    h: 0.11,
    s: 0.45,
    l: 0.82,
    a: 1.,
};
const LIGHT_TEXT: Hsla = Hsla {
    h: 0.08,
    s: 0.45,
    l: 0.16,
    a: 1.,
};

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.theme;
    let light = st.light;

    let toggle = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.theme.light = !this.pages.theme.light;
        cx.notify();
    });
    let spin = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.theme.accent_hue = (this.pages.theme.accent_hue + 0.14) % 1.0;
        cx.notify();
    });

    let (bg, surface, surface_hi, text) = if light {
        (LIGHT_BG, LIGHT_SURFACE, LIGHT_SURFACE_HI, LIGHT_TEXT)
    } else {
        (DARK_BG, DARK_SURFACE, DARK_SURFACE_HI, DARK_TEXT)
    };
    let muted = if light {
        Hsla {
            a: 0.75,
            ..Hsla {
                s: 0.25,
                l: 0.42,
                ..LIGHT_TEXT
            }
        }
    } else {
        shared::MUTED
    };
    let accent = Hsla {
        h: st.accent_hue,
        s: 0.72,
        l: if light { 0.45 } else { 0.60 },
        a: 1.,
    };

    // A self-contained mini window whose entire palette cross-fades.
    let frame = div()
        .id("theme-frame")
        .w_full()
        .h(px(300.))
        .rounded_lg()
        .overflow_hidden()
        .relative()
        .motion("theme-frame-motion")
        .transition(
            Transition::new(160.ms())
                .colors(Duration::from_millis(900))
                .text(Duration::from_millis(900)),
        )
        .bg(bg)
        .text_color(text)
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .child(
                    div()
                        .rounded_lg()
                        .bg(surface)
                        .px_6()
                        .py_4()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_1p5()
                        .motion("theme-card")
                        .duration(140.ms())
                        .while_hovered(move |s| s.bg(surface_hi))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(wgpui::FontWeight::SEMIBOLD)
                                .child("Every surface tweens"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("hue wraps the shortest arc"),
                        ),
                )
                .child(div().w(px(180.)).h(px(10.)).rounded_full().bg(accent))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .children([0., 0.2, 0.45, 0.7].map(|off| {
                            div()
                                .w(px(26.))
                                .h(px(26.))
                                .rounded_full()
                                .bg(Hsla {
                                    h: (st.accent_hue + off) % 1.0,
                                    ..accent
                                })
                                .motion(("swatch", (off * 100.) as u64))
                                .duration(700.ms())
                        })),
                ),
        );

    let body = div()
        .flex()
        .flex_col()
        .gap_3()
        .child(frame)
        .child(
            div()
                .flex()
                .gap_2()
                .child(shared::chip(
                    "theme-toggle",
                    if light { "go dark" } else { "go light" },
                    light,
                    toggle,
                ))
                .child(shared::chip("theme-spin", "spin accent ↻", false, spin)),
        )
        .child(shared::code_block(&[
            "// The palette is just data; motion falls out of the diff.",
            "(bg, surface, text) = if light {",
            "    (LIGHT_BG, LIGHT_SURFACE, LIGHT_TEXT)",
            "} else {",
            "    (DARK_BG, DARK_SURFACE, DARK_TEXT)",
            "};",
            "",
            "// root.transition(Transition::new(160.ms()).colors(900.ms()))",
        ]));

    shared::section(
        "Theme",
        "One boolean flips the whole interface — implicitly.",
        body,
    )
    .into_any_element()
}
