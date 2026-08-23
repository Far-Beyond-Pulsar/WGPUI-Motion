//! wgpui-motion feature gallery.
//!
//! Demonstrates the core mental models of the library:
//! 1. Implicit CSS-style transitions — style changes tween automatically
//! 2. Spring physics on gestures (`while_hovered`, `while_pressed`)
//! 3. Per-channel timing (fast layout, slow colors)
//! 4. The easing curve zoo

use std::time::Duration;

use wgpui::{
    App, Application, Bounds, BoxShadow, Hsla, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, point, prelude::*, px, relative, size,
};
use wgpui_motion::prelude::*;

// ------------------------------------------------------------------ palette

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
const ACCENT_DIM: Hsla = Hsla {
    h: 0.56,
    s: 0.45,
    l: 0.22,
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

const CARD_SHADOW: BoxShadow = BoxShadow {
    color: Hsla {
        h: 0.62,
        s: 0.5,
        l: 0.02,
        a: 0.6,
    },
    offset: point(px(0.), px(6.)),
    blur_radius: px(18.),
    spread_radius: px(0.),
};

struct Gallery {
    panel_open: bool,
    chips_expanded: bool,
    demo_started: bool,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            panel_open: true,
            chips_expanded: false,
            demo_started: false,
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        // Self-driving demo mode: WGPUI_MOTION_AUTO_DEMO=1 toggles the easing
        // strip automatically so the tween pipeline can be observed (and
        // probed via WGPUI_MOTION_DEBUG) without user input.
        if std::env::var("WGPUI_MOTION_AUTO_DEMO").is_ok() && !self.demo_started {
            self.demo_started = true;
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(1400))
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.chips_expanded = !this.chips_expanded;
                        cx.notify();
                    });
                }
            })
            .detach();
        }

        let open = self.panel_open;
        let expanded = self.chips_expanded;

        div()
            .id("root")
            .size_full()
            .bg(BG)
            .text_color(TEXT)
            .font_family(".SystemUIFont")
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .p_8()
                    .max_w(px(720.))
                    .child(self.header())
                    .child(self.implicit_panel(open, cx))
                    .child(self.spring_buttons())
                    .child(self.channel_timing())
                    .child(self.easing_strip(expanded, cx)),
            )
    }
}

impl Gallery {
    fn header(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xl()
                    .font_weight(wgpui::FontWeight::BOLD)
                    .child("wgpui-motion"),
            )
            .child(
                div().text_sm().text_color(MUTED).child(
                    "Implicit transitions, springs, channels and curves — zero animation code.",
                ),
            )
    }

    // 1. Implicit transitions: only styles change between renders; the motion
    //    wrapper diffs them and tweens every affected scalar.
    fn implicit_panel(&self, open: bool, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        section(
            "1 · Implicit transitions",
            "The button only flips model state; every style below tweens on its own.",
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .id("toggle")
                        .w(px(140.))
                        .p_2()
                        .rounded_md()
                        .bg(ACCENT_DIM)
                        .text_color(TEXT)
                        .text_center()
                        .text_sm()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.panel_open = !this.panel_open;
                            cx.notify();
                        }))
                        .motion("toggle")
                        .duration(160.ms())
                        .curve(ease_out())
                        .variant_when(!open, |s| s.bg(SURFACE_HI))
                        .child(if open { "Close panel" } else { "Open panel" }),
                )
                .child(
                    div()
                        .id("panel")
                        .h(px(84.))
                        .rounded_lg()
                        .flex()
                        .items_center()
                        .px_4()
                        .overflow_hidden()
                        .motion("panel")
                        // Geometry moves fast; background color drifts slowly.
                        .transition(Transition::new(320.ms()).colors(Duration::from_millis(700)))
                        .variant_when(open, |s| s.w(relative(1.)).bg(ACCENT_DIM).rounded(px(12.)))
                        .variant_when(!open, |s| {
                            s.w(relative(0.08)).bg(SURFACE_HI).rounded(px(24.))
                        })
                        .child(div().text_sm().whitespace_nowrap().child(if open {
                            "width · radius and background animate independently"
                        } else {
                            ""
                        })),
                ),
        )
    }

    // 2. Springs on gestures: hover lifts, press squashes, velocity carries
    //    through rapid interruptions.
    fn spring_buttons(&self) -> impl IntoElement {
        let presets = [
            ("gentle", Spring::gentle()),
            ("snappy", Spring::snappy()),
            ("bouncy", Spring::bouncy()),
            ("stiff", Spring::stiff()),
        ];

        let buttons = presets.into_iter().enumerate().map(|(i, (name, spring))| {
            div()
                .id(("spring-btn", i))
                .w(px(120.))
                .py_3()
                .mb(px(4.))
                .rounded_lg()
                .bg(SURFACE_HI)
                .text_color(TEXT)
                .text_center()
                .text_sm()
                .shadow(vec![CARD_SHADOW])
                .cursor_pointer()
                .on_click(|_, _, _| {})
                .motion(("spring-motion", i))
                .transition(Transition::spring(spring))
                .while_hovered(|s| s.mb(px(-2.)).bg(ACCENT_DIM))
                .while_pressed(|s| s.opacity(0.75).mt(px(2.)))
                .child(name)
        });

        section(
            "2 · Spring gestures",
            "Hover to lift, press to squash — four stiffness/damping presets.",
            div().flex().gap_3().children(buttons),
        )
    }

    // 3. Per-channel timing: geometry snaps quickly while hue drifts slowly.
    fn channel_timing(&self) -> impl IntoElement {
        section(
            "3 · Channel timing",
            "Hover — layout resolves in 140ms while the hue drift takes 900ms.",
            div()
                .id("chan-card")
                .w(px(360.))
                .rounded_xl()
                .p_5()
                .bg(SURFACE)
                .shadow(vec![CARD_SHADOW])
                .motion("chan")
                .transition(
                    Transition::new(140.ms())
                        .layout(Duration::from_millis(140))
                        .colors(Duration::from_millis(900)),
                )
                .while_hovered(|s| {
                    s.w(px(420.)).bg(Hsla {
                        h: 0.44,
                        ..SURFACE_HI
                    })
                })
                .child(
                    div()
                        .text_sm()
                        .text_color(MUTED)
                        .whitespace_nowrap()
                        .child("hover me"),
                ),
        )
    }

    // 4. Easing zoo: identical targets, different curves.
    fn easing_strip(&self, expanded: bool, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let curves: [(&str, Easing); 6] = [
            ("linear", linear()),
            ("ease-out", ease_out()),
            ("back", back_out()),
            ("elastic", elastic_out()),
            ("bounce", bounce_out()),
            ("expo", expo_out()),
        ];

        let chips = curves.into_iter().enumerate().map(|(i, (name, curve))| {
            div()
                .id(("chip", i))
                .w(px(64.))
                .h(px(30.))
                .rounded_md()
                .bg(ACCENT)
                .flex()
                .items_center()
                .px_2()
                .text_xs()
                .text_color(BG)
                .motion(("chip-motion", i))
                .duration(650.ms())
                .curve(curve)
                .variant_when(expanded, |s| s.w(px(200.)))
                .child(name)
        });

        section(
            "4 · Easing curves",
            "Same targets, six curves. Click to run.",
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .id("run-chips")
                        .w(px(120.))
                        .p_2()
                        .rounded_md()
                        .bg(ACCENT_DIM)
                        .text_center()
                        .text_sm()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.chips_expanded = !this.chips_expanded;
                            cx.notify();
                        }))
                        .motion("run-chips-motion")
                        .duration(150.ms())
                        .child(if expanded { "contract" } else { "expand" }),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap_2()
                        .children(chips),
                ),
        )
    }
}

fn section(
    title: &'static str,
    subtitle: &'static str,
    content: impl IntoElement,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_5()
        .rounded_xl()
        .bg(SURFACE)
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

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(780.), px(720.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Gallery::default()),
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
