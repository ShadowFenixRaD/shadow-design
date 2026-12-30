//! Regression tests for issue #114: residual hardcoded EN/IT UI strings that
//! bypass `Locale`/`use_locale()` (the campaign remainder beyond #92), plus
//! the `NumberInput` step/precision validation.
//!
//! Part 1 builds both locale presets and asserts the new keys introduced by
//! the fix are populated and their templates behave.
//! Part 2 scans the component sources for the previously hardcoded literals
//! so a regression (re-introducing a literal instead of a Locale key) fails
//! the test suite instead of shipping silently.

// The facade `shadow_design::locale` module is cfg-gated behind the default-on
// `a11y` foundation feature (issues #81/#313), so this test only compiles when
// that feature is enabled; keeps zero-feature clippy/test gates clean.
#![cfg(feature = "a11y")]

use shadow_design::locale::Locale;

/// Reads a component source file relative to the crate manifest directory.
/// Modules extracted into sibling workspace crates resolve there instead
/// (issue #314 moved `chart/` into the `shadow-charts` crate at `../charts`).
fn src(rel: &str) -> String {
    let path = match rel.strip_prefix("chart/") {
        Some(file) => format!("{}/../charts/src/{file}", env!("CARGO_MANIFEST_DIR")),
        None => format!("{}/src/{rel}", env!("CARGO_MANIFEST_DIR")),
    };
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {path} for issue #114 guard: {e}"))
}

#[test]
fn locale_presets_populate_issue114_keys() {
    for (name, locale) in [
        ("english", Locale::english()),
        ("italian", Locale::italian()),
    ] {
        let string_keys = [
            "chart_percentage",
            "chart_point",
            "chart_z_weight",
            "chart_cell",
            "chart_value",
            "char_count",
            "slider",
            "minimum",
            "maximum",
            "slider_min_label",
            "slider_max_label",
        ];
        let values = [
            &locale.chart_percentage,
            &locale.chart_point,
            &locale.chart_z_weight,
            &locale.chart_cell,
            &locale.chart_value,
            &locale.char_count,
            &locale.slider,
            &locale.minimum,
            &locale.maximum,
            &locale.slider_min_label,
            &locale.slider_max_label,
        ];
        for (key, value) in string_keys.iter().zip(values) {
            assert!(
                !value.trim().is_empty(),
                "Locale::{name}.{key} must not be empty"
            );
        }
    }
}

#[test]
fn issue114_templates_fill_placeholders() {
    let en = Locale::english();
    let it = Locale::italian();

    // Chart point title template.
    assert_eq!(en.format_chart_point(3), "Point #3");
    assert_eq!(it.format_chart_point(3), "Punto #3");

    // Heatmap cell title template.
    assert_eq!(en.format_chart_cell(1, 2), "Cell (1, 2)");
    assert_eq!(it.format_chart_cell(1, 2), "Cella (1, 2)");

    // Textarea character counter template.
    assert_eq!(en.format_char_count(12), "12 characters");
    assert_eq!(it.format_char_count(12), "12 caratteri");

    // Range-slider bound aria-labels.
    assert_eq!(
        en.format_slider_bound(Some("Volume"), false),
        "Volume (Min)"
    );
    assert_eq!(en.format_slider_bound(Some("Volume"), true), "Volume (Max)");
    assert_eq!(
        it.format_slider_bound(Some("Volume"), false),
        "Volume (min)"
    );
    assert_eq!(it.format_slider_bound(Some("Volume"), true), "Volume (max)");
    assert_eq!(en.format_slider_bound(None, false), "Minimum");
    assert_eq!(en.format_slider_bound(None, true), "Maximum");
    assert_eq!(it.format_slider_bound(None, false), "Minimo");
    assert_eq!(it.format_slider_bound(None, true), "Massimo");

    // The presets must not share template text (guards copy-paste regressions).
    assert_ne!(en.chart_point, it.chart_point);
    assert_ne!(en.char_count, it.char_count);
}

#[cfg(feature = "alert")]
#[test]
fn alert_severity_prefix_resolves_from_locale() {
    use shadow_design::alert::AlertVariant;

    let en = Locale::english();
    let it = Locale::italian();

    // Historical English defaults are reproduced exactly.
    assert_eq!(AlertVariant::Info.localized_prefix(&en), "Info");
    assert_eq!(AlertVariant::Success.localized_prefix(&en), "Success");
    assert_eq!(AlertVariant::Warning.localized_prefix(&en), "Warning");
    // Danger maps to the localized *error* label, matching the old default.
    assert_eq!(AlertVariant::Danger.localized_prefix(&en), "Error");

    // Italian preset resolves through the same keys.
    assert_eq!(AlertVariant::Info.localized_prefix(&it), it.info);
    assert_eq!(AlertVariant::Danger.localized_prefix(&it), it.error);

    // The hardcoded literal fallback used by the component is gone: the
    // English literals only survive in the compatibility helper itself.
    let source = src("alert.rs");
    assert!(
        !source.contains("unwrap_or_else(|| variant.default_prefix())"),
        "regression: Alert fell back to the hardcoded English prefix again"
    );
}

#[test]
fn components_have_no_reintroduced_hardcoded_strings() {
    // (source file, forbidden literal) pairs from the issue #114 audit.
    let banned: &[(&str, &str)] = &[
        ("chart/pie.rs", "\"Percentuale\""),
        ("chart/scatter.rs", "Punto #{}"),
        ("chart/scatter.rs", "Z / Peso"),
        ("chart/heatmap.rs", "Cella ({}, {})"),
        ("chart/heatmap.rs", "\"Value\".to_string()"),
        ("textarea.rs", "{char_count} characters"),
        ("slider.rs", "unwrap_or(\"Slider\")"),
        ("slider.rs", "(Min)\""),
        ("slider.rs", "(Max)\""),
        ("slider.rs", "\"Minimum\".to_string()"),
        ("slider.rs", "\"Maximum\".to_string()"),
    ];

    for (file, literal) in banned {
        let source = src(file);
        assert!(
            !source.contains(literal),
            "regression: {file} contains hardcoded UI string {literal:?}; \
             route it through Locale/use_locale() instead (issue #114)"
        );
    }
}
