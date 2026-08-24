//! Shared palette and layout helpers for the story demo.

use wgpui::{Hsla, IntoElement, ParentElement, Styled, div, point, prelude::*, px};
use wgpui_motion::prelude::*;

pub const BG: Hsla = Hsla {
    h: 0.62,
    s: 0.30,
    l: 0.06,
    a: 1.,
};
pub const RAIL: Hsla = Hsla {
    h: 0.62,
    s: 0.26,
    l: 0.09,
    a: 1.,
};
pub const SURFACE: Hsla = Hsla {
    h: 0.62,
    s: 0.26,
    l: 0.105,
    a: 1.,
};
pub const SURFACE_HI: Hsla = Hsla {
    h: 0.62,
    s: 0.28,
    l: 0.16,
    a: 1.,
};
pub const FIELD_BG: Hsla = Hsla {
    h: 0.62,
    s: 0.24,
    l: 0.085,
    a: 1.,
};
pub const ACCENT: Hsla = Hsla {
    h: 0.56,
    s: 0.72,
    l: 0.60,
    a: 1.,
};
pub const ACCENT_DIM: Hsla = Hsla {
    h: 0.56,
    s: 0.45,
    l: 0.22,
    a: 1.,
};
pub const OK: Hsla = Hsla {
    h: 0.36,
    s: 0.60,
    l: 0.52,
    a: 1.,
};
pub const WARN: Hsla = Hsla {
    h: 0.11,
    s: 0.85,
    l: 0.58,
    a: 1.,
};
pub const DANGER: Hsla = Hsla {
    h: 0.99,
    s: 0.65,
    l: 0.55,
    a: 1.,
};
pub const TEXT: Hsla = Hsla {
    h: 0.,
    s: 0.,
    l: 0.93,
    a: 1.,
};
pub const MUTED: Hsla = Hsla {
    h: 0.,
    s: 0.,
    l: 0.70,
    a: 0.55,
};

pub const CARD_SHADOW: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla {
        h: 0.62,
        s: 0.5,
        l: 0.02,
        a: 0.55,
    },
    offset: point(px(0.), px(6.)),
    blur_radius: px(18.),
    spread_radius: px(0.),
};

/// A titled section card used across every page.
pub fn section(
    title: &'static str,
    subtitle: &'static str,
    content: impl IntoElement,
) -> wgpui::Div {
    div()
        .rounded_lg()
        .bg(SURFACE)
        .shadow(vec![CARD_SHADOW])
        .p_5()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .child(
                    div()
                        .text_base()
                        .font_weight(wgpui::FontWeight::SEMIBOLD)
                        .child(title),
                )
                .child(div().text_xs().text_color(MUTED).child(subtitle)),
        )
        .child(content)
}

/// A bare framed region for demos that manage their own space (overlays,
/// scroll areas, stages).
pub fn stage(height: f32) -> wgpui::Div {
    div()
        .w_full()
        .h(px(height))
        .rounded_lg()
        .bg(FIELD_BG)
        .overflow_hidden()
        .relative()
}

/// A small pill label.
pub fn pill(text: impl Into<wgpui::SharedString>, color: Hsla) -> wgpui::Div {
    div()
        .px_2()
        .py_0p5()
        .rounded_full()
        .bg(color.opacity(0.25))
        .text_xs()
        .font_weight(wgpui::FontWeight::BOLD)
        .text_color(color)
        .child(text.into())
}

/// A generic clickable action chip. The id is reused for its motion wrapper
/// (nesting keeps the element-tree paths distinct).
pub fn chip(
    id: impl Into<wgpui::ElementId>,
    label: &'static str,
    active: bool,
    on_click: impl Fn(&wgpui::ClickEvent, &mut wgpui::Window, &mut wgpui::App) + 'static,
) -> impl IntoElement {
    let eid: wgpui::ElementId = id.into();
    div()
        .id(eid.clone())
        .px_3()
        .py_1p5()
        .rounded_md()
        .text_xs()
        .cursor_pointer()
        .on_click(on_click)
        .motion(eid)
        .duration(140.ms())
        .variant_when(active, |s| s.bg(ACCENT).text_color(BG))
        .variant_when(!active, |s| s.bg(SURFACE_HI).text_color(TEXT))
        .while_hovered(|s| s.opacity(0.85))
        .while_pressed(|s| s.opacity(0.7))
        .child(label)
}

/// Monospace-looking code block.
pub fn code_block(lines: &[&str]) -> wgpui::Div {
    div()
        .w_full()
        .rounded_md()
        .bg(Hsla { l: 0.03, ..BG })
        .border_1()
        .border_color(Hsla {
            l: 0.14,
            ..SURFACE_HI
        })
        .p_3()
        .flex()
        .flex_col()
        .gap_0p5()
        .children(lines.iter().enumerate().map(|(i, line)| {
            div()
                .id(("code", i as u64))
                .text_xs()
                .font_family("monospace")
                .text_color(if line.trim_start().starts_with("//") {
                    MUTED
                } else {
                    TEXT
                })
                .whitespace_nowrap()
                .child(line.to_string())
        }))
}
