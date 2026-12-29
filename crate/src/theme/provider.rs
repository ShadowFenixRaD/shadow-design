//! Lightweight `ThemeState`, `ThemeManager`, `ThemeProvider`, and `use_theme()`.

use dioxus::prelude::*;

use super::dynamic::DynamicTheme;
use super::shadow::ThemeKind;
use super::tokens::ColorScheme;

/// Active theme state stored in Dioxus context.
#[derive(Clone, PartialEq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ThemeState {
    pub kind: ThemeKind,
    pub color_scheme: ColorScheme,
    pub dynamic: DynamicTheme,
}

impl ThemeState {
    /// Creates the default `Shadow` dark theme state.
    #[must_use]
    pub fn shadow() -> Self {
        Self {
            kind: ThemeKind::Shadow,
            color_scheme: ColorScheme::Dark,
            dynamic: DynamicTheme::empty(),
        }
    }

    /// Creates a `Dynamic` theme state from a `DynamicTheme`.
    #[must_use]
    pub fn dynamic(dynamic: DynamicTheme) -> Self {
        Self {
            kind: ThemeKind::Dynamic,
            color_scheme: dynamic.color_scheme,
            dynamic,
        }
    }
}

/// Imperative helper for mutating `Signal<ThemeState>`.
pub struct ThemeManager;

impl ThemeManager {
    pub fn set_token(mut sig: Signal<ThemeState>, name: &str, value: &str) {
        let mut state = sig.write();
        state.kind = ThemeKind::Dynamic;
        state.dynamic.set_token(name, value);
    }

    pub fn apply(mut sig: Signal<ThemeState>, dynamic: DynamicTheme) {
        *sig.write() = ThemeState::dynamic(dynamic);
    }

    pub fn reset_to_shadow(mut sig: Signal<ThemeState>) {
        *sig.write() = ThemeState::shadow();
    }

    pub fn set_scheme(mut sig: Signal<ThemeState>, scheme: ColorScheme) {
        let mut state = sig.write();
        state.color_scheme = scheme;
        if state.kind == ThemeKind::Dynamic {
            super::dynamic::set_color_scheme(&mut state.dynamic, scheme);
        }
    }
}

/// Provides `Signal<ThemeState>` to the subtree and binds `data-theme` + `data-sd-color-scheme`.
///
/// The `theme` prop is reactive (issue #103): changing it after mount pushes
/// the new value into the context `Signal<ThemeState>`, so `data-theme`,
/// `data-sd-color-scheme` and the inline CSS variables follow. While the prop
/// is unchanged, imperative mutations of the context signal (e.g. via
/// [`ThemeManager`]) are preserved.
#[component]
pub fn ThemeProvider(
    #[props(default)] theme: Option<ThemeState>,
    children: Element,
) -> Element {
    let mut active =
        use_context_provider(|| Signal::new(theme.clone().unwrap_or_else(ThemeState::shadow)));

    // Reactive prop sync: only write when the prop itself changed, so
    // signal edits made while the prop stays put are never clobbered.
    let mut applied_prop = use_signal(|| theme.clone());
    let current_prop = theme.clone();
    if *applied_prop.peek() != current_prop {
        applied_prop.set(current_prop.clone());
        if let Some(state) = current_prop {
            *active.write() = state;
        }
    }

    let state = active.read();
    let kind_attr = state.kind.attr_value();
    let scheme_attr = state.color_scheme.attr_value();
    let inline_vars = if state.kind == ThemeKind::Dynamic {
        state.dynamic.to_inline_css_variables()
    } else {
        String::new()
    };

    rsx! {
        div {
            class: "sd-root",
            "data-theme": "{kind_attr}",
            "data-sd-color-scheme": "{scheme_attr}",
            style: "{inline_vars}",
            {children}
        }
    }
}

/// Root app for the detached fallback host (issue #103, round-2 finding N9).
/// Renders nothing; it exists only to give a fallback `Signal` a runtime arena.
fn detached_theme_host() -> Element {
    rsx! { div {} }
}

/// Builds a fully functional `Signal<ThemeState>` outside of any Dioxus
/// runtime (issue #103 item 1, round-2 finding N9).
///
/// In dioxus-signals 0.7.10 every `Signal` constructor allocates from the
/// current runtime's scope arena, so a bare `Signal::new` panics without one
/// (`Runtime::current()`), and `Runtime::new` is not publicly constructible.
/// The fallback therefore hosts the signal in a small detached `VirtualDom`:
/// render it once so the root scope (and its arena) exists, allocate the
/// signal inside that scope via the public `VirtualDom::in_scope`, then leak
/// the host for the process lifetime so the arena stays valid for as long as
/// the returned signal is used. Reads and writes on the returned signal are
/// plain generational-box operations and need no runtime, so the signal is
/// fully usable outside a runtime; like the previous fallback it is
/// per-call-site (mutations are not shared).
fn detached_theme_signal() -> Signal<ThemeState> {
    let mut dom = VirtualDom::new(detached_theme_host);
    dom.rebuild_in_place();
    let sig =
        dom.in_scope(dioxus_core::ScopeId::ROOT, || Signal::new(ThemeState::shadow()));
    // Keep the host runtime alive for as long as the returned signal is used.
    std::mem::forget(dom);
    sig
}

/// Returns the active `Signal<ThemeState>` from context.
///
/// Fallback behavior (issue #103):
/// - Outside a Dioxus runtime (no hooks are available at all), returns a
///   detached local `Signal` instead of panicking on an unguarded
///   `Runtime::current()`. The signal is hosted in a small leaked detached
///   `VirtualDom` arena, because dioxus 0.7 signals cannot otherwise be
///   created without a runtime (round-2 finding N9).
/// - Inside a runtime but without a [`ThemeProvider`] above, falls back to a
///   component-local `use_signal` instead of (re-)creating and providing a
///   `ScopeId::ROOT` context on every call, which used to orphan previous
///   fallback signals.
///
/// Note: without a provider, each call site owns its own fallback signal;
/// mutations are not shared across components. Provide a `ThemeProvider` to
/// share theme state.
#[must_use]
pub fn use_theme() -> Signal<ThemeState> {
    // No active Dioxus runtime or scope: hooks are unavailable, so hand back
    // a detached local signal rather than panicking.
    let in_scope = dioxus_core::Runtime::try_current()
        .and_then(|rt| rt.try_current_scope_id())
        .is_some();
    if !in_scope {
        return detached_theme_signal();
    }
    if let Some(provided) = try_use_context::<Signal<ThemeState>>() {
        return provided;
    }
    // Component-local fallback: stable per call site across re-renders.
    use_signal(ThemeState::shadow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn use_theme_outside_runtime_does_not_panic() {
        // No Dioxus runtime in a plain unit test: the guarded fallback must
        // return a usable detached signal instead of panicking (issue #103).
        let mut sig = use_theme();
        assert_eq!(sig.read().kind, ThemeKind::Shadow);
        *sig.write() = ThemeState::dynamic(DynamicTheme::empty());
        assert_eq!(sig.read().kind, ThemeKind::Dynamic);
    }
}
