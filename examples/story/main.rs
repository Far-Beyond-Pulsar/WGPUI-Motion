//! wgpui-motion — the story demo.
//!
//! A complete application shell: a collapsible, scrollable sidebar whose
//! selection indicator chases the active page on a spring, and a scrolling
//! content panel with a custom-drawn scrollbar. Twenty pages tour the whole
//! library.

mod pages;
mod scrollbar;
mod shared;
mod shell;

use wgpui::{
    App, Application, Bounds, IntoElement, Render, ScrollHandle, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, size,
};

pub struct Story {
    /// Active route (index into `pages::PAGES`).
    pub active: usize,
    pub sidebar_open: bool,
    pub sidebar_scroll: ScrollHandle,
    pub content_scroll: ScrollHandle,
    pub pages: pages::PageStates,
}

impl Default for Story {
    fn default() -> Self {
        Self {
            active: 0,
            sidebar_open: true,
            sidebar_scroll: ScrollHandle::new(),
            content_scroll: ScrollHandle::new(),
            pages: Default::default(),
        }
    }
}

impl Render for Story {
    fn render(&mut self, _window: &mut Window, cx: &mut wgpui::Context<Self>) -> impl IntoElement {
        div()
            .id("story-root")
            .size_full()
            .flex()
            .bg(shared::BG)
            .text_color(shared::TEXT)
            .font_family(".SystemUIFont")
            .child(self.render_sidebar(cx))
            .child(self.render_main(cx))
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(960.), px(680.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Story::default()),
        )
        .expect("failed to open window");

        cx.activate(true);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
    });
}
