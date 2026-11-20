//! Utility helpers for shadow-design.

#[cfg(feature = "theme")]
use dioxus::prelude::ReadableExt;
use dioxus::prelude::{use_signal, Signal};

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

/// Resolves only `(base_override, class_modifiers)` for components without size/glow/variant overrides.
#[allow(unused_variables)]
pub(crate) fn resolve_component_base_and_modifiers(
    component: &str,
    class: &str,
) -> (String, String) {
    #[cfg(feature = "theme")]
    {
        let theme = crate::theme::use_theme();
        let theme_val = theme.read();
        (
            theme_val
                .resolve_component_base(component)
                .unwrap_or("")
                .to_string(),
            theme_val.resolve_class_modifiers(component, class),
        )
    }
    #[cfg(not(feature = "theme"))]
    {
        (String::new(), String::new())
    }
}

/// Resolved theme classes for a component, abstracting away `#[cfg(feature = "theme")]` boilerplate.
#[derive(Clone, Debug, Default)]
pub(crate) struct ResolvedComponentTheme {
    pub base_override: String,
    pub variant_class: String,
    pub class_modifiers: String,
    pub radius_class: String,
    pub glow_class: String,
}

/// Resolves component base override, class modifiers, radius scale, and elevation/glow
/// in a single call, with transparent fallback when the `theme` feature is disabled.
#[allow(unused_variables)]
pub(crate) fn resolve_component_theme(
    component: &str,
    size: crate::a11y::ControlSize,
    glow: Option<bool>,
    class: &str,
    default_glow_class: &str,
) -> ResolvedComponentTheme {
    resolve_component_theme_with_variant(
        component,
        size,
        glow,
        class,
        default_glow_class,
        None,
    )
}

/// Resolves component theme classes including an optional `(variant_name, fallback_scss_class)`.
#[allow(unused_variables)]
pub(crate) fn resolve_component_theme_with_variant(
    component: &str,
    size: crate::a11y::ControlSize,
    glow: Option<bool>,
    class: &str,
    default_glow_class: &str,
    variant: Option<(&str, &str)>,
) -> ResolvedComponentTheme {
    #[cfg(feature = "theme")]
    {
        let theme = crate::theme::use_theme();
        let theme_val = theme.read();
        let radius_class = match size {
            crate::a11y::ControlSize::Sm => theme_val.radius_scale.sm(),
            crate::a11y::ControlSize::Md => theme_val.radius_scale.md(),
            crate::a11y::ControlSize::Lg => theme_val.radius_scale.lg(),
        };
        let variant_class = match variant {
            Some((name, fallback)) => theme_val.resolve_variant_class(component, name, fallback),
            None => String::new(),
        };
        ResolvedComponentTheme {
            base_override: theme_val
                .resolve_component_base(component)
                .unwrap_or("")
                .to_string(),
            variant_class,
            class_modifiers: theme_val.resolve_class_modifiers(component, class),
            radius_class: radius_class.to_string(),
            glow_class: theme_val.resolve_elevation_class(component, glow),
        }
    }
    #[cfg(not(feature = "theme"))]
    {
        let glow_class = if glow.unwrap_or(false) {
            default_glow_class.to_string()
        } else {
            String::new()
        };
        let variant_class = variant.map(|(_, fb)| fb.to_string()).unwrap_or_default();
        ResolvedComponentTheme {
            base_override: String::new(),
            variant_class,
            class_modifiers: String::new(),
            radius_class: String::new(),
            glow_class,
        }
    }
}

/// Combines multiple class name fragments, splitting on whitespace,
/// removing empty entries, and deduplicating tokens while preserving order.
#[allow(dead_code)]
pub(crate) fn cx<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    let mut seen = Vec::new();
    for part in parts {
        for token in part.split_whitespace() {
            if !seen.contains(&token) {
                seen.push(token);
            }
        }
    }
    seen.join(" ")
}

/// Checks whether a string is a valid CSS hexadecimal color (#rgb, #rgba, #rrggbb, #rrggbbaa).
#[must_use]
pub fn is_valid_hex_color(hex: &str) -> bool {
    let s = hex.trim();
    if !s.starts_with('#') {
        return false;
    }
    let body = &s[1..];
    (body.len() == 3 || body.len() == 4 || body.len() == 6 || body.len() == 8)
        && body.chars().all(|c| c.is_ascii_hexdigit())
}

/// Converts a valid hex color into an `(r, g, b, alpha_0_to_1)` tuple.
#[must_use]
pub fn parse_hex_rgba(input: &str) -> Option<(u8, u8, u8, f32)> {
    let clean = input.trim().trim_start_matches('#');
    if !clean.is_ascii() {
        return None;
    }
    match clean.len() {
        3 => {
            let r = u8::from_str_radix(&clean[0..1].repeat(2), 16).ok()?;
            let g = u8::from_str_radix(&clean[1..2].repeat(2), 16).ok()?;
            let b = u8::from_str_radix(&clean[2..3].repeat(2), 16).ok()?;
            Some((r, g, b, 1.0))
        }
        4 => {
            let r = u8::from_str_radix(&clean[0..1].repeat(2), 16).ok()?;
            let g = u8::from_str_radix(&clean[1..2].repeat(2), 16).ok()?;
            let b = u8::from_str_radix(&clean[2..3].repeat(2), 16).ok()?;
            let a_val = u8::from_str_radix(&clean[3..4].repeat(2), 16).ok()?;
            Some((r, g, b, (a_val as f32) / 255.0))
        }
        6 => {
            let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
            let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
            let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
            Some((r, g, b, 1.0))
        }
        8 => {
            let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
            let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
            let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
            let a_val = u8::from_str_radix(&clean[6..8], 16).ok()?;
            Some((r, g, b, (a_val as f32) / 255.0))
        }
        _ => None,
    }
}

/// Converts a valid hex color into an `(r, g, b)` tuple. Returns `None` if invalid.
#[must_use]
pub fn hex_to_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let (r, g, b, _) = parse_hex_rgba(hex)?;
    Some((r, g, b))
}

/// Asynchronous sleep helper compatible with wasm32 and native architectures.
#[allow(dead_code)]
pub(crate) async fn sleep_ms(ms: u64) {
    #[cfg(target_arch = "wasm32")]
    {
        gloo_timers::future::TimeoutFuture::new(ms as u32).await;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cx_empty() {
        assert_eq!(cx([]), "");
        assert_eq!(cx(["", "  ", ""]), "");
    }

    #[test]
    fn test_cx_joins_and_trims() {
        assert_eq!(cx(["sd-btn", "sd-btn--primary"]), "sd-btn sd-btn--primary");
        assert_eq!(cx(["  sd-btn  ", " sd-btn--md "]), "sd-btn sd-btn--md");
    }

    #[test]
    fn test_cx_deduplicates() {
        assert_eq!(
            cx(["sd-btn", "sd-btn--primary", "sd-btn", "rounded-md"]),
            "sd-btn sd-btn--primary rounded-md"
        );
        assert_eq!(
            cx(["p-4 m-2", "p-4 font-bold"]),
            "p-4 m-2 font-bold"
        );
    }

    #[test]
    fn test_hex_helpers() {
        assert!(is_valid_hex_color("#fff"));
        assert!(is_valid_hex_color("#a855f7"));
        assert!(!is_valid_hex_color("not_a_hex"));
        assert_eq!(hex_to_rgb("#ffffff"), Some((255, 255, 255)));
        assert_eq!(hex_to_rgb("#000"), Some((0, 0, 0)));
        assert_eq!(parse_hex_rgba("#ff000080").map(|(r,g,b,_)| (r,g,b)), Some((255, 0, 0)));
    }
}
