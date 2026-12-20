use std::{cell::Cell, rc::Rc, thread, time::Duration};

use wgpui::{
    AnyElement, Context, Entity, IntoElement, ParentElement, Render, TestAppContext,
    VisualTestContext, Window, div,
};

type Build = Box<dyn Fn(u32) -> AnyElement>;

/// A view that counts its renders. `step` selects what `build` draws.
pub struct Probe {
    pub step: u32,
    renders: Rc<Cell<usize>>,
    build: Build,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders.set(self.renders.get() + 1);
        div().child((self.build)(self.step))
    }
}

pub struct Harness<'a> {
    pub cx: &'a mut VisualTestContext,
    view: Entity<Probe>,
    renders: Rc<Cell<usize>>,
}

impl<'a> Harness<'a> {
    pub fn new(app: &'a mut TestAppContext, build: impl Fn(u32) -> AnyElement + 'static) -> Self {
        let renders = Rc::new(Cell::new(0));
        let counter = renders.clone();
        let (view, cx) = app.add_window_view(move |_, _| Probe {
            step: 0,
            renders: counter,
            build: Box::new(build),
        });
        Self { cx, view, renders }
    }

    pub fn set_step(&mut self, step: u32) {
        self.view.update(self.cx, |probe, cx| {
            probe.step = step;
            cx.notify();
        });
        self.cx.run_until_parked();
    }

    /// Run for `ms`, moving the executor clock (ticker) and the wall clock
    /// (animation time) together. Returns how often the view rendered.
    pub fn run(&mut self, ms: u64) -> usize {
        let before = self.renders.get();
        for _ in 0..ms / 8 {
            thread::sleep(Duration::from_millis(8));
            self.cx.executor().advance_clock(Duration::from_millis(8));
            self.cx.run_until_parked();
        }
        self.renders.get() - before
    }
}
