//! Layered elevation: multi-shadow addressing, glow growth, and a
//! three-level elevation picker.

use crate::{Story, shared};
use wgpui::{AnyElement, Hsla, IntoElement, ParentElement, Styled, div, point, prelude::*, px};
use wgpui_motion::prelude::*;

#[derive(Default)]
pub struct ShadowsState {
    glow: bool,
    ring: bool,
    elevation: usize,
}

const BASE: wgpui::BoxShadow = wgpui::BoxShadow {
    color: Hsla {
        h: 0.62,
        s: 0.5,
        l: 0.02,
        a: 0.55,
    },
    offset: point(px(0.), px(4.)),
    blur_radius: px(10.),
    spread_radius: px(0.),
};

pub fn page(story: &mut Story, cx: &mut wgpui::Context<Story>) -> AnyElement {
    let st = &mut story.pages.shadows;
    let (glow, ring, elevation) = (st.glow, st.ring, st.elevation);

    let toggle_glow = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.shadows.glow = !this.pages.shadows.glow;
        cx.notify();
    });
    let toggle_ring = cx.listener(|this: &mut Story, _, _, cx| {
        this.pages.shadows.ring = !this.pages.shadows.ring;
        cx.notify();
    });
    let set_elev = cx.listener(move |this: &mut Story, _, _, cx| {
        this.pages.shadows.elevation = (this.pages.shadows.elevation + 1) % 3;
        cx.notify();
    });

    // Elevation presets for shadow[0]: crisp → soft → high.
    let base_shadow = match elevation {
        0 => BASE,
        1 => wgpui::BoxShadow {
            offset: point(px(0.), px(8.)),
            blur_radius: px(20.),
            ..BASE
        },
        _ => wgpui::BoxShadow {
            offset: point(px(0.), px(14.)),
            blur_radius: px(34.),
            ..BASE
        },
    };

    // shadow[1]: colored glow that grows from nothing.
    let mut shadows = vec![base_shadow];
    shadows.push(if glow {
        wgpui::BoxShadow {
            color: Hsla {
                a: 0.5,
                ..shared::ACCENT
            },
            offset: point(px(0.), px(2.)),
            blur_radius: px(28.),
            spread_radius: px(2.),
        }
    } else {
        wgpui::BoxShadow {
            color: Hsla {
                a: 0.0,
                ..shared::ACCENT
            },
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(0.),
        }
    });
    // shadow[2]: tight selection ring.
    shadows.push(if ring {
        wgpui::BoxShadow {
            color: shared::OK,
            offset: point(px(0.), px(0.)),
            blur_radius: px(6.),
            spread_radius: px(1.),
        }
    } else {
        wgpui::BoxShadow {
            color: Hsla {
                h: 0.36,
                s: 0.60,
                l: 0.52,
                a: 0.0,
            },
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(0.),
        }
    });

    let ambient = div()
        .id("shadow-ambient")
        .w_full()
        .h(px(10.))
        .rounded_full()
        .bg(shared::SURFACE_HI)
        .motion("shadow-ambient")
        .timeline(
            Timeline::new(Duration::from_millis(1800))
                .curve(sine_in_out())
                .alternate_looping()
                .key(0.0, Params::new().shadow_color_alpha(0.08).shadow_blur(6.))
                .key(1.0, Params::new().shadow_color_alpha(0.40).shadow_blur(22.)),
        );

    let body = div()
        .flex()
        .flex_col()
        .gap_4()
        .max_w(px(520.))
        .child(
            div()
                .flex()
                .gap_2()
                .child(shared::chip("sh-glow", "glow [1]", glow, toggle_glow))
                .child(shared::chip("sh-ring", "ring [2]", ring, toggle_ring))
                .child(shared::chip("sh-elev", "cycle elevation", false, set_elev)),
        )
        .child(
            div()
                .id("shadow-card")
                .rounded_lg()
                .bg(shared::SURFACE_HI)
                .p_6()
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .motion("shadow-card-motion")
                .transition(Transition::token(MotionToken::EffectsNormal))
                .curve(back_out())
                .duration(320.ms())
                .base({
                    let shadows = shadows.clone();
                    move |s| s.shadow(shadows.clone())
                })
                .child(div().text_sm().text_color(shared::MUTED).child(format!(
                    "box_shadow[0] elev {} · [1] glow {} · [2] ring {}",
                    ["crisp", "soft", "high"][elevation],
                    if glow { "on" } else { "off" },
                    if ring { "on" } else { "off" },
                ))),
        )
        .child(shared::section(
            "Ambient pulse",
            "glow_pulse-style timeline on the primary shadow's alpha and blur.",
            ambient,
        ));

    shared::section(
        "Shadows",
        "Every shadow has its own address — layer glows and rings independently.",
        body,
    )
    .into_any_element()
}
