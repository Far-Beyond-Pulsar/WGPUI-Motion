//! The button zoo: every common button idiom, each with its own motion
//! personality — spring presets for feedback, Expressive for the badge pop,
//! and a loading button whose label cross-fades into a spinner.

use std::time::Duration;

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
const DANGER: Hsla = Hsla {
    h: 0.99,
    s: 0.65,
    l: 0.55,
    a: 1.,
};
const SUCCESS: Hsla = Hsla {
    h: 0.36,
    s: 0.60,
    l: 0.48,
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

const SOFT_SHADOW: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla {
        h: 0.62,
        s: 0.5,
        l: 0.02,
        a: 0.5,
    },
    offset: point(px(0.), px(4.)),
    blur_radius: px(12.),
    spread_radius: px(0.),
};

struct Buttons {
    toggles: [bool; 4],
    /// Loading button state machine.
    loading: bool,
    done: bool,
}

impl Default for Buttons {
    fn default() -> Self {
        Self {
            toggles: [false, true, false, false],
            loading: false,
            done: false,
        }
    }
}

impl Render for Buttons {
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
            .child(
                div()
                    .w(px(520.))
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(self.header())
                    .child(self.variant_row())
                    .child(self.toggle_row(cx))
                    .child(self.icon_row(cx))
                    .child(self.loading_button(cx)),
            )
    }
}

impl Buttons {
    fn header(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xl()
                    .font_weight(wgpui::FontWeight::BOLD)
                    .child("Button zoo"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(MUTED)
                    .child("Same anatomy, different springs — feel is a parameter."),
            )
    }

    // ------------------------------------------------------- variants row

    fn variant_row(&self) -> impl IntoElement {
        let variants: [(&str, Hsla, Hsla); 4] = [
            ("Primary", ACCENT, BG),
            ("Success", SUCCESS, BG),
            ("Danger", DANGER, BG),
            ("Secondary", SURFACE_HI, TEXT),
        ];

        div()
            .flex()
            .gap_3()
            .children(
                variants
                    .into_iter()
                    .enumerate()
                    .map(|(i, (label, bg, fg))| {
                        div()
                            .id(("btn", i))
                            .px_5()
                            .py_2p5()
                            .rounded_lg()
                            .bg(bg)
                            .text_color(fg)
                            .text_sm()
                            .font_weight(wgpui::FontWeight::SEMIBOLD)
                            .shadow(vec![SOFT_SHADOW])
                            .cursor_pointer()
                            .on_click(|_, _, _| {})
                            .motion(("btn-motion", i))
                            // Each variant gets a slightly different press character.
                            .transition(Transition::spring(match i {
                                0 => Spring::snappy(),
                                1 => Spring::gentle(),
                                2 => Spring::stiff(),
                                _ => Spring::DEFAULT,
                            }))
                            .while_hovered(|s| {
                                s.mt(px(-2.)).mb(px(2.)).shadow(vec![lifted_shadow()])
                            })
                            .while_pressed(|s| s.mt(px(1.)).opacity(0.8).shadow(vec![SOFT_SHADOW]))
                            .child(label)
                    }),
            )
    }

    // -------------------------------------------------------- toggle chips

    fn toggle_row(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let labels = ["Ray tracing", "Bloom", "Motion blur", "VSync"];
        let toggles = self.toggles;

        div()
            .flex()
            .items_center()
            .gap_2()
            .children(labels.into_iter().enumerate().map(move |(i, label)| {
                let on = toggles[i];
                div()
                    .id(("chip", i))
                    .pl_3()
                    .pr_2()
                    .py_1p5()
                    .rounded_full()
                    .text_xs()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggles[i] = !this.toggles[i];
                        cx.notify();
                    }))
                    .motion(("chip-motion", i))
                    // Chips pop between states on the expressive spring.
                    .transition(Transition::token(MotionToken::Expressive))
                    .variant_when(on, |s| s.bg(ACCENT).text_color(BG))
                    .variant_when(!on, |s| s.bg(SURFACE).text_color(MUTED))
                    .while_hovered(|s| s.opacity(0.85))
                    .child(
                        div().flex().items_center().gap_1p5().child(label).child(
                            div()
                                .id(("knob", i))
                                .w(px(10.))
                                .h(px(10.))
                                .rounded_full()
                                .motion(("knob-motion", i as u64))
                                .duration(150.ms())
                                .curve(back_out())
                                .variant_when(on, |s| s.bg(BG).opacity(1.).ml(px(2.)))
                                .variant_when(!on, |s| {
                                    s.bg(MUTED.opacity(0.6)).opacity(0.7).ml(px(0.))
                                }),
                        ),
                    )
            }))
    }

    // ----------------------------------------------------------- icon row

    fn icon_row(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(div().text_sm().text_color(MUTED).child("square targets:"))
            .children(
                ["⌂", "⚙", "↺", "★"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, glyph)| {
                        div()
                            .id(("icon", i))
                            .w(px(38.))
                            .h(px(38.))
                            .rounded_md()
                            .bg(SURFACE)
                            .text_sm()
                            .text_color(TEXT)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, _| {
                                // Star toggles its own highlight via the gesture store
                                // of the next click; here we just pulse the window.
                                let _ = (this, window);
                            }))
                            .motion(("icon-motion", i))
                            .duration(120.ms())
                            .while_hovered(|s| s.bg(ACCENT_DIM_LOCAL).text_color(TEXT))
                            .while_pressed(|s| s.opacity(0.7))
                            .child(glyph)
                    }),
            )
    }

    // ------------------------------------------------------ loading state

    fn loading_button(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let loading = self.loading;
        let done = self.done;

        div()
            .id("load-btn")
            .w(px(220.))
            .py_2p5()
            .rounded_lg()
            .bg(if done {
                SUCCESS
            } else if loading {
                SURFACE_HI
            } else {
                ACCENT
            })
            .text_color(if done || !loading { BG } else { TEXT })
            .text_sm()
            .font_weight(wgpui::FontWeight::SEMIBOLD)
            .text_center()
            .overflow_hidden()
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                if this.loading || this.done {
                    return;
                }
                this.loading = true;
                cx.notify();
                let period = Duration::from_millis(1400);
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(period).await;
                    let _ = this.update(cx, |this, cx| {
                        this.loading = false;
                        this.done = true;
                        cx.notify();
                    });
                    cx.background_executor()
                        .timer(Duration::from_millis(1600))
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.done = false;
                        cx.notify();
                    });
                })
                .detach();
            }))
            .motion("load-btn-motion")
            .transition(
                Transition::new(200.ms())
                    .colors(Duration::from_millis(300))
                    .effects(Spring::snappy()),
            )
            .while_pressed(|s| s.opacity(0.85))
            .child(if loading {
                // Three chasing dots while busy.
                div()
                    .flex()
                    .justify_center()
                    .gap_1p5()
                    .children((0..3).map(|i| {
                        div()
                            .id(("busy-dot", i))
                            .w(px(6.))
                            .h(px(6.))
                            .rounded_full()
                            .bg(ACCENT)
                            .motion(("busy-dot-motion", i))
                            .delay(presets::stagger(i, Duration::from_millis(160)))
                            .timeline(
                                Timeline::new(Duration::from_millis(700))
                                    .curve(sine_in_out())
                                    .looping()
                                    .key(0.00, Params::new().opacity(0.25))
                                    .key(0.50, Params::new().opacity(1.))
                                    .key(1.00, Params::new().opacity(0.25)),
                            )
                    }))
            } else if done {
                div().child("✓ Done")
            } else {
                div().child("Run export")
            })
    }
}

fn lifted_shadow() -> wgpui::BoxShadow {
    wgpui::BoxShadow {
        color: Hsla {
            h: 0.62,
            s: 0.5,
            l: 0.02,
            a: 0.65,
        },
        offset: point(px(0.), px(10.)),
        blur_radius: px(24.),
        spread_radius: px(0.),
    }
}

const ACCENT_DIM_LOCAL: Hsla = Hsla {
    h: 0.56,
    s: 0.45,
    l: 0.22,
    a: 1.,
};

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(640.), px(560.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Buttons::default()),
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
