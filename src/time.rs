use std::time::Duration;

/// Ergonomic duration constructors, web-style.
///
/// ```
/// use wgpui_motion::prelude::*;
/// let d = 250.ms();
/// ```
pub trait DurationExt {
    /// Milliseconds.
    fn ms(self) -> Duration;
    /// Milliseconds (alias of [`DurationExt::ms`]).
    fn millis(self) -> Duration;
    /// Seconds.
    fn seconds(self) -> Duration;
}

impl DurationExt for u64 {
    fn ms(self) -> Duration {
        Duration::from_millis(self)
    }

    fn millis(self) -> Duration {
        Duration::from_millis(self)
    }

    fn seconds(self) -> Duration {
        Duration::from_secs(self)
    }
}

impl DurationExt for f32 {
    fn ms(self) -> Duration {
        Duration::from_secs_f32(self / 1000.)
    }

    fn millis(self) -> Duration {
        Duration::from_secs_f32(self / 1000.)
    }

    fn seconds(self) -> Duration {
        Duration::from_secs_f32(self)
    }
}
