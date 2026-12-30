//! Minimal internal helpers for `shadow-editor`, duplicated from
//! shadow-design's `util`/`a11y` modules during the crate extraction
//! (issue #163). None of these items is part of any public API; the shared
//! originals stay in shadow-design. A later phase may revisit a shared
//! internal crate if the duplication grows.

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;

/// Cross-platform async sleep helper (gloo-timers on wasm32, tokio on native).
#[cfg(target_arch = "wasm32")]
pub(crate) async fn sleep_ms(ms: u64) {
    gloo_timers::future::TimeoutFuture::new(u32::try_from(ms).unwrap_or(u32::MAX)).await;
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) async fn sleep_ms(ms: u64) {
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
}

/// Returns the external signal if provided, otherwise creates an internal uncontrolled signal.
/// Calls `use_signal` unconditionally to preserve Dioxus hook ordering.
pub(crate) fn use_controllable_signal<T: 'static>(
    external: Option<Signal<T>>,
    init: impl FnOnce() -> T,
) -> Signal<T> {
    let internal = use_signal(init);
    external.unwrap_or(internal)
}

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

/// Generates a stable unique ID for a component instance, or uses `user_id` if provided.
///
/// The counter is crate-local (extraction issue #163). This stays
/// collision-free because the editor is the only user of the `rte` prefix
/// and it now lives entirely in this crate; shadow-design's own counter
/// never mints `sd-rte-*` ids anymore.
#[must_use]
pub(crate) fn use_unique_id(prefix: &str, user_id: Option<String>) -> String {
    use_hook(move || {
        if let Some(id) = user_id {
            id
        } else {
            format!("sd-{prefix}-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))
        }
    })
}

/// Lightweight resolved theme classes for components.
#[derive(Clone, Debug, Default)]
pub(crate) struct ResolvedComponentTheme {
    pub base_override: String,
    pub class_modifiers: String,
    pub radius_class: String,
    pub glow_class: String,
}

/// Resolves theme classes for a component.
///
/// Mirrors shadow-design's `util::resolve_component_theme`; the shared
/// original's unused `_size: ControlSize` parameter is dropped here so this
/// crate does not need to duplicate the a11y size enum for an ignored value.
#[must_use]
pub(crate) fn resolve_component_theme(
    _component: &str,
    glow: Option<bool>,
    class: &str,
    default_glow_class: &str,
) -> ResolvedComponentTheme {
    ResolvedComponentTheme {
        base_override: String::new(),
        class_modifiers: class.to_string(),
        radius_class: String::new(),
        glow_class: if glow.unwrap_or(false) {
            default_glow_class.to_string()
        } else {
            String::new()
        },
    }
}

/// URL safety policy (Issue-1 #106 rule), moved here in issue #316 W3 so the
/// logic layer no longer depends on `convert`: one shared implementation used
/// by [`crate::convert::sanitize::normalize_url`] (kept as a stable public
/// re-export path) and by [`crate::logic::sanitize_url`].
///
/// Returns the URL trimmed, or the empty string when it uses an unsafe or
/// unrecognized scheme (`javascript:`, `data:`, `vbscript:`…), is
/// protocol-relative (`//host`, `/\host`) or is obfuscated with control
/// characters. See `convert/sanitize.rs` for the full policy rationale.
pub(crate) fn normalize_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    // Normalize for the safety check: drop whitespace/control characters
    // (which browsers ignore inside schemes; `is_control` also covers the
    // C1 range, which `is_ascii_control` misses), map backslashes to forward
    // slashes (browsers treat `\` like `/` in URLs, so `/\evil.com` and
    // `\/\evil.com` are protocol-relative), then lowercase.
    let normalized: String = trimmed
        .chars()
        .filter(|c| !c.is_ascii_control() && !c.is_whitespace() && !c.is_control())
        .map(|c| if c == '\\' { '/' } else { c })
        .flat_map(char::to_lowercase)
        .collect();

    if normalized.starts_with("http://")
        || normalized.starts_with("https://")
        || normalized.starts_with("mailto:")
        || (normalized.starts_with('/') && !normalized.starts_with("//"))
        || normalized.starts_with('#')
    {
        trimmed.to_string()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_component_theme_glow_flags() {
        let on = resolve_component_theme("rich_text", Some(true), "user-class", "sd-rte--glow");
        assert_eq!(on.glow_class, "sd-rte--glow");
        assert_eq!(on.class_modifiers, "user-class");
        assert!(on.base_override.is_empty());
        assert!(on.radius_class.is_empty());

        // `None` behaves like false.
        let none = resolve_component_theme("rich_text", None, "", "sd-rte--glow");
        assert!(none.glow_class.is_empty());
    }
}
