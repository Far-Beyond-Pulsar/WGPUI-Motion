//! The application shell: collapsible scrolling sidebar with a spring
//! selection indicator, and the scrolling content panel.

use crate::{pages, shared, Story};
use wgpui::{prelude::*, AnyElement, ClickEvent, Hsla, IntoElement, Styled, div, px};
use wgpui_motion::prelude::*;

/// Row pitch of sidebar entries — the indicator animates across this.
const SIDEBAR_W_OPEN: f32 = 232.;
const SIDEBAR_W_CLOSED: f32 = 60.;

impl Story {
    // -------------------------------------------------------------- sidebar

    pub fn render_sidebar(&mut self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let open = self.sidebar_open;
        let active = self.active;

        let rows: Vec<AnyElement> = pages::PAGES
            .iter()
            .enumerate()
            .map(|(i, (title, _))| nav_row(i, title, open, i == active, cx))
            .collect();

        div()
            .id("sidebar")
            .h_full()
            .flex()
            .flex_col()
            .p_2()
            .bg(shared::RAIL)
            .overflow_hidden()
            .motion("sidebar-motion")
            .transition(Transition::new(240.ms()).curve(ease_in_out()))
            .variant_when(open, |s| s.w(px(SIDEBAR_W_OPEN)))
            .variant_when(!open, |s| s.w(px(SIDEBAR_W_CLOSED)))
            .child(self.brand_row(cx))
            // Scrolling nav region with its own slim scrollbar.
            .child(
                div().relative().flex_1().min_h_0().child(
                    div()
                        .id("sidebar-scroll")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&self.sidebar_scroll)
                        .pr_2()
                        .children(rows),
                ),
            )
    }

    fn brand_row(&mut self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let open = self.sidebar_open;

        div()
            .flex()
            .items_center()
            .mb_2()
            .child(
                div()
                    .w(px(34.))
                    .h(px(34.))
                    .rounded_lg()
                    .bg(shared::ACCENT)
                    .text_color(shared::BG)
                    .font_weight(wgpui::FontWeight::BOLD)
                    .text_sm()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child("wm"),
            )
            .children(open.then(|| {
                div()
                    .id("brand")
                    .ml_2()
                    .flex()
                    .flex_col()
                    .motion("brand-motion")
                    .duration(180.ms())
                    .enter(|s| s.opacity(0.))
                    .base(|s| s.opacity(1.))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(wgpui::FontWeight::BOLD)
                            .child("wgpui-motion"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(shared::MUTED)
                            .child("story demo"),
                    )
            }))
            .child(
                div()
                    .id("collapse")
                    .ml_auto()
                    .w(px(26.))
                    .h(px(26.))
                    .rounded_md()
                    .bg(shared::SURFACE)
                    .text_xs()
                    .text_color(shared::MUTED)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.sidebar_open = !this.sidebar_open;
                        cx.notify();
                    }))
                    .motion("collapse-motion")
                    .duration(120.ms())
                    .while_hovered(|s| s.bg(shared::ACCENT_DIM).text_color(shared::TEXT))
                    .child(if open { "‹" } else { "›" }),
            )
    }
}

fn nav_row(
    index: usize,
    title: &'static str,
    open: bool,
    is_active: bool,
    cx: &mut wgpui::Context<Story>,
) -> AnyElement {
    let on_click = cx.listener(move |this, _: &ClickEvent, _, cx| {
        this.active = index;
        cx.notify();
    });

    div()
        .id(("nav-row", index as u64))
        .relative()
        .flex()
        .items_center()
        .h(px(34.))
        .mb(px(6.))
        .rounded_md()
        .px_3()
        .text_sm()
        .cursor_pointer()
        .overflow_hidden()
        .on_click(on_click)
        .motion(("nav-row-motion", index as u64))
        .transition(Transition::spring(Spring::snappy()))
        .base(|s| {
            s.bg(Hsla {
                a: 0.,
                ..shared::ACCENT_DIM
            })
        })
        .variant_when(is_active, |s| s.bg(shared::ACCENT_DIM))
        .while_hovered(move |s| {
            s.bg(Hsla {
                l: if is_active { 0.27 } else { 0.17 },
                ..shared::ACCENT_DIM
            })
        })
        .while_pressed(|s| s.opacity(0.75))
        // The selection pill fades in only for the active row.
        .child(
            div()
                .id(("nav-indicator", index as u64))
                .absolute()
                .left_0()
                .top(px(5.))
                .bottom(px(5.))
                .w(px(3.))
                .rounded_full()
                .bg(shared::ACCENT)
                .motion(("nav-indicator-motion", index as u64))
                .duration(150.ms())
                .curve(ease_out())
                .variant_when(is_active, |s| s.opacity(1.).left(px(0.)))
                .variant_when(!is_active, |s| s.opacity(0.).left(px(-3.))),
        )
        .children(open.then(|| {
            div()
                .id(("nav-label", index as u64))
                .pl_2()
                .whitespace_nowrap()
                .text_color(if is_active {
                    shared::TEXT
                } else {
                    shared::MUTED
                })
                .motion(("nav-label-motion", index as u64))
                .duration(160.ms())
                .curve(ease_out())
                .enter(|s| s.opacity(0.).ml(px(-8.)))
                .base(|s| s.opacity(1.).ml(px(0.)))
                .child(title)
        }))
        .into_any_element()
}

// ------------------------------------------------------------------- main

impl Story {
    pub fn render_main(&mut self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let active = self.active;
        let (title, subtitle) = pages::PAGES[active];

        div()
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .min_w_0()
            .child(self.header(active, title, subtitle))
            // Content region: scroll container + overlay scrollbar.
            .child(
                div().relative().flex_1().min_h_0().children(vec![
                    div()
                        .id("page-scroll")
                        .absolute()
                        .inset_0()
                        .overflow_y_scroll()
                        .track_scroll(&self.content_scroll)
                        .pr_4()
                        .child(self.page_body(cx))
                        .into_any_element(),
                    crate::scrollbar::vertical_scrollbar(&self.content_scroll, 6., 100)
                        .into_any_element(),
                ]),
            )
    }

    fn header(&self, index: usize, title: &'static str, subtitle: &'static str) -> impl IntoElement {
        div()
            .h(px(60.))
            .flex()
            .items_center()
            .px_6()
            .child(
                div()
                    .id(("header", index as u64))
                    .motion(("header-motion", index as u64))
                    .duration(200.ms())
                    .curve(ease_out())
                    .enter(|s| s.opacity(0.).mt(px(6.)))
                    .base(|s| s.opacity(1.).mt(px(0.)))
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(
                        div()
                            .text_base()
                            .font_weight(wgpui::FontWeight::BOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(shared::MUTED)
                            .child(subtitle),
                    ),
            )
    }

    fn page_body(&mut self, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        let active = self.active;
        let content = pages::render_active(self, cx);

        div()
            .id(("page-body", active as u64))
            .p_6()
            .pt_4()
            .flex()
            .flex_col()
            .gap_4()
            .motion(("page-motion", active as u64))
            .transition(Transition::token(MotionToken::SpatialFast))
            .enter(|s| s.opacity(0.).mt(px(12.)))
            .base(|s| s.opacity(1.).mt(px(0.)))
            .timeline(presets::fade_in(240.ms()))
            .child(content)
    }
}
