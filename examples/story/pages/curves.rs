//! The easing zoo: identical targets, different curves, launched together.

use crate::{shared, Story};
use wgpui::{AnyElement, IntoElement, ParentElement, Styled, div, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct CurvesState {
    launched: bool,
}

const TRACK_W: f32 = 380.;
const CURVES: [(&str, Easing); 6] = [
    ("linear", Easing::Linear),
    ("ease-out", Easing::Bezier(0., 0., 0.58, 1.)),
    ("back", Easing::BackOut),
    ("elastic", Easing::ElasticOut),
    ("bounce", Easing::BounceOut),
    ("expo", Easing::ExpoOut),
];

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.curves;
    let launched = st.launched;

    let launch = cx.listener(|this: &mut Story, _: &wgpui::ClickEvent, _, cx| {
        // Flip to armed; a second click resets so the next launch replays
        // the false -> true edge.
        this.pages.curves.launched = !this.pages.curves.launched;
        cx.notify();
    });

    let tracks = CURVES
        .into_iter()
        .enumerate()
        .map(|(i, (name, curve))| curve_track(i, name, curve, launched));

    let body = div().flex().flex_col().gap_3().children(vec![
        shared::chip("curves-launch", if launched { "reset" } else { "launch" }, launched, launch)
            .into_any_element(),
        div()
            .flex()
            .flex_col()
            .gap_2()
            .children(tracks)
            .into_any_element(),
    ]);

    shared::section(
        "Curves",
        "Same start, same target, same duration — only the curve differs.",
        body,
    )
    .into_any_element()
}

fn curve_track(index: usize, name: &'static str, curve: Easing, launched: bool) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            div()
                .w(px(72.))
                .text_xs()
                .text_color(shared::MUTED)
                .child(name),
        )
        .child(
            div()
                .w(px(TRACK_W))
                .h(px(22.))
                .rounded_md()
                .bg(shared::FIELD_BG)
                .relative()
                .overflow_hidden()
                .child(
                    div()
                        .id(("curve-dot", index as u64))
                        .absolute()
                        .top(px(4.))
                        .left_0()
                        .ml(if launched {
                            px(TRACK_W - 26.)
                        } else {
                            px(0.)
                        })
                        .w(px(14.))
                        .h(px(14.))
                        .rounded_full()
                        .bg(shared::ACCENT)
                        .motion(("curve-dot-motion", index as u64))
                        // Every track gets its own duration beat so elastic
                        // and bounce have room to finish their character.
                        .duration(900.ms())
                        .curve(curve),
                )
                .child(div()),
        )
}
