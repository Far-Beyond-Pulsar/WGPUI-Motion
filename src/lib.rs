//! # wgpui-motion
//!
//! A complete motion system for WGPUI, redesigned around the models of the
//! best web animation frameworks — CSS transitions, Framer Motion and
//! react-spring — rebuilt as a modular effects architecture.
//!
//! ## Architecture
//!
//! Everything animation does is manipulating numbers. The crate therefore has
//! three clean layers:
//!
//! 1. **Substrate** ([`value`], [`params`]) — every animatable style number
//!    has an address ([`Scalar`]); multi-number properties expose their
//!    sub-fields individually, web-style. [`Params`] is the portable unit
//!    every effect speaks.
//! 2. **Effects** ([`effects`]) — independent, composable modules that adjust
//!    values over time: [`Tween`], [`Springy`] (per-scalar springs with
//!    velocity-preserving retargets), [`Timeline`] (keyframes), plus
//!    combinators like [`Delay`], [`Forever`] and [`Repeated`]. Effects are
//!    pure and testable without any UI.
//! 3. **Orchestration** ([`motion`]) — the [`Motion`](crate::Motion) element
//!    diffs style targets between renders, classifies changes into timing
//!    channels and hands each group to an effect.
//!
//! ## Implicit transitions (CSS-style)
//!
//! ```ignore
//! use wgpui_motion::prelude::*;
//!
//! div()
//!     .id("panel")
//!     .motion("panel")
//!     .duration(240.ms())
//!     .curve(ease_out())
//!     .when(open, |m| m.variant_when(true, |s| s.w(relative(0.3))))
//!     .unless(open, |m| m.variant_when(true, |s| s.w(px(48.))))
//! ```
//!
//! ## Gestures & variants
//!
//! ```ignore
//! div().id("card").motion("card")
//!     .transition(Transition::spring(Spring::snappy()))
//!     .base(|s| s.bg(rgb(0x181820)).rounded_lg())
//!     .while_hovered(|s| s.bg(rgb(0x22222e)))
//!     .while_pressed(|s| s.opacity(0.85))
//! ```
//!
//! ## Keyframes
//!
//! ```ignore
//! spinner.motion("spin")
//!     .timeline(Timeline::new(900.ms()).looping()
//!         .key(0.0, Params::new().opacity(0.25))
//!         .key(0.5, Params::new().opacity(1.0))
//!         .key(1.0, Params::new().opacity(0.25)))
//! ```
//!
//! ## Exit animations (AnimatePresence-style)
//!
//! Keep an element mounted while it animates out; the completion callback
//! fires once everything has settled, and *that* is when you remove it from
//! your model:
//!
//! ```ignore
//! div().id("toast").motion("toast")
//!     .exit_when(leaving, |s| s.opacity(0.).h(px(0.)).mt(px(-4.)))
//!     .on_exit_complete(cx.listener(move |this, _: &(), window, cx| {
//!         this.toasts.remove(i);
//!         cx.notify();
//!     }))
//! ```

pub mod bridge;
mod easing;
mod effects;
mod gesture;
mod motion;
pub mod params;
pub mod presets;
mod spring;
mod ticker;
mod time;
mod tokens;
mod transition;
mod value;

pub mod prelude;

pub use easing::Easing;
pub use effects::{
    Delay, Effect, Forever, LoopMode, Progress, Repeated, Sequence, Springy, Timeline,
    TimelineEffect, Tween,
};
pub use motion::{Motion, MotionExt};
pub use spring::Spring;
pub use time::DurationExt;
pub use tokens::MotionToken;
pub use transition::{Timing, Transition};
pub use value::{
    Axis, Channel, ColorChannel, ColorSlot, Corner, Edge, Scalar, Unit, Value, ValueMap,
    blend_scalar,
};
