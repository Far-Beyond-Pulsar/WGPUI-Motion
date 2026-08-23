//! Card interactions: hover lift with layered glow, an expandable card that
//! grows to reveal details, and a selectable grid where the selection ring
//! blooms from a second shadow.

use wgpui::{
    App, Application, Bounds, Hsla, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, point, prelude::*, px, size,
};
use wgpui_motion::prelude::*;

const BG: Hsla = Hsla {
    h: 0.62,
    s: 0.30,
    l: 0.06,
    a: 1.,
};
const SURFACE: Hsla = Hsla {
    h: 0.62,
    s: 0.26,
    l: 0.105,
    a: 1.,
};
const SURFACE_HI: Hsla = Hsla {
    h: 0.62,
    s: 0.28,
    l: 0.16,
    a: 1.,
};
const ACCENT: Hsla = Hsla {
    h: 0.56,
    s: 0.72,
    l: 0.60,
    a: 1.,
};
const TEXT: Hsla = Hsla {
    h: 0.,
    s: 0.,
    l: 0.93,
    a: 1.,
};
const MUTED: Hsla = Hsla {
    h: 0.,
    s: 0.,
    l: 0.70,
    a: 0.55,
};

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
    color: Hsla { a: 0.0, ..ACCENT },
    offset: point(px(0.), px(0.)),
    blur_radius: px(0.),
    spread_radius: px(0.),
};

const GLOW_ON: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla { a: 0.35, ..ACCENT },
    offset: point(px(0.), px(4.)),
    blur_radius: px(26.),
    spread_radius: px(2.),
};

const RING_OFF: wgpui::BoxShadow = wgpui::BoxShadow {
    color: ACCENT,
    offset: point(px(0.), px(0.)),
    blur_radius: px(0.),
    spread_radius: px(0.),
};

struct Cards {
    expanded: bool,
    selected: [bool; 6],
}

impl Default for Cards {
    fn default() -> Self {
        Self {
            expanded: false,
            selected: {
                let mut s = [false; 6];
                s[1] = true;
                s
            },
        }
    }
}

impl Render for Cards {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .id("root")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .bg(BG)
            .text_color(TEXT)
            .font_family(".SystemUIFont")
            .child(self.lift_card())
            .child(self.expandable_card(cx))
            .child(self.selectable_grid(cx))
    }
}

impl Cards {
    // --------------------------------------------------------- hover lift

    fn lift_card(&self) -> impl IntoElement {
        div()
            .id("lift")
            .w(px(420.))
            .rounded_lg()
            .bg(SURFACE)
            .p_5()
            .flex()
            .items_center()
            .gap_4()
            .shadow(vec![BASE_SHADOW, GLOW_OFF])
            .motion("lift-motion")
            .transition(Transition::token(MotionToken::SpatialNormal))
            .while_hovered(|s| s.mt(px(-4.)).shadow(vec![BASE_SHADOW, GLOW_ON]))
            .child(
                div()
                    .w(px(40.))
                    .h(px(40.))
                    .rounded_full()
                    .bg(ACCENT.opacity(0.25))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(ACCENT)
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
                            .text_color(MUTED)
                            .child("Hover me — the card lifts and its glow blooms on shadow[1]."),
                    ),
            )
    }

    // ------------------------------------------------------ expandable

    /// Height, opacity and radii all retarget together when toggled. Detail
    /// rows stagger in via their own delays.
    fn expandable_card(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let expanded = self.expanded;

        div()
            .id("expand")
            .w(px(420.))
            .rounded_lg()
            .bg(SURFACE)
            .overflow_hidden()
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.expanded = !this.expanded;
                cx.notify();
            }))
            .motion("expand-motion")
            .transition(Transition::token(MotionToken::SpatialNormal))
            .variant_when(expanded, |s| s.h(px(196.)).rounded_lg())
            .variant_when(!expanded, |s| s.h(px(64.)).rounded_lg())
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(64.))
                    .px_5()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(wgpui::FontWeight::SEMIBOLD)
                            .child("Session details"),
                    )
                    .child(
                        div()
                            .ml_auto()
                            .text_xs()
                            .text_color(MUTED)
                            .child(if expanded {
                                "collapse ▲"
                            } else {
                                "expand ▼"
                            }),
                    ),
            )
            .children(expanded.then(|| {
                div()
                    .px_5()
                    .pb_5()
                    .pt_1()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(
                        [
                            ("Device", "RTX 4090 · 24 GB"),
                            ("Driver", "571.42"),
                            ("Uptime", "3h 12m"),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(i, (k, v))| {
                            div()
                                .id(("detail", i))
                                .flex()
                                .justify_between()
                                .rounded_md()
                                .bg(SURFACE_HI)
                                .px_3()
                                .py_2()
                                .motion(("detail-motion", i))
                                .delay(presets::stagger(i, 60.ms()))
                                .timeline(presets::slide_up(240.ms()))
                                .duration(120.ms())
                                .child(div().text_xs().text_color(MUTED).child(k))
                                .child(div().text_xs().child(v))
                        }),
                    )
            }))
    }

    // ---------------------------------------------------- selectable grid

    fn selectable_grid(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .w(px(420.))
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_sm().text_color(MUTED).child("Multi-select"))
            .child(div().flex().flex_wrap().gap_2().children((0..6).map(|i| {
                let selected = self.selected[i];
                let ring_on = wgpui::BoxShadow {
                    blur_radius: px(10.),
                    spread_radius: px(1.),
                    ..RING_OFF
                };

                div()
                    .id(("tile", i))
                    .w(px(128.))
                    .h(px(56.))
                    .rounded_md()
                    .bg(if selected { SURFACE_HI } else { SURFACE })
                    .shadow(vec![if selected { ring_on } else { RING_OFF }])
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected[i] = !this.selected[i];
                        cx.notify();
                    }))
                    .motion(("tile-motion", i))
                    .transition(Transition::token(MotionToken::EffectsNormal))
                    .curve(back_out())
                    .duration(260.ms())
                    .while_hovered(|s| s.opacity(0.85))
                    .while_pressed(|s| s.opacity(0.7))
                    .variant_when(selected, |s| s.text_color(TEXT))
                    .child(
                        div()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(if selected { TEXT } else { MUTED })
                            .child(format!("Slot {}", i + 1)),
                    )
            })))
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(560.), px(680.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Cards::default()),
        )
        .expect("failed to open window");

        cx.activate(true);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
    });
}
