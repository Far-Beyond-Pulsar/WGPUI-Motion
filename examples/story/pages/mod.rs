//! Page registry and per-page state for the story demo.
//!
//! Every page is a module under `pages/` exposing:
//! - a `XState` struct (persisted across page switches)
//! - an `impl Story` block with a `page_x(&mut self, cx) -> AnyElement`

pub mod buttons;
pub mod cards;
pub mod charts;
pub mod channels;
pub mod curves;
pub mod gradients;
pub mod inputs;
pub mod lists;
pub mod loaders;
pub mod modals;
pub mod navigation;
pub mod overview;
pub mod physics;
pub mod shadows;
pub mod springs;
pub mod theme;
pub mod timelines;
pub mod toasts;
pub mod tokens;
pub mod transitions;

use crate::Story;

/// Sidebar entries: (title, subtitle). Index == route id everywhere.
pub const PAGES: [(&str, &str); 20] = [
    ("Overview", "start here"),
    ("Transitions", "implicit, CSS-style"),
    ("Springs", "gesture physics"),
    ("Channels", "per-property timing"),
    ("Curves", "the easing zoo"),
    ("Timelines", "keyframe playground"),
    ("Buttons", "a button zoo"),
    ("Inputs", "form micro-interactions"),
    ("Lists", "animated rows"),
    ("Toasts", "stacked notifications"),
    ("Modals", "presence & overlays"),
    ("Navigation", "sliding indicators"),
    ("Cards", "hover & expand"),
    ("Charts", "springy data"),
    ("Loaders", "spinners & progress"),
    ("Physics", "mass & momentum"),
    ("Shadows", "layered elevation"),
    ("Gradients", "per-stop control"),
    ("Theme", "whole-palette morph"),
    ("Tokens", "design-token feels"),
];

/// All page states in one bundle; constructed once, so each page keeps its
/// state while you wander between pages.
pub struct PageStates {
    pub transitions: transitions::TransitionsState,
    pub springs: springs::SpringsState,
    pub channels: channels::ChannelsState,
    pub curves: curves::CurvesState,
    pub timelines: timelines::TimelinesState,
    pub buttons: buttons::ButtonsState,
    pub inputs: inputs::InputsState,
    pub lists: lists::ListsState,
    pub toasts: toasts::ToastsState,
    pub modals: modals::ModalsState,
    pub navigation: navigation::NavState,
    pub cards: cards::CardsState,
    pub charts: charts::ChartsState,
    pub physics: physics::PhysicsState,
    pub shadows: shadows::ShadowsState,
    pub gradients: gradients::GradientsState,
    pub theme: theme::ThemeState,
    pub tokens: tokens::TokensState,
}

impl Default for PageStates {
    fn default() -> Self {
        Self {
            transitions: Default::default(),
            springs: Default::default(),
            channels: Default::default(),
            curves: Default::default(),
            timelines: Default::default(),
            buttons: Default::default(),
            inputs: Default::default(),
            lists: Default::default(),
            toasts: Default::default(),
            modals: Default::default(),
            navigation: Default::default(),
            cards: Default::default(),
            charts: Default::default(),
            physics: Default::default(),
            shadows: Default::default(),
            gradients: Default::default(),
            theme: Default::default(),
            tokens: Default::default(),
        }
    }
}

/// Render the active page. Each arm forwards the matching state slice.
pub fn render_active(story: &mut Story, cx: &mut wgpui::Context<Story>) -> wgpui::AnyElement {
    match story.active {
        0 => overview::page(story, cx),
        1 => transitions::page(story, cx),
        2 => springs::page(story, cx),
        3 => channels::page(story, cx),
        4 => curves::page(story, cx),
        5 => timelines::page(story, cx),
        6 => buttons::page(story, cx),
        7 => inputs::page(story, cx),
        8 => lists::page(story, cx),
        9 => toasts::page(story, cx),
        10 => modals::page(story, cx),
        11 => navigation::page(story, cx),
        12 => cards::page(story, cx),
        13 => charts::page(story, cx),
        14 => loaders::page(story, cx),
        15 => physics::page(story, cx),
        16 => shadows::page(story, cx),
        17 => gradients::page(story, cx),
        18 => theme::page(story, cx),
        19 => tokens::page(story, cx),
        _ => overview::page(story, cx),
    }
}
