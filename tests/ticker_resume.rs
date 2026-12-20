//! Animations restarted after an idle stretch behave as if the view had been
//! redrawn all along: springs start at rest, replays start at the first key.

mod common;

use common::Harness;
use wgpui::{InteractiveElement, IntoElement, ParentElement, Styled, TestAppContext, div, px};
use wgpui_motion::prelude::*;

#[test]
fn restarting_after_idle_has_no_stale_velocity_or_time() {
    let mut app = TestAppContext::single();
    let mut h = Harness::new(&mut app, |step| {
        // Tween out, then spring back.
        let transition = if step >= 2 {
            Transition::spring(Spring::STIFF)
        } else {
            Transition::default().curve(Easing::Linear)
        };
        let sprung = div()
            .id("sprung")
            .debug_selector(|| "sprung".into())
            .motion("sprung")
            .transition(transition)
            .h(px(10.))
            .w(px(match step {
                0 => 100.,
                1 => 200.,
                _ => 190.,
            }));
        let replayed = div()
            .id("replayed")
            .debug_selector(|| "replayed".into())
            .motion("replayed")
            .h(px(10.))
            .w(px(50.))
            .timeline(
                Timeline::new(100.ms())
                    .curve(Easing::Linear)
                    .key(0.0, Params::new().width_px(0.))
                    .key(1.0, Params::new().width_px(300.)),
            )
            .replay_timeline_when(step == 3);
        div().child(sprung).child(replayed).into_any_element()
    });
    let width = |h: &mut Harness, name: &'static str| {
        f32::from(h.cx.debug_bounds(name).expect("painted").size.width)
    };

    h.run(160);
    h.set_step(1);
    h.run(400);
    assert_eq!(width(&mut h, "sprung"), 200.);

    h.set_step(2);
    let mut widest = width(&mut h, "sprung");
    for _ in 0..8 {
        h.run(8);
        widest = widest.max(width(&mut h, "sprung"));
    }
    println!("widest frame of the spring from 200 back to 190: {widest}");
    assert!(
        widest <= 200.,
        "spring inherited the finished tween's velocity"
    );
    h.run(1200);

    h.set_step(3);
    let first = width(&mut h, "replayed");
    println!("first frame of the replayed timeline: {first}");
    assert!(first < 30., "replay skipped ahead by the idle gap");
}
