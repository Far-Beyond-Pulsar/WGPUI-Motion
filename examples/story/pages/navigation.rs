//! Navigation motion: spring-chasing tab indicator, segmented control,
//! breadcrumbs.

use crate::{Story, shared};
use wgpui::{AnyElement, Hsla, IntoElement, ParentElement, Styled, div, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct NavState {
    tab: usize,
    segment: usize,
    crumb: usize,
}

const TABS: [&str; 4] = ["Overview", "Scenes", "Materials", "Export"];
const TAB_W: f32 = 104.;
const SEGS: [&str; 3] = ["Quality", "Balanced", "Speed"];
const SEG_W: f32 = 96.;
const CRUMBS: [&str; 4] = ["Workspace", "Nebula", "Effects", "Bloom"];

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.navigation;
    let (tab, segment, crumb) = (st.tab, st.segment, st.crumb);

    let tabs_row = div()
        .relative()
        .h(px(36.))
        .rounded_t_lg()
        .bg(shared::SURFACE)
        .overflow_hidden()
        .child(
            // Indicator: margin-left is just another animatable scalar.
            div()
                .id("tab-indicator")
                .absolute()
                .bottom_0()
                .left_0()
                .ml(px(tab as f32 * TAB_W))
                .w(px(TAB_W))
                .h(px(3.))
                .bg(shared::ACCENT)
                .motion("tab-indicator-motion")
                .transition(Transition::token(MotionToken::SpatialNormal)),
        )
        .children(TABS.into_iter().enumerate().map(|(i, label)| {
            let active = i == tab;
            let pick = cx.listener(move |this: &mut Story, _, _, cx| {
                this.pages.navigation.tab = i;
                cx.notify();
            });
            div()
                .id(("story-tab", i as u64))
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
                .on_click(pick)
                .motion(("story-tab-motion", i as u64))
                .duration(160.ms())
                .while_hovered(|s| s.bg(dim_accent(0.5)))
                .while_pressed(|s| s.opacity(0.7))
                .variant_when(active, |s| s.text_color(shared::TEXT))
                .variant_when(!active, |s| s.text_color(shared::MUTED))
                .child(label)
        }));

    let seg_w = SEG_W;
    let segmented = div()
        .relative()
        .h(px(34.))
        .max_w(px(seg_w * 3.))
        .rounded_full()
        .bg(shared::SURFACE)
        .overflow_hidden()
        .child(
            div()
                .id("seg-thumb")
                .absolute()
                .top(px(3.))
                .left_0()
                .ml(px(3.) + px(segment as f32 * seg_w))
                .w(px(seg_w - 6.))
                .h(px(28.))
                .rounded_full()
                .bg(shared::ACCENT_DIM)
                .motion("seg-thumb-motion")
                .transition(Transition::token(MotionToken::SpatialNormal)),
        )
        .children(SEGS.into_iter().enumerate().map(|(i, label)| {
            let active = i == segment;
            let pick = cx.listener(move |this: &mut Story, _, _, cx| {
                this.pages.navigation.segment = i;
                cx.notify();
            });
            div()
                .id(("story-seg", i as u64))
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
                .on_click(pick)
                .motion(("story-seg-motion", i as u64))
                .duration(150.ms())
                .variant_when(active, |s| s.text_color(shared::TEXT))
                .variant_when(!active, |s| s.text_color(shared::MUTED))
                .child(label)
        }));

    let breadcrumbs =
        div()
            .flex()
            .items_center()
            .gap_1()
            .children(CRUMBS.into_iter().enumerate().flat_map(|(i, crumb_label)| {
                let mut parts: Vec<AnyElement> = Vec::new();
                if i > 0 {
                    parts.push(
                        div()
                            .px_1()
                            .text_xs()
                            .text_color(shared::MUTED)
                            .child("/")
                            .into_any_element(),
                    );
                }
                let active = i == crumb;
                let pick = cx.listener(move |this: &mut Story, _, _, cx| {
                    this.pages.navigation.crumb = i;
                    cx.notify();
                });
                parts.push(
                    div()
                        .id(("story-crumb", i as u64))
                        .px_2p5()
                        .py_1()
                        .rounded_md()
                        .text_xs()
                        .cursor_pointer()
                        .on_click(pick)
                        .motion(("story-crumb-motion", i as u64))
                        .duration(150.ms())
                        .variant_when(active, |s| s.bg(shared::ACCENT).text_color(shared::BG))
                        .variant_when(!active, |s| s.text_color(shared::MUTED))
                        .while_hovered(|s| s.bg(dim_accent(0.4)))
                        .while_pressed(|s| s.opacity(0.75))
                        .child(crumb_label)
                        .into_any_element(),
                );
                parts
            }));

    let body = div()
        .flex()
        .flex_col()
        .gap_4()
        .child(shared::section(
            "Tabs",
            "The indicator's margin-left springs between tabs — shared-layout feel from one scalar.",
            div().w(px(TAB_W * TABS.len() as f32)).children(vec![
                tabs_row.into_any_element(),
                panel_for(tab).into_any_element(),
            ]),
        ))
        .child(shared::section(
            "Segmented",
            "Same trick, pill thumb.",
            segmented,
        ))
        .child(shared::section("Breadcrumbs", "Active crumb fades to accent.", breadcrumbs));

    shared::section("Navigation", "Indicators that chase selection.", body).into_any_element()
}

fn dim_accent(a: f32) -> Hsla {
    Hsla {
        a,
        ..shared::ACCENT_DIM
    }
}

fn panel_for(tab: usize) -> impl IntoElement {
    div()
        .id(("nav-panel", tab as u64))
        .h(px(150.))
        .rounded_b_lg()
        .bg(shared::SURFACE)
        .overflow_hidden()
        .motion(("nav-panel-motion", tab as u64))
        .transition(Transition::token(MotionToken::SpatialFast))
        .enter(|s| s.opacity(0.).mt(px(10.)))
        .base(|s| s.opacity(1.).mt(px(0.)))
        .timeline(presets::fade_in(240.ms()))
        .child(
            div()
                .p_5()
                .text_sm()
                .text_color(shared::MUTED)
                .child(format!(
                    "{} settings — panels remount per tab, replaying their entrance.",
                    TABS[tab]
                )),
        )
}
