//! Utility helpers for shadow-design (minimal, non-monomorphic).

use dioxus::prelude::{use_signal, Signal};

/// Cross-platform async sleep helper (tokio on native, gloo-timers on wasm32).
#[allow(dead_code)]
pub(crate) async fn sleep_ms(ms: u64) {
    #[cfg(target_arch = "wasm32")]
    {
        gloo_timers::future::TimeoutFuture::new(u32::try_from(ms).unwrap_or(u32::MAX)).await;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
    }
}

/// Returns the external signal if provided, otherwise creates an internal uncontrolled signal.
/// Calls `use_signal` unconditionally to preserve Dioxus hook ordering.
#[allow(dead_code)]
pub(crate) fn use_controllable_signal<T: 'static>(
    external: Option<Signal<T>>,
    init: impl FnOnce() -> T,
) -> Signal<T> {
    let internal = use_signal(init);
    external.unwrap_or(internal)
}

/// Lightweight resolved theme classes for components.
#[derive(Clone, Debug, Default)]
pub(crate) struct ResolvedComponentTheme {
    pub base_override: String,
    pub variant_class: String,
    pub class_modifiers: String,
    pub radius_class: String,
    pub glow_class: String,
}

#[allow(unused_variables)]
pub(crate) fn resolve_component_base_and_modifiers(
    _component: &str,
    class: &str,
) -> (String, String) {
    (String::new(), class.to_string())
}

#[allow(unused_variables)]
pub(crate) fn resolve_component_theme(
    _component: &str,
    _size: crate::a11y::ControlSize,
    glow: Option<bool>,
    class: &str,
    default_glow_class: &str,
) -> ResolvedComponentTheme {
    resolve_component_theme_with_variant(
        _component,
        _size,
        glow,
        class,
        default_glow_class,
        None,
    )
}

#[allow(unused_variables)]
pub(crate) fn resolve_component_theme_with_variant(
    _component: &str,
    _size: crate::a11y::ControlSize,
    glow: Option<bool>,
    class: &str,
    default_glow_class: &str,
    variant: Option<(&str, &str)>,
) -> ResolvedComponentTheme {
    ResolvedComponentTheme {
        base_override: String::new(),
        variant_class: variant.map(|(_, fb)| fb.to_string()).unwrap_or_default(),
        class_modifiers: class.to_string(),
        radius_class: String::new(),
        glow_class: if glow.unwrap_or(false) {
            default_glow_class.to_string()
        } else {
            String::new()
        },
    }
}

/// Joins non-empty CSS class tokens with single spaces without intermediate `Vec` allocation.
#[must_use]
pub(crate) fn join_classes(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        let trimmed = part.trim();
        if !trimmed.is_empty() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(trimmed);
        }
    }
    out
}
