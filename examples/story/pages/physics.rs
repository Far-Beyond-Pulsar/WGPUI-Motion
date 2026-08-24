//! Physics lab: token races, mass comparison, and a wandering bouncy ball.

use std::time::Duration;

use crate::{Story, shared};
use wgpui::{AnyElement, Hsla, IntoElement, ParentElement, Styled, div, point, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct PhysicsState {
    launched: bool,
    chase_x: f32,
    chase_y: f32,
    seed: u64,
    wandering: bool,
}

const RACERS: [(&str, MotionToken); 4] = [
    ("SpatialFast", MotionToken::SpatialFast),
    ("SpatialNormal", MotionToken::SpatialNormal),
    ("Expressive", MotionToken::Expressive),
    ("SpatialSlow", MotionToken::SpatialSlow),
];

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    ensure_wandering(story, cx);
    let launched = story.pages.physics.launched;
    let (cx_pos, cy_pos) = (story.pages.physics.chase_x, story.pages.physics.chase_y);

    let toggle = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.physics.launched = !this.pages.physics.launched;
        cx.notify();
    });

    let races = RACERS
        .iter()
        .copied()
        .enumerate()
        .map(|(i, (label, token))| {
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .w(px(104.))
                        .text_xs()
                        .text_color(shared::MUTED)
                        .child(label),
                )
                .child(
                    div().w(px(300.)).h(px(24.)).relative().child(
                        div()
                            .id(("race-dot", i as u64))
                            .absolute()
                            .top(px(5.))
                            .left_0()
                            .ml(if launched { px(270.) } else { px(0.) })
                            .w(px(14.))
                            .h(px(14.))
                            .rounded_full()
                            .bg(shared::ACCENT)
                            .motion(("race-dot-motion", i as u64))
                            .transition(Transition::token(token)),
                    ),
                )
        });

    let masses = [1., 4.].into_iter().enumerate().map(|(i, mass)| {
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .w(px(104.))
                    .text_xs()
                    .text_color(shared::MUTED)
                    .child(format!("mass {mass:.0}")),
            )
            .child(
                div().w(px(300.)).h(px(24.)).relative().child(
                    div()
                        .id(("mass-dot", i as u64))
                        .absolute()
                        .top(px(5.))
                        .left_0()
                        .ml(if launched { px(270.) } else { px(0.) })
                        .w(px(14.))
                        .h(px(14.))
                        .rounded_full()
                        .bg(Hsla {
                            l: if i == 0 { 0.60 } else { 0.40 },
                            ..shared::ACCENT
                        })
                        .motion(("mass-dot-motion", i as u64))
                        .transition(Transition::spring(Spring::mass_spring(mass, 0.85, 240.))),
                ),
            )
    });

    shared::section(
        "Physics",
        "Launch, reverse mid-flight, and watch momentum carry through every retarget.",
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(shared::chip(
                "phys-launch",
                if launched {
                    "← reverse"
                } else {
                    "launch →"
                },
                launched,
                toggle,
            ))
            .child(div().flex().flex_col().gap_3().children(races))
            .child(
                div()
                    .text_xs()
                    .text_color(shared::MUTED)
                    .child("same stiffness & ratio — only inertia differs"),
            )
            .child(div().flex().flex_col().gap_2().children(masses))
            .child(wander_stage(cx_pos, cy_pos)),
    )
    .into_any_element()
}

fn wander_stage(x: f32, y: f32) -> impl IntoElement {
    div()
        .id("wander-stage")
        .w_full()
        .h(px(170.))
        .rounded_md()
        .bg(shared::FIELD_BG)
        .overflow_hidden()
        .relative()
        .child(
            div()
                .absolute()
                .bottom_1p5()
                .right_2()
                .text_xs()
                .text_color(shared::MUTED)
                .child("bouncy · retargeting every 1.4s"),
        )
        .child(
            div()
                .id("wander-ball")
                .absolute()
                .top_0()
                .left_0()
                .ml(px(x))
                .mt(px(y))
                .w(px(32.))
                .h(px(32.))
                .rounded_full()
                .bg(shared::ACCENT)
                .shadow(vec![wgpui::BoxShadow {
                    color: Hsla {
                        a: 0.35,
                        ..shared::ACCENT
                    },
                    offset: point(px(0.), px(6.)),
                    blur_radius: px(16.),
                    spread_radius: px(0.),
                }])
                .motion("wander-ball-motion")
                .transition(Transition::spring(Spring::bouncy())),
        )
}

fn ensure_wandering(story: &mut Story, cx: &mut wgpui::Context<Story>) {
    if story.pages.physics.wandering {
        return;
    }
    story.pages.physics.wandering = true;

    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(1400))
                .await;
            let _ = this.update(cx, |this, cx| {
                let mut s = this.pages.physics.seed;
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                this.pages.physics.seed = s;
                this.pages.physics.chase_x = 8. + ((s >> 8) % 100) as f32 / 100. * 380.;
                this.pages.physics.chase_y = 8. + ((s >> 24) % 100) as f32 / 100. * 120.;
                cx.notify();
            });
        }
    })
    .detach();
}
