//! Everything you need in one `use`:
//!
//! ```
//! use wgpui_motion::prelude::*;
//! ```

pub use crate::{
    Axis, Channel, ColorChannel, ColorSlot, Corner, Edge, Scalar, Unit, Value, ValueMap,
    blend_scalar,
    easing::{
        Easing, back_in, back_in_out, back_out, bounce_in, bounce_in_out, bounce_out, circ_in,
        circ_in_out, circ_out, cubic_bezier, cubic_in, cubic_in_out, cubic_out, ease_in,
        ease_in_out, ease_out, elastic_in, elastic_in_out, elastic_out, expo_in, expo_in_out,
        expo_out, linear, quad_in, quad_in_out, quad_out, quart_in, quart_in_out, quart_out,
        quint_in, quint_in_out, quint_out, sine_in, sine_in_out, sine_out,
    },
    effects::{
        Delay, Effect, Forever, LoopMode, Progress, Repeated, Sequence, Springy, Timeline,
        TimelineEffect, Tween,
    },
    motion::{Motion, MotionExt},
    params::{
        ColorParams, LayoutParams, Params, RadiusParams, ShadowAt, ShadowParams, SpacingParams,
        StopAt, TextParams, VisualParams,
    },
    presets,
    spring::Spring,
    time::DurationExt,
    tokens::MotionToken,
    transition::{Timing, Transition},
};

pub use std::time::Duration;

pub use wgpui::{px, rems};
