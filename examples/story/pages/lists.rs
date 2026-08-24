//! Animated list: staggered entrances, collapse exits, move wobble.

use crate::{Story, shared};
use wgpui::{
    AnyElement, ClickEvent, Hsla, IntoElement, ParentElement, Styled, div, prelude::*, px,
};
use wgpui_motion::prelude::*;

/// Space between rows, carried by the rows themselves so exits can reclaim it.
const SPACING: f32 = 6.;

pub struct Item {
    id: u64,
    label: String,
    hue: f32,
    leaving: bool,
    flash: bool,
}

#[derive(Default)]
pub struct ListsState {
    items: Vec<Item>,
    next_id: u64,
}

impl ListsState {
    fn push(&mut self, label: &str) {
        let id = self.next_id;
        self.next_id += 1;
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
}

impl Default for Item {
    fn default() -> Self {
        Self {
            id: 0,
            label: String::new(),
            hue: 0.5,
            leaving: false,
            flash: false,
        }
    }
}

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    // Seed once.
    if story.pages.lists.items.is_empty() {
        for label in ["Primary render pass", "Shadow atlas", "Post stack"] {
            story.pages.lists.push(label);
        }
    }

    let on_add = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.lists.push("New pass");
        cx.notify();
    });

    let mut rows: Vec<AnyElement> = Vec::new();
    let count = story.pages.lists.items.len();
    for (index, item) in story.pages.lists.items.iter().enumerate() {
        let (id, leaving, flash) = (item.id, item.leaving, item.flash);
        let hue = item.hue;
        let label = item.label.clone();

        let on_up = cx.listener(move |this: &mut Story, _: &ClickEvent, _, cx| {
            swap(this, index, -1);
            cx.notify();
        });
        let on_down = cx.listener(move |this: &mut Story, _: &ClickEvent, _, cx| {
            swap(this, index, 1);
            cx.notify();
        });
        let on_remove = cx.listener(move |this: &mut Story, _: &ClickEvent, _, cx| {
            if this.pages.lists.begin_exit(id) {
                cx.notify();
            }
        });

        rows.push(
            div()
                .id(("list-row", id))
                .h(px(52.))
                .rounded_md()
                .bg(shared::SURFACE)
                .overflow_hidden()
                .flex()
                .items_center()
                // Row spacing lives on the row itself (no container gap) so
                // the exit collapse can reclaim every pixel it occupied —
                // otherwise siblings jump when the invisible row unmounts.
                .motion(("list-row-motion", id))
                .transition(Transition::token(MotionToken::SpatialNormal))
                .enter(|s| s.opacity(0.).mt(px(20.)).mb(px(SPACING)))
                .base(|s| s.opacity(1.).mt(px(0.)).mb(px(SPACING)))
                .timeline(presets::slide_up(300.ms()))
                .delay(presets::stagger(index.min(8), 40.ms()))
                .exit_when(leaving, |s| s.h(px(0.)).opacity(0.).mt(px(-4.)).mb(px(0.)))
                .on_exit_complete(cx.listener(move |this, _: &(), _, cx| {
                    this.pages.lists.items.retain(|i| i.id != id);
                    cx.notify();
                }))
                .child(
                    div()
                        .id(("row-flash", id))
                        .w_full()
                        .h_full()
                        .flex()
                        .items_center()
                        .motion(("row-flash-motion", id))
                        .duration(200.ms())
                        .curve(ease_out())
                        .timeline(wobble())
                        .replay_timeline_when(flash)
                        .child(badge(hue, index))
                        .child(div().pl_2().text_sm().overflow_hidden().child(label))
                        .children((!leaving).then(|| {
                            div()
                                .ml_auto()
                                .flex()
                                .gap_1()
                                .pr_2()
                                .child(glyph(("up", id), "↑", index > 0, on_up))
                                .child(glyph(("down", id), "↓", index + 1 < count, on_down))
                                .child(glyph(("rm", id), "×", true, on_remove))
                        })),
                )
                .into_any_element(),
        );
    }
    // Consume one-shot flash flags.
    for item in &mut story.pages.lists.items {
        item.flash = false;
    }

    shared::section(
        "Lists",
        "Rows stagger in, collapse out via exit animations, and wobble when moved.",
        div()
            .flex()
            .flex_col()
            .gap_4()
            .max_w(px(560.))
            .child(shared::chip("add-row", "+ add row", false, on_add))
            .child(div().flex().flex_col().children(rows)),
    )
    .into_any_element()
}

fn swap(story: &mut Story, index: usize, delta: isize) {
    let st = &mut story.pages.lists;
    let target = index as isize + delta;
    if target < 0 || target as usize >= st.items.len() {
        return;
    }
    let target = target as usize;
    if st.items[target].leaving || st.items[index].leaving {
        return;
    }
    st.items.swap(index, target);
    let occupant = if delta < 0 { index } else { target };
    st.items[occupant].flash = true;
}

fn badge(hue: f32, index: usize) -> impl IntoElement {
    div().pl_3().child(
        div()
            .w(px(24.))
            .h(px(24.))
            .rounded_full()
            .bg(Hsla {
                h: hue,
                s: 0.55,
                l: 0.42,
                a: 1.,
            })
            .text_xs()
            .font_weight(wgpui::FontWeight::BOLD)
            .text_color(shared::BG)
            .flex()
            .items_center()
            .justify_center()
            .child(format!("{}", index + 1)),
    )
}

fn glyph(
    id: impl Into<wgpui::ElementId>,
    glyph: &'static str,
    enabled: bool,
    on_click: impl Fn(&ClickEvent, &mut wgpui::Window, &mut wgpui::App) + 'static,
) -> wgpui::AnyElement {
    let eid: wgpui::ElementId = id.into();
    let base = div()
        .id(eid.clone())
        .w(px(22.))
        .h(px(22.))
        .rounded_sm()
        .bg(shared::SURFACE_HI)
        .text_xs()
        .text_color(if enabled { shared::TEXT } else { shared::MUTED })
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

fn wobble() -> Timeline {
    Timeline::new(Duration::from_millis(280))
        .curve(linear())
        .key(0.00, Params::new().margin_left(0.))
        .key(0.25, Params::new().margin_left(-5.))
        .key(0.50, Params::new().margin_left(5.))
        .key(0.75, Params::new().margin_left(-2.))
        .key(1.00, Params::new().margin_left(0.))
}
