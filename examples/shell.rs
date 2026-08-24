//! App-shell motion: collapsible sidebar, staggered list entrances and
//! error-shake feedback — the everyday patterns a real application needs.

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
const RAIL: Hsla = Hsla {
    h: 0.62,
    s: 0.26,
    l: 0.09,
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

const NAV_ITEMS: [&str; 6] = [
    "Overview",
    "Motion",
    "Effects",
    "Timelines",
    "Springs",
    "Settings",
];

struct Shell {
    sidebar_open: bool,
    save_failed: bool,
    selected: usize,
}

impl Default for Shell {
    fn default() -> Self {
        Self {
            sidebar_open: true,
            save_failed: false,
            selected: 0,
        }
    }
}

impl Render for Shell {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let open = self.sidebar_open;
        let failed = self.save_failed;
        let selected = self.selected;

        div()
            .id("root")
            .size_full()
            .flex()
            .bg(BG)
            .text_color(TEXT)
            .font_family(".SystemUIFont")
            .child(self.sidebar(open, selected, cx))
            .child(
                div()
                    .id("main")
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_4()
                    .overflow_hidden()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(wgpui::FontWeight::BOLD)
                            .child("Workspace"),
                    )
                    .child(
                        div().text_sm().text_color(MUTED).child(
                            "The sidebar animates its width; nav items staggered in on launch.",
                        ),
                    )
                    .child(self.save_row(failed, cx)),
            )
    }
}

impl Shell {
    fn sidebar(
        &self,
        open: bool,
        selected: usize,
        cx: &mut wgpui::Context<Self>,
    ) -> impl IntoElement {
        let items = NAV_ITEMS
            .into_iter()
            .enumerate()
            .map(|(i, label)| {
                let is_selected = i == selected;

                div()
                    .id(("nav", i))
                    .flex()
                    .items_center()
                    .h(px(34.))
                    .rounded_md()
                    .px_3()
                    .text_sm()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = i;
                        cx.notify();
                    }))
                    .motion(("nav-motion", i))
                    // Staggered entrance: each row slides up a beat later.
                    .delay(presets::stagger(i, 45.ms()))
                    .timeline(presets::slide_up(320.ms()))
                    .transition(Transition::spring(Spring::snappy()))
                    .base(|s| {
                        s.bg(Hsla {
                            a: 0.,
                            ..ACCENT_DIM
                        })
                    })
                    // Selection is a persistent accent wash; hover brightens
                    // on top of it.
                    .variant_when(is_selected, |s| s.bg(ACCENT_DIM))
                    .while_hovered(move |s| {
                        s.bg(Hsla {
                            l: if is_selected { 0.26 } else { 0.18 },
                            ..ACCENT_DIM
                        })
                    })
                    .variant_when(open, |s| s.w(px(200.)))
                    .variant_when(!open, |s| s.w(px(44.)))
                    .child(if open {
                        label.into_any_element()
                    } else {
                        label
                            .chars()
                            .next()
                            .unwrap_or('?')
                            .to_string()
                            .into_any_element()
                    })
            })
            .collect::<Vec<_>>();

        div()
            .id("sidebar")
            .h_full()
            .flex()
            .flex_col()
            .gap_1()
            .p_2()
            .bg(RAIL)
            .overflow_hidden()
            .motion("sidebar")
            .transition(Transition::new(260.ms()).curve(ease_in_out()))
            .variant_when(open, |s| s.w(px(216.)))
            .variant_when(!open, |s| s.w(px(56.)))
            .children(items)
            .child(
                div()
                    .id("sidebar-toggle")
                    .mt_auto()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(32.))
                    .rounded_md()
                    .bg(SURFACE)
                    .text_xs()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.sidebar_open = !this.sidebar_open;
                        cx.notify();
                    }))
                    .motion("toggle")
                    .duration(120.ms())
                    .while_hovered(|s| s.bg(ACCENT_DIM))
                    .child(if open { "< collapse" } else { "> expand" }),
            )
    }

    fn save_row(&self, failed: bool, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_4()
            .child(
                div()
                    .text_sm()
                    .text_color(if failed { DANGER } else { MUTED })
                    .motion("status")
                    .duration(180.ms())
                    .child(if failed {
                        "save failed — name already taken"
                    } else {
                        "everything up to date"
                    }),
            )
            .child(
                div()
                    .id("save")
                    .px_5()
                    .py_2()
                    .rounded_lg()
                    .bg(if failed { DANGER } else { ACCENT })
                    .text_color(BG)
                    .font_weight(wgpui::FontWeight::SEMIBOLD)
                    .text_sm()
                    .cursor_pointer()
                    .shadow(vec![wgpui::BoxShadow {
                        color: Hsla { a: 0.35, ..DANGER },
                        offset: point(px(0.), px(0.)),
                        blur_radius: px(14.),
                        spread_radius: px(0.),
                    }])
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.save_failed = !this.save_failed;
                        cx.notify();
                    }))
                    .motion("save-motion")
                    .transition(Transition::spring(Spring::snappy()))
                    .while_hovered(|s| {
                        s.shadow(vec![wgpui::BoxShadow {
                            color: Hsla { a: 0.35, ..DANGER },
                            offset: point(px(0.), px(0.)),
                            blur_radius: px(22.),
                            spread_radius: px(0.),
                        }])
                    })
                    .while_pressed(|s| s.opacity(0.8))
                    // Shake plays on mount (harmless) and replates on every
                    // false -> true edge of the condition.
                    .timeline(presets::shake(420.ms()))
                    .replay_timeline_when(failed)
                    .child("Save"),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(760.), px(480.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Shell::default()),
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
