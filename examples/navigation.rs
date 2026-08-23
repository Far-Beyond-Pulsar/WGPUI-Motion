//! Navigation motion: a tab indicator that *chases* the selected tab on a
//! spring (margin-left is just another animatable scalar), a segmented
//! control with a sliding thumb, and breadcrumb fades.

use wgpui::{
    App, Application, Bounds, Hsla, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, size,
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

const TABS: [&str; 5] = ["Overview", "Scenes", "Materials", "Lighting", "Export"];
const TAB_W: f32 = 104.;
const CRUMBS: [&str; 4] = ["Workspace", "Nebula", "Effects", "Bloom"];

struct Navigation {
    tab: usize,
    segment: usize,
    crumb: usize,
}

impl Default for Navigation {
    fn default() -> Self {
        Self {
            tab: 0,
            segment: 1,
            crumb: 2,
        }
    }
}

impl Render for Navigation {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .id("root")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .pt_10()
            .gap_8()
            .bg(BG)
            .text_color(TEXT)
            .font_family(".SystemUIFont")
            .child(self.breadcrumbs(cx))
            .child(
                div()
                    .w(px(TAB_W * TABS.len() as f32))
                    .flex()
                    .flex_col()
                    .child(self.tabs(cx))
                    .child(self.panel()),
            )
            .child(self.segmented(cx))
    }
}

impl Navigation {
    // ------------------------------------------------------------- tabs

    /// The indicator is a plain absolutely-positioned strip whose
    /// margin-left equals `tab * TAB_W`. Because margins animate, the strip
    /// springs between tabs — shared-layout animation from one scalar.
    fn tabs(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let selected = self.tab;

        div()
            .relative()
            .h(px(36.))
            .rounded_t_lg()
            .bg(SURFACE)
            .overflow_hidden()
            // Sliding indicator.
            .child(
                div()
                    .id("indicator")
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .ml(px(selected as f32 * TAB_W))
                    .w(px(TAB_W))
                    .h(px(3.))
                    .bg(ACCENT)
                    .motion("indicator-motion")
                    // Spatial spring: the thumb chases the click with
                    // momentum, retargeting mid-flight when you click fast.
                    .transition(Transition::token(MotionToken::SpatialNormal)),
            )
            .children(TABS.into_iter().enumerate().map(move |(i, label)| {
                let is_active = i == selected;
                div()
                    .id(("tab", i))
                    .absolute()
                    .top_0()
                    .ml(px(i as f32 * TAB_W))
                    .w(px(TAB_W))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tab = i;
                        cx.notify();
                    }))
                    .motion(("tab-motion", i))
                    .duration(160.ms())
                    .while_hovered(|s| {
                        s.bg(Hsla {
                            a: 0.5,
                            ..ACCENT_DIM
                        })
                    })
                    .while_pressed(|s| s.opacity(0.7))
                    .variant_when(is_active, |s| s.text_color(TEXT))
                    .variant_when(!is_active, |s| s.text_color(MUTED))
                    .child(label)
            }))
    }

    /// Each panel remounts under its own id, so switching tabs replays the
    /// entrance timeline.
    fn panel(&self) -> impl IntoElement {
        let tab = self.tab;

        div()
            .id(("panel-zone", tab as u64))
            .h(px(180.))
            .rounded_b_lg()
            .bg(SURFACE)
            .overflow_hidden()
            .motion(("panel-motion", tab as u64))
            .transition(Transition::token(MotionToken::SpatialFast))
            .enter(|s| s.opacity(0.).mt(px(10.)))
            .base(|s| s.opacity(1.).mt(px(0.)))
            .timeline(presets::fade_in(260.ms()))
            .child(
                div().p_6().flex().flex_col().gap_2().child(
                    div()
                        .text_base()
                        .font_weight(wgpui::FontWeight::SEMIBOLD)
                        .child(format!("{} settings", TABS[tab])),
                ),
            )
            .child(
                div()
                    .px_6()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children((0..(3 + tab)).map(|i| {
                        div()
                            .id(("tile", tab as u64 * 10 + i as u64))
                            .w(px(84.))
                            .h(px(52.))
                            .rounded_md()
                            .bg(SURFACE_HI)
                            .motion(("tile-motion", tab as u64 * 10 + i as u64))
                            .delay(presets::stagger(i, 50.ms()))
                            .timeline(presets::pop_in(320.ms()))
                            .while_hovered(|s| s.bg(ACCENT_DIM))
                            .duration(120.ms())
                            .child(div())
                    })),
            )
    }

    // -------------------------------------------------------- segmented

    fn segmented(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let options = ["Quality", "Balanced", "Speed"];
        let selected = self.segment;
        let seg_w = 96.;

        div()
            .relative()
            .h(px(34.))
            .rounded_full()
            .bg(SURFACE)
            .overflow_hidden()
            // Thumb.
            .child(
                div()
                    .id("thumb")
                    .absolute()
                    .top(px(3.))
                    .left_0()
                    .mt(px(0.))
                    .ml(px(3.) + px(selected as f32 * seg_w))
                    .w(px(seg_w - 6.))
                    .h(px(28.))
                    .rounded_full()
                    .bg(ACCENT_DIM)
                    .motion("thumb-motion")
                    .transition(Transition::token(MotionToken::SpatialNormal)),
            )
            .children(options.into_iter().enumerate().map(move |(i, label)| {
                div()
                    .id(("seg-opt", i))
                    .absolute()
                    .top_0()
                    .ml(px(i as f32 * seg_w))
                    .w(px(seg_w))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.segment = i;
                        cx.notify();
                    }))
                    .motion(("seg-opt-motion", i))
                    .duration(150.ms())
                    .variant_when(i == selected, |s| s.text_color(TEXT))
                    .variant_when(i != selected, |s| s.text_color(MUTED))
                    .child(label)
            }))
    }

    // ------------------------------------------------------ breadcrumbs

    fn breadcrumbs(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let active = self.crumb;

        div()
            .flex()
            .items_center()
            .gap_1()
            .children(CRUMBS.into_iter().enumerate().flat_map(|(i, crumb)| {
                let is_active = i == active;
                let mut parts = Vec::new();

                if i > 0 {
                    parts.push(
                        div()
                            .px_1()
                            .text_xs()
                            .text_color(MUTED)
                            .child("/")
                            .into_any_element(),
                    );
                }

                parts.push(
                    div()
                        .id(("crumb", i))
                        .px_2p5()
                        .py_1()
                        .rounded_md()
                        .text_xs()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.crumb = i;
                            cx.notify();
                        }))
                        .motion(("crumb-motion", i))
                        .duration(150.ms())
                        .variant_when(is_active, |s| s.bg(ACCENT).text_color(SURFACE))
                        .variant_when(!is_active, |s| s.text_color(MUTED))
                        .while_hovered(|s| {
                            s.bg(Hsla {
                                a: 0.4,
                                ..ACCENT_DIM
                            })
                        })
                        .while_pressed(|s| s.opacity(0.75))
                        .child(crumb)
                        .into_any_element(),
                );

                parts
            }))
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(720.), px(520.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Navigation::default()),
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
