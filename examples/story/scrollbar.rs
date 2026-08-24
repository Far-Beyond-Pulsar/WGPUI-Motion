//! A lightweight vertical scrollbar for any `overflow_y_scroll` container
//! driven by a [`ScrollHandle`].
//!
//! The thumb's length reflects the visible fraction of the content and its
//! position tracks the scroll offset; clicking the track pages toward the
//! click point. The bar hides itself when the content fits.

use wgpui::{Hsla, MouseButton, MouseDownEvent, div, prelude::*, px};
use wgpui_motion::prelude::*;

const TRACK_W: f32 = 8.;
const MIN_THUMB: f32 = 28.;

/// Colors derived from the app palette.
fn track_color() -> Hsla {
    Hsla {
        l: 0.075,
        ..crate::shared::SURFACE
    }
}

fn thumb_color() -> Hsla {
    Hsla {
        a: 0.45,
        ..crate::shared::ACCENT
    }
}

fn thumb_hover_color() -> Hsla {
    Hsla {
        a: 0.75,
        ..crate::shared::ACCENT
    }
}

/// Build an overlaying vertical scrollbar for `handle`.
///
/// Place it as the last child of a `relative()` wrapper that also contains
/// the scrolling container. `insets` shrink the track away from the wrapper's
/// top/bottom edges; `key` disambiguates multiple bars on one page.
pub fn vertical_scrollbar(
    handle: &wgpui::ScrollHandle,
    insets: f32,
    key: u64,
) -> impl wgpui::IntoElement {
    let bounds = handle.bounds();
    let container_h = f32::from(bounds.size.height);
    let max = f32::from(handle.max_offset().height);
    let track_len = container_h - insets * 2.;

    // Content fits — nothing to scroll, render nothing.
    if track_len <= MIN_THUMB || max <= 1. {
        return div().absolute().w(px(0.)).h(px(0.)).into_any_element();
    }

    let offset = (-f32::from(handle.offset().y)).clamp(0., max);
    let thumb_len = (track_len * (container_h / (container_h + max))).clamp(MIN_THUMB, track_len);
    let travel = track_len - thumb_len;
    let progress = offset / max;
    let thumb_y = progress * travel;
    let right = 3.;

    let click_handle = handle.clone();
    div()
        .id(("scrollbar-track", key))
        .absolute()
        .top(px(insets))
        .right(px(right))
        .w(px(TRACK_W))
        .h(px(track_len))
        .rounded_full()
        .bg(track_color())
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, _| {
            // Page toward the clicked position: map the click's fraction of
            // the track onto the content and center the viewport there.
            let b = click_handle.bounds();
            let len = f32::from(b.size.height) - insets * 2.;
            if len <= 0. {
                return;
            }
            let frac =
                ((f32::from(event.position.y) - f32::from(b.top()) - insets) / len).clamp(0., 1.);
            let viewport = f32::from(b.size.height);
            let target = frac * (max + viewport) - viewport / 2.;
            click_handle.set_offset(wgpui::point(px(0.), px(-target.clamp(0., max))));
        })
        .child(
            div()
                .id("scrollbar-thumb")
                .absolute()
                .top(px(thumb_y))
                .left_0()
                .w_full()
                .h(px(thumb_len))
                .rounded_full()
                .bg(thumb_color())
                .motion("scrollbar-thumb-motion")
                .duration(100.ms())
                .while_hovered(|s| s.bg(thumb_hover_color()))
                .child(div()),
        )
        .into_any_element()
}
