# WGPUI-Motion

**A complete motion system for [WGPUI](https://github.com/Far-Beyond-Pulsar/WGPUI)** — implicit CSS-style transitions, physical springs, keyframe timelines and gesture variants, rebuilt from first principles as a modular *effects architecture*.

```rust
use wgpui_motion::prelude::*;

// That's the whole animation. Change styles between renders;
// everything tweens automatically.
div()
    .id("panel")
    .motion("panel")
    .duration(240.ms())
    .curve(ease_out())
    .variant_when(open,  |s| s.w(relative(0.35)).bg(ACCENT))
    .variant_when(!open, |s| s.w(px(48.)).bg(SURFACE))
```

## Installation

Pinned against upstream WGPUI by git hash (includes the tiny additive patch that makes `Background`/`TextColor` internals public, enabling transmute-free color interpolation):

```toml
[dependencies]
log = "0.4"
wgpui = { package = "gpui-ce", git = "https://github.com/Far-Beyond-Pulsar/WGPUI", rev = "afcb6bf3c73ed5a33077dc8544d7b6db9cb90619" }
wgpui-motion = { git = "https://github.com/TridentForU/WGPUI-Motion" }
```

## The four mental models

### 1 · Implicit transitions (CSS-style)

You never say "animate this". You style elements differently as state changes, and the orchestrator diffs the targets each render:

```rust
div().id("card")
    .motion("card")
    .duration(180.ms())                    // shorthand: default ease-out
    .when(selected, |s| s.bg(SELECTED_BG)) // FluentBuilder still works pre-wrap
    .variant_when(dragging, |s| s.opacity(0.7))
```

Every numeric difference between last frame's target and this frame's target becomes an effect. Interruptions are free: a retargeting tween restarts **from the current displayed value**, exactly like CSS.

### 2 · Springs, not durations

```rust
.transition(Transition::spring(Spring::bouncy()))
```

Springs are integrated per-scalar with real velocity state. Interrupt one mid-flight and momentum carries into the new target (velocity is preserved via finite-difference estimation across frames). Presets:

| Preset | k / c | Feel |
|---|---|---|
| `Spring::DEFAULT` | 170 / 26 | Framer Motion's default |
| `Spring::GENTLE` | 120 / 14 | soft settle, panels |
| `Spring::SNAPPY` | 300 / 22 | quick, hint of overshoot |
| `Spring::BOUNCY` | 180 / 12 | playful, visible bounce |
| `Spring::STIFF` | 420 / 32 | near-critical, press feedback |
| `Spring::RUBBER` | 140 / 11 | slow and rubbery |

Or derive from physics: `Spring::damping_ratio(0.8, 260.)`.

### 3 · Gestures & variants (Framer-Motion style)

```rust
div().id("btn").motion("btn")
    .transition(Transition::spring(Spring::snappy()))
    .while_hovered(|s| s.mb(px(-2.)).bg(HOVER_BG))   // builder convention
    .while_pressed(|s| s.opacity(0.75))
    .child("Save")                                   // children after the wrap
```

Gesture flags live in a GC'd global store keyed by element id; handlers attach to the wrapped element (`on_hover`, `on_mouse_down/up/out`) and call `window.refresh()` — no manual state plumbing in your view.

### 4 · Keyframe timelines

```rust
// @keyframes, in Rust
Timeline::new(900.ms())
    .curve(sine_in_out())
    .looping()                                   // or .repeat(n) / .alternate_looping()
    .key(0.0, Params::new().opacity(0.25))
    .key(0.5, Params::new().opacity(1.0))
    .key(1.0, Params::new().opacity(0.25))
```

Attach with `.timeline(...)` (plays on mount), replay on demand with `.replay_timeline_when(condition)` — it fires on every `false → true` edge.

## Sub-field targeting, web-style

Multi-number properties expose their sub-fields individually — animate just the alpha of a background like you'd animate `background-color`'s alpha on the web:

```rust
Params::new()
    .opacity(0.8)              // single number
    .width_px(220.)            // one axis of size
    .radius_top_left(24.)      // ONE corner
    .margin_bottom(-16.)       // ONE edge
    .shadow_blur(30.)          // one field of box-shadow
    .bg_alpha(0.4)             // ONE channel of HSLA
    .bg_hue(0.9)               // hue wraps along the shortest arc
```

The full surface is split one family per module behind extension traits (`LayoutParams`, `SpacingParams`, `RadiusParams`, `ColorParams`, `ShadowParams`, `VisualParams`, `TextParams`). Downstream crates add their own families by writing scalars through `Params::raw(scalar, amount)`.

**Capability warnings**: applying a param whose target isn't wired up in this build (currently only `ScrollbarWidth`, `LineHeight`) logs a one-time warning instead of silently doing nothing.

## Timing channels

Timing follows CSS intuition — group properties move together unless you override them:

| Channel | Covers |
|---|---|
| `Position` | inset offsets |
| `Layout` | size, min/max, aspect ratio, flex factors |
| `Spacing` | margin, padding, gap, border widths |
| `Border` | border color |
| `Fill` | background color channels |
| `Text` | font size/weight, letter spacing, text colors |
| `Effects` | opacity, corner radii, shadows, blurs |

```rust
Transition::new(140.ms())        // everything else
    .layout(Duration::from_millis(140))
    .colors(Duration::from_millis(900))     // slow drift
    .effects(Spring::snappy())              // or spring one channel
```

## Effects as standalone modules

Everything above is built from public primitives you can compose yourself:

```rust
pub trait Effect {
    fn tick(&mut self, dt: Duration, out: &mut ValueMap) -> Progress;
    fn reset(&mut self);
}
```

- [`Tween`] — captured-start → target on any curve
- [`Springy`] — independent physical springs per scalar, `with_velocities` for momentum-preserving retargets
- [`Timeline`] / [`TimelineEffect`] — sampled keyframes with hold/wrap/alternate semantics
- Combinators: [`Delay`], [`Sequence`], [`Forever`], [`Repeated`]

They're pure: `tick(dt, out)` writes numbers, touches no UI. That's why the test suite drives them deterministically.

## Frame driving, honestly explained

Motion advances effects during element layout. Because retained rendering may repaint without re-entering layout, a **global ticker** guarantees continuation: it wakes windows at ~120 Hz *while any effect is alive* and drops to a cheap idle poll (~31 Hz atomic check, zero refreshes) when nothing animates. `request_animation_frame` is also requested opportunistically.

Trade-off note: ticks currently refresh whole windows rather than individual views — WGPUI's retained layers absorb most of that cost for static subtrees. View-scoped invalidation is on the roadmap.

## Semantics you can rely on

These behaviors are pinned by the regression suite (`tests/regression_suite.rs`):

- **Interruptions start from displayed values** — tweens restart full-duration from where you see them; springs additionally keep velocity.
- **Hue blends take the shortest arc** around the wheel; achromatic colors don't spin randomly.
- **Cross-unit changes flip discretely** at the midpoint (px ↔ fraction), matching CSS discrete transitions.
- **Delay boundary**: the frame that consumes the last of a delay reports `Active`; progress begins next tick.
- **Finite timelines hold their final pose** after finishing; infinite ones wrap; alternate modes reverse on odd iterations.
- **Gradient convergence**: animating a gradient's color channels converges all stops toward the animated tint.
- **Shadows address the primary shadow** (`box_shadow[0]`) — give elements a base shadow if you intend to animate glow.
- **Replay edges require a false sample first** — holding `true` won't refire.
- **Removals snap**: scalars that disappear from the target (e.g. length → auto) change discretely, like CSS.

## Presets

| Function | Kind | Notes |
|---|---|---|
| `fade_in(d)` | entrance | opacity only |
| `pop_in(d)` | entrance | fade + de-blur on `back_out` |
| `slide_up/down/left/right(d)` | entrance | margin-based, expo-out |
| `shake(d)` | feedback | horizontal jitter; pair with `.replay_timeline_when` |
| `pulse(min, max, period)` | ambient | breathing opacity |
| `glow_pulse(a₀, a₁, b₀, b₁, period)` | ambient | shadow alpha/blur ping-pong |
| `stagger(i, step)` | helper | per-index delay |

## Examples

```bash
cargo run --example gallery     # implicit transitions, springs, channels, curves
cargo run --example shell       # sidebar collapse, staggered nav, error shake
cargo run --example timelines   # loaders, glow, pop-in replay
```

## Testing

- Inline unit tests cover the numeric core (blending, springs, curves, combinators).
- `tests/` adds black-box integration suites, including **`regression_suite.rs`** which permanently encodes every bug found during development — the `Forever` hang, the "all springs feel identical" trap, the default-curve-isn't-linear discovery, delay-boundary semantics, hue wrapping, and more. If you touch the engine, that file is the contract.

Run everything:

```bash
cargo test
```

## Roadmap

- View-scoped invalidation (notify owning view instead of refreshing windows)
- Exit animations (deferred removal, AnimatePresence-style)
- Multi-shadow addressing (`box_shadow[n]`)
- Gradient-aware color interpolation (per-stop offsets)
- `spring(MassSpring)` presets from design tokens
- WASM parity checks (timers via `web-time`)

## License

MIT © Tristan Poland (Trident_For_U)
