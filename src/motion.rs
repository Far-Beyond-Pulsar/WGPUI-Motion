use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use wgpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, MouseButton, ParentElement, Pixels, Refineable,
    StatefulInteractiveElement, StyleRefinement, Styled, Window,
};

use crate::{
    bridge::{apply_values, changed_channels, decompose},
    effects::{Delay, Effect, Progress, Springy, TimelineEffect, Tween},
    gesture as gesture_store,
    params::Params,
    transition::Transition,
    value::{Scalar, Channel, ValueMap},
};

const MAX_FRAME_DELTA: Duration = Duration::from_millis(33);

type StyleFn = Rc<dyn Fn(StyleRefinement) -> StyleRefinement>;

fn apply_overlay(target: &mut StyleRefinement, overlay: &StyleFn) {
    let patch = (overlay)(StyleRefinement::default());
    target.refine(&patch);
}

/// One running effect bound to a timing channel.
struct Running {
    channel: Channel,
    effect: Box<dyn Effect>,
    /// Freshly spawned effects skip their first tick so they never inherit
    /// the idle gap that preceded their spawn frame.
    fresh: bool,
}

/// Bookkeeping persisted across frames in the element's own state slot.
struct MotionState {
    initialized: bool,
    prev_targets: ValueMap,
    running: Vec<Running>,
    /// The decomposed last *painted* style — the true launch point for any
    /// new effect, including values that were plain-styled and never animated.
    displayed_values: ValueMap,
    /// The displayed snapshot from one frame ago, for velocity estimation.
    previous_displayed_values: ValueMap,
    frame_delta: Duration,
    playback: Option<(TimelineEffect, bool)>,
    last_replay_cond: Option<bool>,
    last_tick: Instant,
    /// The view that owns this element — the ticker notifies it to keep
    /// frames flowing.
    owner: Option<wgpui::EntityId>,
    /// How many active slots this element currently has registered with the
    /// global ticker.
    registered: usize,
}

impl MotionState {
    fn new(now: Instant) -> Self {
        Self {
            initialized: false,
            prev_targets: ValueMap::new(),
            running: Vec::new(),
            displayed_values: ValueMap::new(),
            previous_displayed_values: ValueMap::new(),
            frame_delta: Duration::ZERO,
            playback: None,
            last_replay_cond: None,
            last_tick: now,
            owner: None,
            registered: 0,
        }
    }

    fn velocity_of(&self, scalar: Scalar) -> f32 {
        let dt = self.frame_delta.as_secs_f32().max(1. / 240.);
        match (
            self.displayed_values.get(scalar),
            self.previous_displayed_values.get(scalar),
        ) {
            (Some(now_v), Some(prev_v)) if now_v.unit == prev_v.unit => {
                ((now_v.amount - prev_v.amount) / dt).clamp(-4000., 4000.)
            }
            _ => 0.,
        }
    }

    fn velocities_for(&self, scalars: &[Scalar]) -> Vec<(Scalar, f32)> {
        scalars
            .iter()
            .map(|s| (*s, self.velocity_of(*s)))
            .collect()
    }

    fn spawn(
        &mut self,
        channel: Channel,
        scalars: &[Scalar],
        target_values: &ValueMap,
        transition: &Transition,
    ) {
        let mut subset = ValueMap::new();
        for scalar in scalars {
            if let Some(value) = target_values.get(*scalar) {
                subset.set(*scalar, value);
            }
        }
        let timing = transition.timing_for(channel);
        let to_params = Params::from_values(subset);

        let effect: Box<dyn Effect> = match timing.spring {
            Some(spring) => {
                let velocities = self.velocities_for(scalars);
                Box::new(Springy::with_velocities(
                    &self.displayed_values,
                    to_params,
                    spring,
                    &velocities,
                ))
            }
            None => {
                let tween = Tween::new(
                    &self.displayed_values,
                    to_params,
                    timing.duration,
                    timing.easing.clone(),
                );
                if timing.delay > Duration::ZERO {
                    Box::new(Delay::new(timing.delay, tween))
                } else {
                    Box::new(tween)
                }
            }
        };

        self.running.push(Running {
            channel,
            effect,
            fresh: true,
        });
    }
}

/// A motion wrapper that animates any WGPUI element.
///
/// Created via [`MotionExt::motion`]. Style the wrapper itself as usual —
/// every numeric change between renders is detected, classified by channel
/// and handed to an independent effect that carries it to the new value.
pub struct Motion<E> {
    id: ElementId,
    child: Option<E>,
    style: StyleRefinement,
    base: Option<StyleFn>,
    enter: Option<StyleFn>,
    variants: Vec<(bool, StyleFn)>,
    hover_overlay: Option<StyleFn>,
    pressed_overlay: Option<StyleFn>,
    transition: Option<Transition>,
    timeline: Option<crate::effects::Timeline>,
    replay_cond: Option<bool>,
}

impl<E> Motion<E>
where
    E: IntoElement + 'static,
{
    /// Wrap `child`, tracking its style under `id`.
    pub fn new(id: impl Into<ElementId>, child: E) -> Self {
        Self {
            id: id.into(),
            child: Some(child),
            style: StyleRefinement::default(),
            base: None,
            enter: None,
            variants: Vec::new(),
            hover_overlay: None,
            pressed_overlay: None,
            transition: None,
            timeline: None,
            replay_cond: None,
        }
    }

    /// A dynamic base layer applied over the wrapper's own styling each frame.
    pub fn base(mut self, f: impl Fn(StyleRefinement) -> StyleRefinement + 'static) -> Self {
        self.base = Some(Rc::new(f));
        self
    }

    /// The initial style used only for the first frame, letting the element
    /// animate *into* its real target on mount.
    pub fn enter(mut self, f: impl Fn(StyleRefinement) -> StyleRefinement + 'static) -> Self {
        self.enter = Some(Rc::new(f));
        self
    }

    /// A conditional variant overlay. Whenever `condition` is true at render
    /// time, the overlay applies to the target and animates toward; when false,
    /// the previous look is restored — both automatically.
    pub fn variant_when(
        mut self,
        condition: bool,
        f: impl Fn(StyleRefinement) -> StyleRefinement + 'static,
    ) -> Self {
        self.variants.push((condition, Rc::new(f)));
        self
    }

    /// Set the transition specification (timing, easing/springs, channels).
    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = Some(transition);
        self
    }

    /// Shorthand: duration of the default ease-out transition.
    pub fn duration(mut self, duration: Duration) -> Self {
        let spec = self.transition.get_or_insert_with(Transition::default);
        spec.primary.duration = duration;
        self
    }

    /// Shorthand: easing curve of the default transition.
    pub fn curve(mut self, curve: impl Into<crate::easing::Easing>) -> Self {
        let curve = curve.into();
        let spec = self.transition.get_or_insert_with(Transition::default);
        spec.primary.easing = curve;
        self
    }

    /// Delay before transitions start.
    pub fn delay(mut self, delay: Duration) -> Self {
        let spec = self.transition.get_or_insert_with(Transition::default);
        spec.primary.delay = delay;
        self
    }

    /// Attach a keyframe [`Timeline`] that plays once when the element mounts.
    pub fn timeline(mut self, timeline: crate::effects::Timeline) -> Self {
        self.timeline = Some(timeline);
        self
    }

    /// Restart the attached timeline whenever `condition` flips from false to
    /// true between renders.
    pub fn replay_timeline_when(mut self, condition: bool) -> Self {
        self.replay_cond = Some(condition);
        self
    }
}

impl<E> Motion<E>
where
    E: IntoElement + ParentElement + 'static,
{
    /// Add a child element, forwarding into the wrapped element.
    ///
    /// Lets content be declared after the `.motion(...)` wrap:
    ///
    /// ```ignore
    /// div().id("btn").motion("btn").duration(150.ms())
    ///     .child("Save")
    /// ```
    pub fn child(mut self, child: impl IntoElement) -> Self {
        if let Some(inner) = self.child.take() {
            self.child = Some(inner.child(child.into_any_element()));
        }
        self
    }

    /// Add multiple child elements.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl IntoElement>,
    ) -> Self {
        if let Some(inner) = self.child.take() {
            let any = children
                .into_iter()
                .map(IntoElement::into_any_element)
                .collect::<Vec<_>>();
            self.child = Some(inner.children(any));
        }
        self
    }
}

impl<E> Motion<E>
where
    E: IntoElement + InteractiveElement + 'static,
{
    /// Overlay applied while the pointer is down inside the element —
    /// Framer Motion's `whileTap`.
    pub fn while_pressed(mut self, f: impl Fn(StyleRefinement) -> StyleRefinement + 'static) -> Self {
        self.pressed_overlay = Some(Rc::new(f));
        let press_id = self.id.clone();
        let release_id = self.id.clone();
        let release_out_id = self.id.clone();
        if let Some(child) = self.child.take() {
            self.child = Some(
                child
                    .on_mouse_down(MouseButton::Left, move |_, window, _| {
                        gesture_store::set_pressed(&press_id, true);
                        window.refresh();
                    })
                    .on_mouse_up(MouseButton::Left, move |_, window, _| {
                        gesture_store::set_pressed(&release_id, false);
                        window.refresh();
                    })
                    .on_mouse_up_out(MouseButton::Left, move |_, window, _| {
                        gesture_store::set_pressed(&release_out_id, false);
                        window.refresh();
                    }),
            );
        }
        self
    }
}

impl<E> Motion<E>
where
    E: IntoElement + StatefulInteractiveElement + 'static,
{
    /// Overlay applied while hovered — Framer Motion's `whileHover`.
    pub fn while_hovered(mut self, f: impl Fn(StyleRefinement) -> StyleRefinement + 'static) -> Self {
        self.hover_overlay = Some(Rc::new(f));
        let enter_id = self.id.clone();
        let exit_id = self.id.clone();
        if let Some(child) = self.child.take() {
            self.child = Some(child.on_hover(move |hovered, window, _| {
                if *hovered {
                    gesture_store::set_hover(&enter_id, true);
                } else {
                    gesture_store::set_hover(&exit_id, false);
                    gesture_store::set_pressed(&exit_id, false);
                }
                window.refresh();
            }));
        }
        self
    }
}

impl<E> Styled for Motion<E> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<E> IntoElement for Motion<E>
where
    E: IntoElement + Styled + 'static,
{
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl<E> Element for Motion<E>
where
    E: IntoElement + Styled + 'static,
{
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let now = Instant::now();

        let id = self.id.clone();
        let own_style = self.style.clone();
        let base = self.base.clone();
        let enter = self.enter.clone();
        let variants = self.variants.clone();
        let hover_overlay = self.hover_overlay.clone();
        let pressed_overlay = self.pressed_overlay.clone();
        let transition = self.transition.clone().unwrap_or_default();
        let timeline = self.timeline.clone();
        let replay_cond = self.replay_cond;

        crate::ticker::ensure_started(cx);

        window.with_element_state(global_id.unwrap(), |state, window| {
            let rem = f32::from(window.rem_size());
            let mut st = state.unwrap_or_else(|| MotionState::new(now));
            if st.owner.is_none() {
                st.owner = Some(window.current_view());
            }

            // 1. Resolve this frame's target refinement.
            //
            // Start from the child's *current* styling so everything chained
            // before `.motion(...)` participates in diffing; Motion's own
            // style, then base/variant/gesture overlays refine on top.
            let mut child = self.child.take().expect("element requested twice");
            let mut target = child.style().clone();
            target.refine(&own_style);
            if let Some(base) = &base {
                apply_overlay(&mut target, base);
            }
            for (condition, overlay) in &variants {
                if *condition {
                    apply_overlay(&mut target, overlay);
                }
            }
            if let Some(overlay) = &hover_overlay {
                if gesture_store::get(&id).hover {
                    apply_overlay(&mut target, overlay);
                }
            }
            if let Some(overlay) = &pressed_overlay {
                if gesture_store::get(&id).pressed {
                    apply_overlay(&mut target, overlay);
                }
            }

            // 2. Diff scalar targets and (re)spawn effects per channel.
            let target_values = decompose(&target, rem);

            if !st.initialized {
                st.initialized = true;

                let mut entered = target.clone();
                if let Some(enter) = &enter {
                    apply_overlay(&mut entered, enter);
                }
                let initial_values = decompose(&entered, rem);

                // Seed the painted-state tracker with the enter pose so any
                // entrance effects launch from it.
                st.displayed_values = initial_values.clone();

                let changes = changed_channels(&initial_values, &target_values);
                for (channel, scalars) in changes {
                    st.spawn(channel, &scalars, &target_values, &transition);
                }

                if let Some(timeline) = &timeline {
                    st.playback = Some((TimelineEffect::new(timeline.clone()), true));
                }
            } else {
                for (channel, scalars) in changed_channels(&st.prev_targets, &target_values) {
                    st.running.retain(|r| r.channel != channel);
                    st.spawn(channel, &scalars, &target_values, &transition);
                }
            }
            st.prev_targets = target_values.clone();

            if let Some(cond) = replay_cond {
                if cond && st.last_replay_cond == Some(false) {
                    if let Some(timeline) = &timeline {
                        st.playback = Some((TimelineEffect::new(timeline.clone()), true));
                    }
                }
                st.last_replay_cond = Some(cond);
            }

            // 3. Advance every effect and compose output over the target.
            let dt = (now - st.last_tick).min(MAX_FRAME_DELTA);
            st.last_tick = now;
            st.frame_delta = dt;
            st.previous_displayed_values = st.displayed_values.clone();

            let mut frame_out = ValueMap::new();
            let mut animating = false;
            let mut finished = Vec::new();
            for (index, running) in st.running.iter_mut().enumerate() {
                if running.fresh {
                    // Emit the effect's starting pose on its spawn frame so
                    // the first painted frame is the *from* state.
                    running.fresh = false;
                    running.effect.tick(Duration::ZERO, &mut frame_out);
                    animating = true;
                    continue;
                }
                if running.effect.tick(dt, &mut frame_out) == Progress::Active {
                    animating = true;
                } else {
                    finished.push(index);
                }
            }
            for index in finished.iter().rev() {
                st.running.remove(*index);
            }

            if let Some((playback, active)) = &mut st.playback {
                if *active {
                    if playback.tick(dt, &mut frame_out) == Progress::Active {
                        animating = true;
                    } else {
                        *active = false;
                    }
                }
            }

            // 4. Snap discrete fields to target, then overlay animated values.
            let mut shown = target;
            apply_values(&mut shown, &frame_out);

            if std::env::var("WGPUI_MOTION_DEBUG").is_ok()
                && !frame_out.is_empty()
                && let Some((scalar, value)) = frame_out.iter().next()
            {
                eprintln!(
                    "[motion-probe] id={:?} scalar={scalar:?} amount={:.4} running={}",
                    self.id,
                    value.amount,
                    st.running.len()
                );
            }
            // Track the true painted state; this is where future effects
            // launch from, so plain-styled properties animate correctly too.
            st.displayed_values = decompose(&shown, rem);

            child.style().refine(&shown);
            let mut element = child.into_any_element();
            let layout_id = element.request_layout(window, cx);

            if animating || !st.running.is_empty() {
                window.request_animation_frame();
            }

            // Keep the global ticker's view of how much this element is
            // driving in sync.
            let active_now = (!st.running.is_empty()
                || st.playback.as_ref().is_some_and(|(_, active)| *active))
                as usize;
            if let Some(owner) = st.owner {
                crate::ticker::register(owner, active_now as isize - st.registered as isize);
            }
            st.registered = active_now;

            ((layout_id, element), st)
        })
    }

    fn prepaint(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        _prepaint_state: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

/// Turn any element into an animated one.
pub trait MotionExt: IntoElement + 'static {
    /// Wrap this element with motion tracking under a unique id.
    ///
    /// ```ignore
    /// div().id("btn").motion("btn").duration(200.ms())
    /// ```
    fn motion(self, id: impl Into<ElementId>) -> Motion<Self>
    where
        Self: Sized,
    {
        Motion::new(id, self)
    }
}

impl<T: IntoElement + 'static> MotionExt for T {}
