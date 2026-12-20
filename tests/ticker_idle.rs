//! A view holding motion elements is only redrawn while something animates.

mod common;

use std::{cell::Cell, rc::Rc};

use common::Harness;
use wgpui::{InteractiveElement, IntoElement, Styled, TestAppContext, div, px};
use wgpui_motion::prelude::*;

#[test]
fn idle_view_stops_being_redrawn() {
    let mut app = TestAppContext::single();
    let settles = Rc::new(Cell::new(0));
    let counter = settles.clone();
    let mut h = Harness::new(&mut app, move |step| {
        let counter = counter.clone();
        div()
            .id("box")
            .motion("box")
            .duration(60.ms())
            .h(px(10.))
            .w(px(if step % 2 == 0 { 100. } else { 200. }))
            .on_settle(move |_, _, _| counter.set(counter.get() + 1))
            .into_any_element()
    });

    let never_animated = h.run(240);
    println!("redraws in 240ms, never animated: {never_animated}");

    for step in 1..=2 {
        h.set_step(step);
        let animating = h.run(240);
        let after = h.run(240);
        println!("step {step}: redraws while animating: {animating}, in 240ms after: {after}");
        assert!(animating > 2, "the transition must still be driven");
        assert_eq!(after, 0, "redrawn after the animation finished");
        assert_eq!(settles.get(), step, "on_settle fires once per transition");
    }
    // A redraw for any other reason must not restart the ticker.
    h.set_step(2);
    let unrelated = h.run(240);
    println!("redraws in 240ms after an unrelated redraw: {unrelated}");
    assert_eq!(unrelated, 0, "a redraw at rest restarted the ticker");
    assert_eq!(never_animated, 0, "redrawn with nothing ever animating");
}
