use std::{
    collections::HashMap,
    sync::{
        LazyLock, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use wgpui::{App, EntityId};

/// Ref-counted animation activity per owning view.
static OWNERS: LazyLock<Mutex<HashMap<EntityId, usize>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Guards single startup of the ticker task.
static STARTED: AtomicBool = AtomicBool::new(false);

const ACTIVE_FRAME_INTERVAL: Duration = Duration::from_millis(8);
const IDLE_POLL_INTERVAL: Duration = Duration::from_millis(32);

pub(crate) fn register(owner: EntityId, delta: isize) {
    let mut owners = OWNERS.lock().unwrap();
    if delta >= 0 {
        *owners.entry(owner).or_insert(0) += delta as usize;
    } else if let Some(count) = owners.get_mut(&owner) {
        *count = count.saturating_sub(-delta as usize);
        if *count == 0 {
            owners.remove(&owner);
        }
    }
}

fn snapshot() -> Vec<EntityId> {
    OWNERS.lock().unwrap().keys().copied().collect()
}

/// Start the global animation ticker exactly once per process.
///
/// While any motion is alive it wakes **only the views that own animating
/// elements** by notifying their entities at ~120 Hz — the same mechanism
/// WGPUI's own animation support uses — guaranteeing layout re-runs even
/// under retained rendering. When nothing animates it drops to a cheap idle
/// poll that performs no work at all.
pub(crate) fn ensure_started(cx: &mut App) {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }

    cx.spawn(async move |cx| {
        loop {
            if snapshot().is_empty() {
                cx.background_executor()
                    .timer(IDLE_POLL_INTERVAL)
                    .await;
                continue;
            }

            cx.background_executor()
                .timer(ACTIVE_FRAME_INTERVAL)
                .await;

            let owners = snapshot();
            if owners.is_empty() {
                continue;
            }

            let _ = cx.update(|app| {
                for owner in owners {
                    app.notify(owner);
                }
            });
        }
    })
    .detach();
}
