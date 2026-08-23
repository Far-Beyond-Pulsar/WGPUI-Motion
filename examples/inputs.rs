//! Form micro-interactions.
//!
//! - Focus ring blooms from a **second box-shadow that never existed in the
//!   base style** — the engine materializes it as a transparent seed and
//!   springs it to life (multi-shadow addressing).
//! - The label floats up and shrinks when focused/filled (font-size +
//!   margin animate together on the Text channel).
//! - Invalid submits fire a one-shot shake; valid ones morph the button into
//!   its success state and revert automatically.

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
const FIELD_BG: Hsla = Hsla {
    h: 0.62,
    s: 0.24,
    l: 0.085,
    a: 1.,
};
const FIELD_BG_FOCUS: Hsla = Hsla {
    h: 0.62,
    s: 0.24,
    l: 0.115,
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

const CRISP_SHADOW: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla {
        h: 0.62,
        s: 0.5,
        l: 0.02,
        a: 0.45,
    },
    offset: point(px(0.), px(2.)),
    blur_radius: px(6.),
    spread_radius: px(0.),
};

/// The focus ring lives in `box_shadow[1]`: fully invisible at rest, bloomed
/// while focused. Because the engine decomposes *every* shadow, switching
/// between these two lists animates only the ring's fields.
const RING_OFF: wgpui::BoxShadow = wgpui::BoxShadow {
    color: ACCENT,
    offset: point(px(0.), px(0.)),
    blur_radius: px(0.),
    spread_radius: px(0.),
};

const RING_ON: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla { a: 0.45, ..ACCENT },
    offset: point(px(0.), px(0.)),
    blur_radius: px(14.),
    spread_radius: px(1.),
};

#[derive(Clone, Copy, PartialEq)]
enum Submit {
    Idle,
    Success,
}

struct Inputs {
    focused: bool,
    filled: bool,
    /// One-shot flag driving the error shake (consumed by render).
    error_pending: bool,
    submit: Submit,
    strength: usize,
}

impl Default for Inputs {
    fn default() -> Self {
        Self {
            focused: false,
            filled: false,
            error_pending: false,
            submit: Submit::Idle,
            strength: 0,
        }
    }
}

impl Render for Inputs {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let focused = self.focused;
        let filled = self.filled;
        let error = self.error_pending;

        // Consume the one-shot error flag: this frame samples `true` (fires
        // the shake), the next samples `false`, arming the next replay.
        let mut fired_error = false;
        if self.error_pending {
            self.error_pending = false;
            fired_error = true;
        }
        let _ = fired_error;

        let card = div()
            .w(px(420.))
            .flex()
            .flex_col()
            .gap_5()
            .child(self.header())
            // The name field: focus ring, floating label, error shake.
            .child(self.name_field(focused, filled, error, cx))
            // Autofill / clear drive the floating label without a real IME.
            .child(self.fill_row(cx))
            // Strength meter driven by a generator button.
            .child(self.strength_row(cx))
            .child(self.submit_button(cx));

        div()
            .id("root")
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(BG)
            .text_color(TEXT)
            .font_family(".SystemUIFont")
            .child(card)
    }
}

impl Inputs {
    fn header(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xl()
                    .font_weight(wgpui::FontWeight::BOLD)
                    .child("Micro-interactions"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(MUTED)
                    .child("Click the field to focus. Try submitting empty, then fill it."),
            )
    }

    fn name_field(
        &self,
        focused: bool,
        filled: bool,
        error: bool,
        cx: &mut wgpui::Context<Self>,
    ) -> impl IntoElement {
        let floating = focused || filled;

        // The input shell carries two shadows: [0] crisp, [1] focus ring that
        // grows from nothing (transparent seed) when focused.
        div()
            .id("field")
            .w_full()
            .h(px(52.))
            .rounded_md()
            .bg(FIELD_BG)
            .shadow(vec![CRISP_SHADOW])
            .cursor_text()
            .on_click(cx.listener(|this, _, _, cx| {
                this.focused = !this.focused;
                cx.notify();
            }))
            .motion("field-motion")
            .transition(Transition::token(MotionToken::EffectsNormal))
            .variant_when(focused, |s| {
                s.bg(FIELD_BG_FOCUS).shadow(vec![CRISP_SHADOW, RING_ON])
            })
            // Brief red wash on a failed submit; it tweens back out.
            .variant_when(error, |s| s.bg(DANGER.opacity(0.18)))
            .variant_when(!focused, |s| s.shadow(vec![CRISP_SHADOW, RING_OFF]))
            .timeline(shake_x())
            .replay_timeline_when(error)
            .child(
                // Floating label: shrinks and rises when active.
                div()
                    .id("label")
                    .pl_3()
                    .motion("label-motion")
                    .transition(Transition::token(MotionToken::EffectsFast))
                    .variant_when(!floating, |s| s.text_size(px(14.)).mt(px(15.)))
                    .variant_when(floating, |s| s.text_size(px(10.)).mt(px(6.)))
                    .text_color(if floating { ACCENT } else { MUTED })
                    .child("PROJECT NAME"),
            )
            .child(
                // Value row: typed text or placeholder plus a blinking caret.
                div()
                    .id("value-row")
                    .pl_3()
                    .mt(px(-16.))
                    .flex()
                    .items_center()
                    .h(px(20.))
                    .child(if filled {
                        div().text_sm().text_color(TEXT).child("nebula-renderer")
                    } else {
                        div().text_sm().text_color(MUTED).child("")
                    })
                    .children(focused.then(|| {
                        div()
                            .id("caret")
                            .w(px(2.))
                            .h(px(14.))
                            .ml(px(1.))
                            .bg(ACCENT)
                            .motion("caret-motion")
                            .timeline(presets::pulse(0.1, 1., Duration::from_millis(900)).looping())
                    })),
            )
    }

    fn fill_row(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .justify_end()
            .gap_2()
            .child(
                div()
                    .id("autofill")
                    .px_3()
                    .py_1p5()
                    .rounded_sm()
                    .bg(SURFACE_HI)
                    .text_xs()
                    .text_color(MUTED)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.filled = true;
                        cx.notify();
                    }))
                    .motion("autofill-motion")
                    .duration(120.ms())
                    .while_hovered(|s| s.text_color(TEXT).bg(ACCENT_DIM))
                    .child("autofill"),
            )
            .child(
                div()
                    .id("clear")
                    .px_3()
                    .py_1p5()
                    .rounded_sm()
                    .bg(SURFACE_HI)
                    .text_xs()
                    .text_color(MUTED)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.filled = false;
                        this.submit = Submit::Idle;
                        cx.notify();
                    }))
                    .motion("clear-motion")
                    .duration(120.ms())
                    .while_hovered(|s| s.text_color(TEXT).bg(ACCENT_DIM))
                    .child("clear"),
            )
    }

    fn strength_row(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let strength = self.strength;
        let hue = 0.36 - strength as f32 * 0.08; // green → red as demand rises
        let seg_color = Hsla {
            h: hue,
            s: 0.65,
            l: 0.52,
            a: 1.,
        };

        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .id("generate")
                    .px_3()
                    .py_1p5()
                    .rounded_sm()
                    .bg(SURFACE_HI)
                    .text_xs()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.strength = (this.strength + 1) % 5;
                        cx.notify();
                    }))
                    .motion("generate-motion")
                    .transition(Transition::token(MotionToken::EffectsFast))
                    .while_hovered(|s| s.bg(ACCENT_DIM))
                    .child("Cycle load"),
            )
            .child(div().flex_1().flex().gap_1().children((0..4).map(move |i| {
                div()
                    .id(("seg", i))
                    .h(px(6.))
                    .flex_1()
                    .rounded_full()
                    .bg(FIELD_BG)
                    .overflow_hidden()
                    .motion(("seg-motion", i))
                    .transition(Transition::token(MotionToken::EffectsNormal))
                    .curve(back_out())
                    .variant_when(i < strength, move |s| s.bg(seg_color))
                    .child(div())
            })))
            .child(
                div()
                    .w(px(56.))
                    .text_xs()
                    .text_color(MUTED)
                    .motion("strength-label")
                    .duration(150.ms())
                    .child(match strength {
                        0 => "idle",
                        1 => "light",
                        2 => "fair",
                        3 => "heavy",
                        _ => "peak",
                    }),
            )
    }

    fn submit_button(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let ok = self.submit == Submit::Success;

        div()
            .id("submit")
            .w_full()
            .py_2p5()
            .rounded_md()
            .bg(if ok { SUCCESS } else { ACCENT })
            .text_color(SURFACE)
            .text_sm()
            .font_weight(wgpui::FontWeight::SEMIBOLD)
            .text_center()
            .cursor_pointer()
            .on_click(cx.listener(|this, _, window, cx| this.attempt_submit(window, cx)))
            .motion("submit-motion")
            .transition(Transition::token(MotionToken::EffectsNormal))
            .while_hovered(|s| s.opacity(0.9))
            .while_pressed(|s| s.opacity(0.75))
            .child(if ok { "✓ Submitted" } else { "Submit" })
    }

    fn attempt_submit(&mut self, _window: &mut wgpui::Window, cx: &mut wgpui::Context<Self>) {
        if !self.filled {
            self.error_pending = true;
            cx.notify();
            return;
        }
        if self.submit != Submit::Success {
            self.submit = Submit::Success;
            cx.notify();
            // Revert after a beat so the morph can be replayed.
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1800))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.submit = Submit::Idle;
                    this.filled = false;
                    cx.notify();
                });
            })
            .detach();
        }
    }
}

fn shake_x() -> Timeline {
    let offsets = [0., -7., 7., -4., 2., 0.];
    let marks = [0., 0.2, 0.4, 0.6, 0.8, 1.];
    let mut tl = Timeline::new(Duration::from_millis(360)).curve(linear());
    for (at, dx) in marks.into_iter().zip(offsets) {
        tl = tl.key(at, Params::new().margin_left(dx));
    }
    tl
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(560.), px(520.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Inputs::default()),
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
