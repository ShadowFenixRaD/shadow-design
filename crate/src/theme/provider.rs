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
#[component]
pub fn ThemeProvider(
    #[props(default)] theme: Option<ThemeState>,
    children: Element,
) -> Element {
    let active = use_context_provider(|| Signal::new(theme.unwrap_or_else(ThemeState::shadow)));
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

/// Returns the active `Signal<ThemeState>` from context (or a root fallback).
#[must_use]
pub fn use_theme() -> Signal<ThemeState> {
    match try_use_context::<Signal<ThemeState>>() {
        Some(s) => s,
        None => {
            let rt = dioxus_core::Runtime::current();
            let sig = Signal::new_in_scope(ThemeState::shadow(), ScopeId::ROOT);
            rt.provide_context(ScopeId::ROOT, sig)
        }
    }
}
