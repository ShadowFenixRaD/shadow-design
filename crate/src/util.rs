//! Utility helpers for shadow-design (minimal, non-monomorphic).

use dioxus::prelude::{use_signal, Signal};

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

/// Lightweight resolved theme classes for components.
///
/// # Contract
///
/// All fields except [`Self::variant_class`], [`Self::class_modifiers`] and
/// [`Self::glow_class`] are currently always empty: the library has no
/// per-component/per-size theme map yet. These structs exist as a stable
/// extension point so a future theme resolver can fill them in without
/// touching the ~70 call sites. See [`resolve_component_base_and_modifiers`].
#[derive(Clone, Debug, Default)]
pub(crate) struct ResolvedComponentTheme {
    pub base_override: String,
    pub variant_class: String,
    pub class_modifiers: String,
    pub radius_class: String,
    pub glow_class: String,
}

/// Intentional pass-through seam (not dead code): there is no per-component
/// base-class map in the library, so the resolved base is always empty and the
/// caller-provided class string is echoed back unchanged. `_component` is a
/// reserved extension point for a future theme resolver; do not "fix" the
/// empty base by inventing classes — add the map and wire it here instead.
#[must_use]
pub(crate) fn resolve_component_base_and_modifiers(
    _component: &str,
    class: &str,
) -> (String, String) {
    (String::new(), class.to_string())
}

/// Convenience wrapper around [`resolve_component_theme_with_variant`].
///
/// Same pass-through contract as [`resolve_component_base_and_modifiers`]:
/// `_component` and `_size` are reserved extension points, only `glow`,
/// `class` and the variant fallback influence the result today.
#[must_use]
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

/// Same pass-through contract as [`resolve_component_theme`]: `variant`
/// contributes `variant_class` only through its fallback class; all other
/// resolver outputs stay at their documented empty defaults.
#[must_use]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_classes_skips_empty_and_blank_slots() {
        assert_eq!(join_classes(&[]), "");
        assert_eq!(join_classes(&["", "", ""]), "");
        assert_eq!(join_classes(&["   ", " "]), "");
        assert_eq!(join_classes(&["", "sd-btn", ""]), "sd-btn");
    }

    #[test]
    fn join_classes_no_double_spaces_or_trailing() {
        assert_eq!(
            join_classes(&["sd-select", "", "sd-select-trigger--open", ""]),
            "sd-select sd-select-trigger--open"
        );
        assert_eq!(join_classes(&["sd-btn  ", "  sd-btn--md"]), "sd-btn sd-btn--md");
    }

    #[test]
    fn join_classes_preserves_internal_whitespace() {
        assert_eq!(join_classes(&["  a   b  ", "c"]), "a   b c");
    }

    // The tests below document the intentional pass-through contract of the
    // resolver seam (issue #115): empty `base_override`/`radius_class` and
    // ignored `_component`/`_size` are the designed behavior until a real
    // per-component theme map exists — not stubs awaiting removal.

    #[test]
    fn resolve_component_theme_glow_flags() {
        let on = resolve_component_theme(
            "select",
            crate::a11y::ControlSize::Md,
            Some(true),
            "user-class",
            "sd-select-trigger--glow",
        );
        assert_eq!(on.glow_class, "sd-select-trigger--glow");
        assert_eq!(on.class_modifiers, "user-class");
        assert!(on.base_override.is_empty());
        assert!(on.radius_class.is_empty());
        assert!(on.variant_class.is_empty());

        let off = resolve_component_theme(
            "select",
            crate::a11y::ControlSize::Md,
            Some(false),
            "",
            "sd-select-trigger--glow",
        );
        assert!(off.glow_class.is_empty());

        // `None` behaves like false.
        let none = resolve_component_theme(
            "select",
            crate::a11y::ControlSize::Md,
            None,
            "",
            "sd-select-trigger--glow",
        );
        assert!(none.glow_class.is_empty());
    }

    #[test]
    fn resolve_component_theme_with_variant_fallback() {
        let resolved = resolve_component_theme_with_variant(
            "button",
            crate::a11y::ControlSize::Sm,
            None,
            "extra",
            "sd-btn--glow",
            Some(("primary", "sd-btn--primary")),
        );
        assert_eq!(resolved.variant_class, "sd-btn--primary");
        assert_eq!(resolved.class_modifiers, "extra");
    }

    #[test]
    fn resolve_component_base_and_modifiers_passthrough() {
        // Documented contract: base is always empty (no theme map exists),
        // the class string is echoed unchanged regardless of component name.
        let (base, modifiers) = resolve_component_base_and_modifiers("input", "custom-class");
        assert!(base.is_empty());
        assert_eq!(modifiers, "custom-class");
        let (base2, modifiers2) = resolve_component_base_and_modifiers("totally-other", "");
        assert!(base2.is_empty());
        assert_eq!(modifiers2, "");
    }
}
