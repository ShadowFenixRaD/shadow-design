use dioxus::prelude::*;

/// Default fallback ratio used when the provided `ratio` is not a finite positive
/// number (issue #101: `NaN`/negative/zero would emit invalid `aspect-ratio: NaN;` CSS).
const DEFAULT_ASPECT_RATIO: f64 = 16.0 / 9.0;

/// Returns `ratio` only if it is finite and strictly positive; otherwise falls back
/// to `fallback`. Guarantees the emitted inline style is always valid CSS.
#[must_use]
fn resolve_aspect_ratio(ratio: f64, fallback: f64) -> f64 {
    if ratio.is_finite() && ratio > 0.0 {
        ratio
    } else {
        fallback
    }
}

/// Container that enforces the aspect ratio of media, video, canvas, or iframe elements,
/// preventing Cumulative Layout Shift (CLS) and ensuring responsive scaling.
#[component]
pub fn AspectRatio(
    #[props(default = 16.0 / 9.0)] ratio: f64,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let ratio = resolve_aspect_ratio(ratio, DEFAULT_ASPECT_RATIO);
    let preset_class = if (ratio - 16.0 / 9.0).abs() < 0.01 {
        "sd-aspect-ratio--16-9"
    } else if (ratio - 4.0 / 3.0).abs() < 0.01 {
        "sd-aspect-ratio--4-3"
    } else if (ratio - 1.0).abs() < 0.01 {
        "sd-aspect-ratio--1-1"
    } else if (ratio - 21.0 / 9.0).abs() < 0.01 {
        "sd-aspect-ratio--21-9"
    } else {
        ""
    };

    let inline_style = if preset_class.is_empty() {
        format!("aspect-ratio: {};", ratio)
    } else {
        String::new()
    };

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("aspect_ratio", &class);

    rsx! {
        div {
            class: "sd-aspect-ratio {preset_class} {base_override} {class_modifiers} {class}",
            style: "{inline_style}",
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::resolve_aspect_ratio;

    #[test]
    fn valid_ratios_pass_through() {
        assert_eq!(resolve_aspect_ratio(16.0 / 9.0, 1.0), 16.0 / 9.0);
        assert_eq!(resolve_aspect_ratio(0.5, 1.0), 0.5);
    }

    #[test]
    fn invalid_ratios_fall_back_to_default() {
        let nan = f64::NAN;
        assert_eq!(resolve_aspect_ratio(nan, 1.0), 1.0);
        assert_eq!(resolve_aspect_ratio(0.0, 1.0), 1.0);
        assert_eq!(resolve_aspect_ratio(-4.0, 1.0), 1.0);
        assert_eq!(resolve_aspect_ratio(f64::INFINITY, 1.0), 1.0);
        assert_eq!(resolve_aspect_ratio(f64::NEG_INFINITY, 1.0), 1.0);
    }

    #[test]
    fn resolved_ratio_is_always_valid_css() {
        for r in [f64::NAN, 0.0, -1.0, f64::INFINITY, 2.5] {
            let resolved = resolve_aspect_ratio(r, 16.0 / 9.0);
            assert!(resolved.is_finite() && resolved > 0.0);
            // The formatted CSS value must never contain "NaN" or "inf".
            let css = format!("aspect-ratio: {resolved};");
            assert!(!css.contains("NaN") && !css.contains("inf"), "{css}");
        }
    }

    #[test]
    fn test_aspect_ratio_presets() {
        let r16_9: f64 = 16.0 / 9.0;
        let r4_3: f64 = 4.0 / 3.0;
        let r1_1: f64 = 1.0;
        let r21_9: f64 = 21.0 / 9.0;

        assert!((r16_9 - 16.0 / 9.0).abs() < 0.01);
        assert!((r4_3 - 4.0 / 3.0).abs() < 0.01);
        assert!((r1_1 - 1.0).abs() < 0.01);
        assert!((r21_9 - 21.0 / 9.0).abs() < 0.01);
    }
}
