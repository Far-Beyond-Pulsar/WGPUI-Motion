use std::{rc::Rc, time::Duration};

use web_time::Instant;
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
    ticker::Activity,
    transition::Transition,
    value::{Channel, Scalar, ValueMap},
};

const MAX_FRAME_DELTA: Duration = Duration::from_millis(33);

type StyleFn = Rc<dyn Fn(StyleRefinement) -> StyleRefinement>;

/// A completion callback. Shaped like a GPUI listener with a unit event so
/// `cx.listener(...)` closures drop straight in:
///
/// ```ignore
/// .on_exit_complete(cx.listener(|this, _: &(), window, cx| { /* ... */ }))
/// ```
type NotifyFn = Rc<dyn Fn(&(), &mut Window, &mut App)>;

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

/// Pure settle/exit watcher — the AnimatePresence-style lifecycle state.
///
/// Observes "is anything animating" and the user's `exiting` condition each
/// frame and reports which completion callbacks should fire:
///
/// - [`Watch::Settle`] fires on every non-zero → zero animation transition.
/// - [`Watch::ExitComplete`] fires once after an exit has settled; arming
///   happens on the false → true edge of `exiting`, and flipping back before
///   settling cancels the pending fire.
#[derive(Default)]
struct ExitWatch {
    was_animating: bool,
    last_exiting: Option<bool>,
    armed: bool,
    fired: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Watch {
    settle: bool,
    exit_complete: bool,
}

impl ExitWatch {
    /// Fold one frame of observations; returns the callbacks to fire.
    fn observe(&mut self, animating: bool, exiting: Option<bool>) -> Watch {
        let mut out = Watch {
            settle: false,
            exit_complete: false,
        };

        if let Some(exiting) = exiting {
            if exiting && self.last_exiting != Some(true) {
                self.armed = true;
                self.fired = false;
            }
            if !exiting && !self.fired {
                // Came back before settling — cancel the pending exit.
                self.armed = false;
            }
            self.last_exiting = Some(exiting);
        }

        if self.was_animating && !animating {
            out.settle = true;
        }

        if self.armed && !self.fired && !animating {
            self.fired = true;
            self.armed = false;
            out.exit_complete = true;
        }

        self.was_animating = animating;
        out
    }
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
    /// Final pose of the last completed finite timeline, applied every frame
    /// (fill-forwards). Without it, a timeline that ends somewhere other than
    /// the natural target — a countdown bar at width 0, for example — snaps
    /// back to the target the instant its effect stops running.
    playback_hold: ValueMap,
    last_replay_cond: Option<bool>,
    last_tick: Instant,
    /// The view that owns this element — the ticker notifies it to keep
    /// frames flowing.
    owner: Option<wgpui::EntityId>,
    /// Held while this element is animating; keeps the ticker waking `owner`.
    activity: Option<Activity>,
    /// Settle/exit completion lifecycle.
    watch: ExitWatch,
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
            playback_hold: ValueMap::new(),
            last_replay_cond: None,
            last_tick: now,
            owner: None,
            activity: None,
            watch: ExitWatch::default(),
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
        scalars.iter().map(|s| (*s, self.velocity_of(*s))).collect()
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
        let retired: Vec<Scalar> = subset.iter().map(|(scalar, _)| scalar).collect();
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

        // A newly spawned effect takes ownership of its scalars: retire them
        // from any timeline fill-forward hold so the hold can never resurrect
        // stale values over a deliberate retarget (e.g. a variant dimming an
        // element whose entrance timeline finished at full opacity).
        if !retired.is_empty() {
            let mut hold = std::mem::take(&mut self.playback_hold);
            hold.remove_all(&retired);
            self.playback_hold = hold;
        }
    }
}

/// Round every animated *length* (position/layout/spacing channel) in `out`
/// to whole logical pixels. Colors, opacity and other unitless channels are
/// untouched; fraction-unit values are left alone because the engine cannot
/// know their resolved container size.
///
/// Used by [`Motion::snap_px`] to eliminate sub-pixel edge shimmer: when a
/// box animates through fractional heights, the renderer's independent
/// rounding of position and size can make a nominally anchored edge flip
/// between adjacent pixels every frame. Keeping the animated values
/// themselves integral makes rounding an identity, so edges stay put.
fn snap_length_pixels(out: &mut ValueMap) {
    let snapped: Vec<(Scalar, crate::value::Value)> = out
        .iter()
        .map(|(scalar, mut value)| {
            if matches!(
                scalar.channel(),
                Channel::Position | Channel::Layout | Channel::Spacing
            ) && value.unit == crate::value::Unit::Px
            {
                value.amount = value.amount.round();
            }
            (scalar, value)
        })
        .collect();
    for (scalar, value) in snapped {
        out.set(scalar, value);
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
    exiting: Option<bool>,
    on_exit_complete: Option<NotifyFn>,
    on_settle: Option<NotifyFn>,
    snap_px: bool,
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
            exiting: None,
            on_exit_complete: None,
            on_settle: None,
            snap_px: false,
        }
    }

    /// FluentBuilder-style conditional chaining, evaluated at build time:
    ///
    /// ```ignore
    /// .motion("panel").when(compact, |m| m.duration(120.ms()))
    /// ```
    pub fn when(self, condition: bool, then: impl FnOnce(Self) -> Self) -> Self {
        if condition { then(self) } else { self }
    }

    /// Inverse of [`Motion::when`].
    pub fn unless(self, condition: bool, otherwise: impl FnOnce(Self) -> Self) -> Self {
        if condition { self } else { otherwise(self) }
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

    /// Mark the element as *leaving* while `condition` is true.
    ///
    /// While leaving, every style difference (e.g. toward a collapsed pose
    /// declared with [`Motion::variant_when`]) animates as usual; once all
    /// motion settles, [`Motion::on_exit_complete`] fires — that callback is
    /// where you remove the element from your model. Flip the condition back
    /// to false before settling to cancel the exit.
    pub fn exiting(mut self, condition: bool) -> Self {
        self.exiting = Some(condition);
        self
    }

    /// Combined sugar for [`Motion::exiting`] + a variant overlay: while
    /// `condition` is true, animate toward `pose`; when everything has
    /// settled, fire [`Motion::on_exit_complete`].
    ///
    /// ```ignore
    /// .exit_when(leaving, |s| s.opacity(0.).h(px(0.)))
    /// ```
    pub fn exit_when(
        mut self,
        condition: bool,
        pose: impl Fn(StyleRefinement) -> StyleRefinement + 'static,
    ) -> Self {
        self.exiting = Some(condition);
        self.variants.push((condition, Rc::new(pose)));
        self
    }

    /// Fires once when an exit finishes (all motion settled after `exiting`
    /// armed). Deferred to the end of the effect cycle, so it is safe to
    /// mutate state, notify, and remove the element there.
    ///
    /// Accepts GPUI listener-shaped closures:
    ///
    /// ```ignore
    /// .on_exit_complete(cx.listener(move |this, _: &(), window, cx| {
    ///     this.toasts.remove(index);
    ///     cx.notify();
    /// }))
    /// ```
    pub fn on_exit_complete(mut self, f: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_exit_complete = Some(Rc::new(f));
        self
    }

    /// Fires every time all motion on this element finishes (the running
    /// count transitions from non-zero to zero). Also fires for ordinary
    /// transitions completing; see [`Motion::on_exit_complete`] for exits.
    pub fn on_settle(mut self, f: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_settle = Some(Rc::new(f));
        self
    }

    /// Round animated lengths (position/layout/spacing) to whole logical
    /// pixels every frame.
    ///
    /// Sub-pixel box animation can shimmer at the edges: the layout engine
    /// rounds position and size, and while a value slides through fractions
    /// the two roundings recompose per frame, making a nominally anchored
    /// edge flip between adjacent pixels. Snapping keeps every written value
    /// integral, so edges stay put — ideal for charts, meters and progress
    /// bars. Pair with integer-pixel targets for a fully crisp result.
    pub fn snap_px(mut self) -> Self {
        self.snap_px = true;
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
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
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
    pub fn while_pressed(
        mut self,
        f: impl Fn(StyleRefinement) -> StyleRefinement + 'static,
    ) -> Self {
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
    pub fn while_hovered(
        mut self,
        f: impl Fn(StyleRefinement) -> StyleRefinement + 'static,
    ) -> Self {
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
        let exiting_cond = self.exiting;
        let on_exit_complete = self.on_exit_complete.clone();
        let on_settle = self.on_settle.clone();
        let snap_px = self.snap_px;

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
            if let Some(overlay) = &hover_overlay
                && gesture_store::get(&id).hover
            {
                apply_overlay(&mut target, overlay);
            }
            if let Some(overlay) = &pressed_overlay
                && gesture_store::get(&id).pressed
            {
                apply_overlay(&mut target, overlay);
            }

            // An element at rest is not redrawn, so the last two painted
            // frames and `last_tick` may be arbitrarily old. Treat it as at
            // rest now: no velocity to inherit, no elapsed time to replay.
            let idle = !st.watch.was_animating && now - st.last_tick > MAX_FRAME_DELTA;
            if idle {
                st.previous_displayed_values = st.displayed_values.clone();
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
                    // A fresh timeline owns the composed look from its first
                    // sample; any previous fill-forward hold is stale now.
                    st.playback_hold = ValueMap::new();
                }
            } else {
                for (channel, scalars) in changed_channels(&st.prev_targets, &target_values) {
                    st.running.retain(|r| r.channel != channel);
                    st.spawn(channel, &scalars, &target_values, &transition);
                }
            }
            st.prev_targets = target_values.clone();

            if let Some(cond) = replay_cond {
                if cond
                    && st.last_replay_cond == Some(false)
                    && let Some(timeline) = &timeline
                {
                    st.playback = Some((TimelineEffect::new(timeline.clone()), true));
                    st.playback_hold = ValueMap::new();
                }
                st.last_replay_cond = Some(cond);
            }

            // 3. Advance every effect and compose output over the target.
            let dt = if idle {
                Duration::ZERO
            } else {
                (now - st.last_tick).min(MAX_FRAME_DELTA)
            };
            st.last_tick = now;
            st.frame_delta = dt;
            st.previous_displayed_values = st.displayed_values.clone();

            // 3. Compose this frame's animated values. Precedence matters:
            // the held final pose of a finished finite timeline applies
            // first, running channel effects override it on shared scalars,
            // and an active timeline tops everything it touches.
            let mut frame_out = ValueMap::new();
            let mut animating = false;

            frame_out.extend(&st.playback_hold);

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

            if let Some((playback, active)) = &mut st.playback
                && *active
            {
                let mut playback_out = ValueMap::new();
                if playback.tick(dt, &mut playback_out) == Progress::Active {
                    frame_out.extend(&playback_out);
                    animating = true;
                } else {
                    *active = false;
                    // Fill-forwards: a finite timeline's final pose keeps
                    // applying after it finishes (until replayed or
                    // replaced), matching CSS `animation-fill-mode: forwards`.
                    st.playback_hold = playback_out;
                    frame_out.extend(&st.playback_hold);
                }
            }

            let animating_now = animating
                || !st.running.is_empty()
                || st.playback.as_ref().is_some_and(|(_, active)| *active);

            // 3a. Optional per-frame pixel snapping of animated lengths.
            if snap_px {
                snap_length_pixels(&mut frame_out);
            }

            // 3b. Exit lifecycle: arm on the leaving edge, fire completion
            // callbacks once everything has settled. Callbacks are deferred
            // to the end of the effect cycle so handlers can safely mutate
            // model state and remove the element.
            let watch = st.watch.observe(animating_now, exiting_cond);
            if watch.settle
                && let Some(cb) = &on_settle
            {
                let cb = cb.clone();
                window.defer(cx, move |window, cx| cb(&(), window, cx));
            }
            if watch.exit_complete
                && let Some(cb) = &on_exit_complete
            {
                let cb = cb.clone();
                window.defer(cx, move |window, cx| cb(&(), window, cx));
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

            // Keep the ticker waking this view only while something is driven.
            let active_now =
                !st.running.is_empty() || st.playback.as_ref().is_some_and(|(_, active)| *active);
            match st.owner {
                Some(owner) if active_now => {
                    st.activity.get_or_insert_with(|| Activity::new(owner));
                }
                _ => st.activity = None,
            }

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
        bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        _prepaint_state: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Layout probe: `WGPUI_MOTION_BOUNDS=<substring>` prints the painted
        // bounds of matching motion elements every frame — ground truth for
        // debugging layout-vs-render discrepancies.
        if let Ok(filter) = std::env::var("WGPUI_MOTION_BOUNDS")
            && !filter.is_empty()
            && format!("{:?}", self.id).contains(&filter)
        {
            let id = &self.id;
            let (x, y) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
            let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            eprintln!(
                "[motion-bounds] id={id:?} x={x:.2} y={y:.2} w={w:.2} h={h:.3} bottom={:.3}",
                y + h
            );
        }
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

#[cfg(test)]
mod tests {
    use super::{ExitWatch, snap_length_pixels};
    use crate::value::{Unit, Value, ValueMap};

    #[test]
    fn snap_rounds_px_lengths_only() {
        let mut out = ValueMap::new();
        // px lengths in snapped channels -> rounded
        out.set(
            crate::value::Scalar::Size(crate::value::Axis::Vertical),
            Value::px(16.8),
        );
        out.set(
            crate::value::Scalar::Margin(crate::value::Edge::Top),
            Value::px(-4.5),
        );
        // fraction lengths are left alone (container size unknown here)
        out.set(
            crate::value::Scalar::Size(crate::value::Axis::Horizontal),
            Value::fraction(0.42),
        );
        // opacity/colors share the px unit but must never be snapped
        out.set(crate::value::Scalar::Opacity, Value::px(0.35));
        out.set(
            crate::value::Scalar::Color(
                crate::value::ColorSlot::Background,
                crate::value::ColorChannel::Hue,
            ),
            Value::px(0.55),
        );

        snap_length_pixels(&mut out);

        assert_eq!(
            out.get(crate::value::Scalar::Size(crate::value::Axis::Vertical)),
            Some(Value::px(17.))
        );
        assert_eq!(
            out.get(crate::value::Scalar::Margin(crate::value::Edge::Top)),
            Some(Value::px(-5.))
        );
        assert_eq!(
            out.get(crate::value::Scalar::Size(crate::value::Axis::Horizontal)),
            Some(Value {
                unit: Unit::Fraction,
                amount: 0.42
            })
        );
        assert_eq!(
            out.get(crate::value::Scalar::Opacity),
            Some(Value::px(0.35))
        );
        assert_eq!(
            out.get(crate::value::Scalar::Color(
                crate::value::ColorSlot::Background,
                crate::value::ColorChannel::Hue
            )),
            Some(Value::px(0.55))
        );
    }

    #[test]
    fn snap_is_noop_on_integral_values() {
        let mut out = ValueMap::new();
        out.set(
            crate::value::Scalar::Inset(crate::value::Edge::Left),
            Value::px(12.),
        );
        let before = out.clone();
        snap_length_pixels(&mut out);
        assert_eq!(out, before);
    }

    fn watch(events: &[(bool, Option<bool>)]) -> Vec<(bool, bool)> {
        let mut w = ExitWatch::default();
        events
            .iter()
            .map(|&(animating, exiting)| {
                let out = w.observe(animating, exiting);
                (out.settle, out.exit_complete)
            })
            .collect()
    }

    #[test]
    fn settle_fires_on_active_to_idle_transition() {
        let out = watch(&[(true, None), (true, None), (false, None), (false, None)]);
        assert_eq!(out[2], (true, false));
        // Fires exactly once — not on subsequent idle frames.
        assert!(!out.iter().enumerate().any(|(i, _)| i != 2 && out[i].0));
    }

    #[test]
    fn exit_fires_once_after_settling() {
        let out = watch(&[
            (false, Some(false)), // mounted idle
            (true, Some(true)),   // leaving starts motion
            (true, Some(true)),
            (false, Some(true)), // settled while leaving -> settle + exit fire together
            (false, Some(true)), // no refire of either
        ]);
        assert_eq!(out[3], (true, true));
        assert_eq!(out[4], (false, false));
    }

    #[test]
    fn exit_with_nothing_to_animate_fires_immediately() {
        let out = watch(&[(false, Some(false)), (false, Some(true))]);
        assert_eq!(out[1], (false, true));
    }

    #[test]
    fn cancel_exit_by_flipping_back_before_settle() {
        let out = watch(&[
            (true, Some(true)),   // armed, animating
            (false, Some(false)), // came back: settle fires, exit cancelled
            (true, Some(true)),   // leaving again on a fresh edge
            (false, Some(true)),  // settles -> fires this time
        ]);
        assert_eq!(out[1], (true, false));
        assert_eq!(out[3], (true, true));
    }

    #[test]
    fn rearm_after_completed_exit() {
        let out = watch(&[
            (true, Some(true)),   // armed
            (false, Some(true)),  // fired
            (false, Some(false)), // returned to rest
            (true, Some(true)),   // leaving again on a fresh edge
            (false, Some(true)),  // fires again
        ]);
        assert_eq!(out[1], (true, true));
        assert_eq!(out[4], (true, true));
    }
}
