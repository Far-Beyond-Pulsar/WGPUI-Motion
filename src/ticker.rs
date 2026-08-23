use std::{
    sync::{
        LazyLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};

use wgpui::App;

/// Number of elements currently driving effects.
static ACTIVE: AtomicUsize = AtomicUsize::new(0);

/// Guards single startup of the ticker task.
static STARTED: AtomicBool = AtomicBool::new(false);

const ACTIVE_FRAME_INTERVAL: Duration = Duration::from_millis(8);
const IDLE_POLL_INTERVAL: Duration = Duration::from_millis(32);
/// Consecutive quiet intervals before the ticker drops back to idle polling.
const QUIET_FRAMES_BEFORE_IDLE: u8 = 6;

pub(crate) fn register(delta: isize) {
    if delta >= 0 {
        ACTIVE.fetch_add(delta as usize, Ordering::Relaxed);
    } else {
        ACTIVE.fetch_sub((-delta) as usize, Ordering::Relaxed);
    }
}

fn active_count() -> usize {
    ACTIVE.load(Ordering::Relaxed)
}

/// Start the global animation ticker exactly once per process.
///
/// While anything is animating it wakes the window tree at ~120Hz; when the
/// last effect settles it drops to a cheap idle poll. This keeps motion
/// running regardless of whether retained rendering re-enters element layout
/// on raw animation frames.
pub(crate) fn ensure_started(cx: &mut App) {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }

    cx.spawn(async move |cx| {
        loop {
            if active_count() == 0 {
                cx.background_executor()
                    .timer(IDLE_POLL_INTERVAL)
                    .await;
                continue;
            }

            let mut quiet_frames: u8 = 0;
            while quiet_frames < QUIET_FRAMES_BEFORE_IDLE {
                cx.background_executor()
                    .timer(ACTIVE_FRAME_INTERVAL)
                    .await;

                if active_count() == 0 {
                    quiet_frames += 1;
                } else {
                    quiet_frames = 0;
                }

                let _ = cx.update(|cx| cx.refresh_windows());
            }
        }
    })
    .detach();
}
