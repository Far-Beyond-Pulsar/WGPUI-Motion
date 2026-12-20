//! An element removed mid-animation no longer drives redraws.

mod common;

use common::Harness;
use wgpui::{InteractiveElement, IntoElement, Styled, TestAppContext, div, px};
use wgpui_motion::prelude::*;

#[test]
fn removed_element_stops_driving_redraws() {
    let mut app = TestAppContext::single();
    let mut h = Harness::new(&mut app, |step| {
        if step == 2 {
            return div().into_any_element();
        }
        div()
            .id("box")
            .motion("box")
            .duration(60.seconds())
            .h(px(10.))
            .w(px(if step == 0 { 100. } else { 200. }))
            .into_any_element()
    });

    h.set_step(1);
    let animating = h.run(160);
    h.set_step(2);
    let after = h.run(240);
    println!("redraws while animating (160ms): {animating}, in 240ms after removal: {after}");
    assert!(animating > 2, "the transition must be driven");
    assert_eq!(after, 0, "the removed element is still registered");
}
