use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

use wgpui::ElementId;

#[derive(Clone, Copy)]
pub(crate) struct Gesture {
    pub hover: bool,
    pub pressed: bool,
    touched: Instant,
}

impl Default for Gesture {
    fn default() -> Self {
        Self {
            hover: false,
            pressed: false,
            touched: Instant::now(),
        }
    }
}

static GESTURES: LazyLock<Mutex<HashMap<ElementId, Gesture>>> = LazyLock::new(|| {
    Mutex::new(HashMap::new())
});

const GC_THRESHOLD: usize = 1024;
const GC_IDLE: Duration = Duration::from_secs(300);

fn sweep(map: &mut HashMap<ElementId, Gesture>) {
    let cutoff = Instant::now() - GC_IDLE;
    map.retain(|_, g| g.touched > cutoff);
}

pub(crate) fn get(id: &ElementId) -> Gesture {
    let mut map = GESTURES.lock().unwrap();
    if let Some(g) = map.get_mut(id) {
        g.touched = Instant::now();
        *g
    } else {
        Gesture::default()
    }
}

fn update(id: &ElementId, f: impl FnOnce(&mut Gesture)) {
    let mut map = GESTURES.lock().unwrap();
    if map.len() >= GC_THRESHOLD {
        sweep(&mut map);
    }
    let entry = map.entry(id.clone()).or_default();
    f(entry);
    entry.touched = Instant::now();
}

pub(crate) fn set_hover(id: &ElementId, hover: bool) {
    update(id, |g| g.hover = hover);
}

pub(crate) fn set_pressed(id: &ElementId, pressed: bool) {
    update(id, |g| g.pressed = pressed);
}
