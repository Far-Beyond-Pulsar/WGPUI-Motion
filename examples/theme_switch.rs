//! Whole-palette theming: one boolean flips every color on screen and the
//! implicit pipeline cross-fades the entire interface — hues wrapping the
//! shortest arc, surfaces easing between lightness levels, all with zero
//! animation code.
//!
//! The accent hue cycles freely; watch it always take the shortest path
//! around the wheel.

use wgpui::{
    App, Application, Bounds, Hsla, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use wgpui_motion::prelude::*;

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
const DARK_MUTED: Hsla = Hsla {
    h: 0.,
    s: 0.,
    l: 0.70,
    a: 0.55,
};

// Light palette — deliberately warm so the hue drift is visible.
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
const LIGHT_MUTED: Hsla = Hsla {
    h: 0.08,
    s: 0.25,
    l: 0.42,
    a: 0.75,
};

struct ThemeSwitch {
    light: bool,
    /// Accent hue in turns (0..1); each click advances it by 0.14 around
    /// the wheel so retargets wrap through zero.
    accent_hue: f32,
    clicks: u32,
}

impl Default for ThemeSwitch {
    fn default() -> Self {
        Self {
            light: false,
            accent_hue: 0.56,
            clicks: 0,
        }
    }
}

impl Render for ThemeSwitch {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let light = self.light;

        // Palette selection is just data; motion falls out of the diff.
        let (bg, surface, surface_hi, text, muted) = if light {
            (
                LIGHT_BG,
                LIGHT_SURFACE,
                LIGHT_SURFACE_HI,
                LIGHT_TEXT,
                LIGHT_MUTED,
            )
        } else {
            (
                DARK_BG,
                DARK_SURFACE,
                DARK_SURFACE_HI,
                DARK_TEXT,
                DARK_MUTED,
            )
        };

        let accent = Hsla {
            h: self.accent_hue,
            s: 0.72,
            l: if light { 0.45 } else { 0.60 },
            a: 1.,
        };
        let accent_dim = Hsla {
            l: if light { 0.80 } else { 0.22 },
            ..accent
        };

        div()
            .id("root")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .bg(bg)
            .text_color(text)
            .font_family(".SystemUIFont")
            // The root carries the slowest color timing: everything below
            // inherits the vibe of one long cross-fade.
            .motion("root-motion")
            .transition(
                Transition::new(160.ms())
                    .colors(wgpui_duration(900))
                    .text(wgpui_duration(900)),
            )
            .child(
                div()
                    .w(px(460.))
                    .flex()
                    .flex_col()
                    .gap_5()
                    .child(
                        div()
                            .rounded_lg()
                            .bg(surface)
                            .p_5()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .motion("panel-motion")
                            .transition(
                                Transition::new(140.ms())
                                    .colors(wgpui_duration(700))
                                    .effects(Spring::snappy()),
                            )
                            .while_hovered(move |s| s.bg(surface_hi))
                            .child(
                                div()
                                    .text_xl()
                                    .font_weight(wgpui::FontWeight::BOLD)
                                    .child("Theme playground"),
                            )
                            .child(div().text_sm().text_color(muted).child(
                                "Flip the theme or spin the accent — every surface tweens.",
                            )),
                    )
                    .child(self.swatch_row(surface, accent))
                    .child(self.controls(cx, accent, accent_dim)),
            )
    }
}

fn wgpui_duration(ms: u64) -> std::time::Duration {
    std::time::Duration::from_millis(ms)
}

impl ThemeSwitch {
    fn swatch_row(&self, surface: Hsla, accent: Hsla) -> impl IntoElement {
        let swatches: [(&'static str, Hsla); 5] = [
            ("bg", surface),
            ("accent", accent),
            ("accent·a", Hsla { a: 0.35, ..accent }),
            (
                "accent+120°",
                Hsla {
                    h: (self.accent_hue + 1.0 / 3.0) % 1.0,
                    ..accent
                },
            ),
            (
                "accent−90°",
                Hsla {
                    h: (self.accent_hue - 0.25).rem_euclid(1.0),
                    ..accent
                },
            ),
        ];

        div()
            .w(px(460.))
            .flex()
            .gap_2()
            .children(
                swatches
                    .into_iter()
                    .enumerate()
                    .map(move |(i, (label, color))| {
                        div()
                            .id(("swatch", i as u64))
                            .flex_1()
                            .h(px(64.))
                            .rounded_md()
                            .bg(color)
                            .overflow_hidden()
                            .relative()
                            .motion(("swatch-motion", i as u64))
                            .transition(Transition::new(120.ms()).colors(wgpui_duration(800)))
                            .while_hovered(|s| s.mt(px(-2.)))
                            .child(
                                div()
                                    .absolute()
                                    .bottom_1()
                                    .left_2()
                                    .text_xs()
                                    .text_color(Hsla {
                                        h: 0.,
                                        l: 0.97,
                                        s: 0.,
                                        a: 0.9,
                                    })
                                    .child(label),
                            )
                    }),
            )
    }

    fn controls(
        &self,
        cx: &mut wgpui::Context<Self>,
        accent: Hsla,
        accent_dim: Hsla,
    ) -> impl IntoElement {
        let light = self.light;

        div()
            .flex()
            .gap_2()
            .child(
                div()
                    .id("theme-toggle")
                    .px_5()
                    .py_2()
                    .rounded_lg()
                    .bg(accent)
                    .text_color(if light { LIGHT_BG } else { DARK_BG })
                    .text_sm()
                    .font_weight(wgpui::FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.light = !this.light;
                        this.clicks += 1;
                        cx.notify();
                    }))
                    .motion("theme-toggle-motion")
                    .transition(Transition::token(MotionToken::EffectsNormal))
                    .while_hovered(|s| s.opacity(0.9))
                    .while_pressed(|s| s.opacity(0.75).mt(px(1.)))
                    .child(if light { "◐ Go dark" } else { "◑ Go light" }),
            )
            .child(
                div()
                    .id("hue-spin")
                    .px_5()
                    .py_2()
                    .rounded_lg()
                    .bg(accent_dim)
                    .text_sm()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.accent_hue = (this.accent_hue + 0.14) % 1.0;
                        this.clicks += 1;
                        cx.notify();
                    }))
                    .motion("hue-spin-motion")
                    .transition(Transition::token(MotionToken::EffectsNormal))
                    .while_hovered(|s| s.opacity(0.85))
                    .while_pressed(|s| s.opacity(0.7))
                    .child("spin accent ↻"),
            )
            .child(
                div()
                    .py_2()
                    .text_xs()
                    .text_color(Hsla {
                        l: 0.55,
                        s: 0.,
                        ..LIGHT_MUTED
                    })
                    .child(format!("{} retargets", self.clicks)),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(600.), px(480.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| ThemeSwitch::default()),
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
