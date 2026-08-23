//! Keyframe timelines: looping loaders, glow pulses, pop-in entrances and a
//! ping-pong breathing card — all built from `Timeline` + `Params`.

use std::time::Duration;

use wgpui::{
    App, Application, Bounds, BoxShadow, Hsla, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, hsla, point, prelude::*, px, size,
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
const ACCENT: Hsla = Hsla {
    h: 0.56,
    s: 0.72,
    l: 0.60,
    a: 1.,
};
const MAGENTA: Hsla = Hsla {
    h: 0.86,
    s: 0.65,
    l: 0.62,
    a: 1.,
};
const TEXT: Hsla = Hsla {
    h: 0.,
    s: 0.,
    l: 0.93,
    a: 1.,
};
const ACCENT_DIM: Hsla = Hsla {
    h: 0.56,
    s: 0.45,
    l: 0.22,
    a: 1.,
};
const MUTED: Hsla = Hsla {
    h: 0.,
    s: 0.,
    l: 0.70,
    a: 0.55,
};

#[derive(Default)]
struct Timelines {
    replay_pop: bool,
}

impl Render for Timelines {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let replay = self.replay_pop;
        let _ = Duration::from_millis(0);

        div()
            .id("root")
            .size_full()
            .bg(BG)
            .text_color(TEXT)
            .font_family(".SystemUIFont")
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_8()
                    .p_10()
                    .rounded_xl()
                    .bg(SURFACE)
                    .child(self.loader_row())
                    .child(self.glow_card())
                    .child(self.pop_card(replay, cx)),
            )
    }
}

impl Timelines {
    // Three dots chasing each other with staggered pulse loops.
    fn loader_row(&self) -> impl IntoElement {
        let dots = (0..3usize).map(|i| {
            div()
                .id(("dot", i))
                .size_3()
                .rounded_full()
                .bg(ACCENT)
                .motion(("dot-motion", i))
                .timeline(presets::pulse(0.25, 1.0, 900.ms()).looping())
                .delay(presets::stagger(i, 150.ms()))
        });

        section(
            "Looping pulse",
            "presets::pulse + stagger — the classic loading dots.",
            div().flex().gap_2().items_center().children(dots),
        )
    }

    // Glow requires a base shadow to exist so its color can be animated.
    fn glow_card(&self) -> impl IntoElement {
        section(
            "Glow ping-pong",
            "shadow color/blur breathe via alternate_looping.",
            div()
                .id("glow")
                .w(px(280.))
                .p_4()
                .rounded_xl()
                .bg(SURFACE)
                .border_1()
                .border_color(Hsla { a: 0.25, ..ACCENT })
                .shadow(vec![BoxShadow {
                    color: Hsla { a: 0.45, ..MAGENTA },
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(24.),
                    spread_radius: px(2.),
                }])
                .motion("glow")
                .timeline(
                    Timeline::new(Duration::from_millis(1600))
                        .curve(sine_in_out())
                        .alternate_looping()
                        .key(0.0, Params::new().shadow_color_alpha(0.15).shadow_blur(10.))
                        .key(1.0, Params::new().shadow_color_alpha(0.65).shadow_blur(36.)),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(MUTED)
                        .child("infinite alternate timeline"),
                ),
        )
    }

    // Click to re-run the entrance.
    fn pop_card(&self, replay: bool, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        section(
            "Pop-in replay",
            "Click to restart the entrance timeline on demand.",
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(
                    div()
                        .id("pop-target")
                        .px_5()
                        .py_3()
                        .rounded_lg()
                        .bg(ACCENT_DIM)
                        .text_sm()
                        // Enter overlays animate toward the *target* values;
                        // scalars the base never sets (opacity here) would be
                        // treated as removals, so state them explicitly.
                        .opacity(1.)
                        .motion("pop")
                        .enter(|s| s.opacity(0.).blur(6.))
                        .timeline(presets::pop_in(Duration::from_millis(500)))
                        .replay_timeline_when(replay)
                        .child("animated entrance"),
                )
                .child(
                    div()
                        .id("pop-btn")
                        .px_4()
                        .py_2()
                        .rounded_md()
                        .bg(SURFACE)
                        .text_xs()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.replay_pop = !this.replay_pop;
                            cx.notify();
                        }))
                        .motion("pop-btn-motion")
                        .duration(120.ms())
                        .while_hovered(|s| s.bg(hsla(0.62, 0.3, 0.2, 1.)))
                        .child("replay"),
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
        .child(
            div()
                .text_base()
                .font_weight(wgpui::FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(div().text_xs().text_color(MUTED).child(subtitle))
        .child(content)
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(520.), px(620.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Timelines::default()),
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
