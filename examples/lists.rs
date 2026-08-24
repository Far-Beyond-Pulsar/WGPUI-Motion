//! A dynamic list where rows animate in on creation, collapse away on
//! removal, and wobble through their neighbors when moved.
//!
//! Two motion layers per row demonstrate composition: the row element owns
//! enter/exit presence, while an inner wrapper owns a replayable "moved"
//! shake. Row identity is stable (`("row-motion", id)`), so model swaps never
//! reset running animations.

use std::time::Duration;

use wgpui::{
    App, Application, Bounds, ClickEvent, Hsla, IntoElement, ParentElement, Render, Styled, Window,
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
/// Space between rows, carried by the rows themselves so exits reclaim it.
const SPACING: f32 = 6.;

struct Item {
    id: u64,
    label: String,
    hue: f32,
    /// Collapsing out; removed from the vec once settled.
    leaving: bool,
    /// One-shot "moved" flag: drives a shake replay, cleared after render.
    flash: bool,
}

struct Lists {
    items: Vec<Item>,
    next_id: u64,
}

impl Default for Lists {
    fn default() -> Self {
        let mut this = Self {
            items: Vec::new(),
            next_id: 0,
        };
        for label in ["Primary render pass", "Shadow atlas", "Post stack"] {
            this.push(label);
        }
        this
    }
}

impl Lists {
    fn push(&mut self, label: &str) {
        let id = self.next_id;
        self.next_id += 1;
        // Distribute hues around the wheel so every row gets its own accent.
        let hue = (id as f32 * 0.19 + 0.52) % 1.0;
        self.items.push(Item {
            id,
            label: format!("{label} · {id}"),
            hue,
            leaving: false,
            flash: false,
        });
    }

    fn begin_exit(&mut self, id: u64) -> bool {
        match self.items.iter_mut().find(|i| i.id == id && !i.leaving) {
            Some(item) => {
                item.leaving = true;
                true
            }
            None => false,
        }
    }

    fn move_row(&mut self, index: usize, delta: isize) {
        let target = index as isize + delta;
        if target < 0 || target as usize >= self.items.len() {
            return;
        }
        let target = target as usize;
        if self.items[target].leaving || self.items[index].leaving {
            return;
        }
        self.items.swap(index, target);
        // Flag whichever row now occupies the requested slot.
        let occupant = if delta < 0 { index } else { target };
        self.items[occupant].flash = true;
    }
}

impl Render for Lists {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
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
                    .w(px(560.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(self.header())
                    .child(self.controls(cx))
                    .child(div().flex().flex_col().children(self.rows(cx))),
            )
    }
}

impl Lists {
    fn header(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xl()
                    .font_weight(wgpui::FontWeight::BOLD)
                    .child("Animated list"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(MUTED)
                    .child("Rows stagger in, collapse on removal, and shake when moved."),
            )
    }

    fn controls(&self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .id("add")
                    .px_4()
                    .py_2()
                    .rounded_md()
                    .bg(ACCENT)
                    .text_color(SURFACE)
                    .text_sm()
                    .font_weight(wgpui::FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.push("New pass");
                        cx.notify();
                    }))
                    .motion("add-motion")
                    .transition(Transition::token(MotionToken::EffectsFast))
                    .while_hovered(|s| s.opacity(0.9))
                    .while_pressed(|s| s.opacity(0.75))
                    .child("+ Add row"),
            )
            .child(div().text_sm().text_color(MUTED).child(format!(
                "{} live",
                self.items.iter().filter(|i| !i.leaving).count()
            )))
    }

    fn rows(&mut self, cx: &mut wgpui::Context<Self>) -> Vec<wgpui::AnyElement> {
        let count = self.items.len();

        let mut rows = Vec::new();
        for (index, item) in self.items.iter().enumerate() {
            let id = item.id;
            let leaving = item.leaving;
            let flash = item.flash;

            // Listeners are created per-row before building the element.
            let on_up = cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.move_row(index, -1);
                cx.notify();
            });
            let on_down = cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.move_row(index, 1);
                cx.notify();
            });
            let on_remove = cx.listener(move |this, _: &ClickEvent, _, cx| {
                if this.begin_exit(id) {
                    cx.notify();
                }
            });

            let mut row = div()
                .id(("row", id))
                .h(px(52.))
                .rounded_md()
                .bg(SURFACE)
                .overflow_hidden()
                .motion(("row-motion", id))
                .transition(Transition::token(MotionToken::SpatialNormal))
                // Staggered entrance from below.
                .enter(|s| s.opacity(0.).mt(px(20.)).mb(px(SPACING)))
                .base(|s| s.opacity(1.).mt(px(0.)).mb(px(SPACING)))
                .timeline(presets::slide_up(300.ms()))
                .delay(presets::stagger(index.min(8), 40.ms()))
                // Collapse on removal; removed from the model on completion.
                .exit_when(leaving, |s| s.h(px(0.)).opacity(0.).mt(px(-4.)).mb(px(0.)))
                .on_exit_complete(cx.listener(move |this, _: &(), _, cx| {
                    this.items.retain(|i| i.id != id);
                    cx.notify();
                }))
                // Inner layer owns the replayable moved-shake.
                .child(
                    div()
                        .id(("row-inner", id))
                        .w_full()
                        .h_full()
                        .flex()
                        .items_center()
                        .motion(("row-flash", id))
                        .duration(200.ms())
                        .curve(ease_out())
                        .timeline(shake_wobble())
                        .replay_timeline_when(flash)
                        .child(row_badge(item, index))
                        .child(row_label(item, index, count)),
                );

            if !leaving {
                row = row.child(
                    div()
                        .ml_auto()
                        .flex()
                        .items_center()
                        .gap_1()
                        .pr_2()
                        .child(glyph_button(("up", id), "↑", index > 0, on_up))
                        .child(glyph_button(("down", id), "↓", index + 1 < count, on_down))
                        .child(glyph_button(("remove", id), "×", true, on_remove)),
                );
            }

            rows.push(row.into_any_element());
        }

        // Consume one-shot flags: this render sampled `true`; the next frame
        // samples `false`, arming the next false→true replay edge.
        for item in &mut self.items {
            item.flash = false;
        }

        rows
    }
}

fn shake_wobble() -> Timeline {
    Timeline::new(Duration::from_millis(280))
        .curve(linear())
        .key(0.00, Params::new().margin_left(0.))
        .key(0.25, Params::new().margin_left(-5.))
        .key(0.50, Params::new().margin_left(5.))
        .key(0.75, Params::new().margin_left(-2.))
        .key(1.00, Params::new().margin_left(0.))
}

fn row_badge(item: &Item, index: usize) -> impl IntoElement {
    div().pl_3().pr_2().child(
        div()
            .w(px(26.))
            .h(px(26.))
            .rounded_full()
            .bg(Hsla {
                h: item.hue,
                s: 0.55,
                l: 0.42,
                a: 1.,
            })
            .text_xs()
            .font_weight(wgpui::FontWeight::BOLD)
            .text_color(SURFACE)
            .flex()
            .items_center()
            .justify_center()
            .child(format!("{}", index + 1)),
    )
}

fn row_label(item: &Item, index: usize, count: usize) -> impl IntoElement {
    let tag = if item.leaving {
        "removing…"
    } else if count <= 1 {
        ""
    } else if index == 0 {
        "top"
    } else if index == count - 1 {
        "bottom"
    } else {
        ""
    };

    div()
        .flex()
        .items_baseline()
        .gap_2()
        .overflow_hidden()
        .child(div().text_sm().child(item.label.clone()))
        .child(
            div()
                .text_xs()
                .text_color(MUTED)
                .whitespace_nowrap()
                .child(tag),
        )
}

fn glyph_button(
    id: impl Into<wgpui::ElementId>,
    glyph: &'static str,
    enabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> wgpui::AnyElement {
    let base = div()
        .id(id.into())
        .w(px(24.))
        .h(px(24.))
        .rounded_sm()
        .bg(SURFACE_HI)
        .text_xs()
        .text_color(if enabled { TEXT } else { MUTED })
        .flex()
        .items_center()
        .justify_center()
        .child(glyph);

    if enabled {
        base.cursor_pointer().on_click(on_click).into_any_element()
    } else {
        base.into_any_element()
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
            |_, cx| cx.new(|_| Lists::default()),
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
