use crate::value::{Scalar, Unit, Value, ValueMap};

use super::Params;

/// Warn-once bookkeeping for unsupported parameter targets.
///
/// Kept separate so param modules stay dependency-free and the policy (log,
/// panic in debug, silent in release) lives in exactly one place.
mod diagnostics {
    use std::{
        collections::HashSet,
        sync::{LazyLock, Mutex},
    };

    use crate::value::Scalar;

    static WARNED: LazyLock<Mutex<Option<HashSet<Scalar>>>> =
        LazyLock::new(|| Mutex::new(Some(HashSet::new())));

    pub(crate) fn warn_unsupported(scalar: Scalar) {
        let mut guard = WARNED.lock().unwrap();
        if let Some(set) = guard.as_mut()
            && set.insert(scalar)
        {
            log::warn!(
                "[wgpui-motion] param target {scalar:?} is not supported by this \
                     build of wgpui-motion; the effect will ignore it"
            );
        }
    }

    #[allow(dead_code)]
    pub(crate) fn silence_for_tests() {
        *WARNED.lock().unwrap() = None;
    }
}

/// Whether this build of wgpui-motion can animate `scalar`.
///
/// Param setters consult this before recording a value; anything absent emits
/// a one-time warning instead of silently doing nothing.
pub const fn is_supported(scalar: Scalar) -> bool {
    match scalar {
        Scalar::Opacity
        | Scalar::AspectRatio
        | Scalar::FlexGrow
        | Scalar::FlexShrink
        | Scalar::Blur
        | Scalar::BackdropBlur
        | Scalar::FontSize
        | Scalar::FontWeight
        | Scalar::LetterSpacing
        | Scalar::Inset(_)
        | Scalar::Margin(_)
        | Scalar::Padding(_)
        | Scalar::BorderWidth(_)
        | Scalar::Gap(_)
        | Scalar::Size(_)
        | Scalar::MinSize(_)
        | Scalar::MaxSize(_)
        | Scalar::Radius(_)
        | Scalar::ShadowOffsetX(_)
        | Scalar::ShadowOffsetY(_)
        | Scalar::ShadowBlur(_)
        | Scalar::ShadowSpread(_)
        // Gradient geometry and per-stop colors are fully wired.
        | Scalar::GradientAngle
        | Scalar::GradientStopPos(_)
        | Scalar::TextStopPos(_)
        | Scalar::Color(_, _) => true,

        // Not wired to a style destination yet.
        Scalar::ScrollbarWidth | Scalar::LineHeight => false,
    }
}

/// Record one target value, warning if the target is unsupported.
pub(crate) fn emit(map: &mut ValueMap, scalar: Scalar, unit: Unit, amount: f32) {
    if !is_supported(scalar) {
        diagnostics::warn_unsupported(scalar);
        return;
    }
    map.set(scalar, Value { unit, amount });
}

impl Params {
    pub(crate) fn put(mut self, scalar: Scalar, unit: Unit, amount: f32) -> Self {
        emit(&mut self.map, scalar, unit, amount);
        self
    }

    /// In-place variant of [`Params::put`] for scoped builders that hold a
    /// params set behind `&mut`.
    pub(crate) fn record(&mut self, scalar: Scalar, unit: Unit, amount: f32) {
        emit(&mut self.map, scalar, unit, amount);
    }

    /// Target an arbitrary scalar directly — the escape hatch for custom
    /// param modules. Unsupported targets warn once.
    pub fn raw(self, scalar: Scalar, amount: f32) -> Self {
        self.put(scalar, Unit::Px, amount)
    }

    /// Target an arbitrary fraction-unit scalar directly.
    pub fn raw_fraction(self, scalar: Scalar, amount: f32) -> Self {
        self.put(scalar, Unit::Fraction, amount)
    }

    /// Read back a recorded target (used by tests and diagnostics).
    pub fn get(&self, scalar: Scalar) -> Option<Value> {
        self.map.get(scalar)
    }
}
