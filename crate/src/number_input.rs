use dioxus::prelude::*;

use shadow_icons::{Icon, IconKind};

/// Largest decimal precision accepted by [`sanitize_precision`] (#114).
///
/// Beyond this width `10^precision` still fits in an `f64`, but rounding
/// products of realistic values can overflow to infinity; anything finer
/// than ~17 significant decimals is not representable anyway.
const MAX_DECIMAL_PRECISION: usize = 100;

/// Validates the `precision` prop of [`NumberInput`] (#114).
///
/// Clamps it to [`MAX_DECIMAL_PRECISION`] so that extreme values can neither
/// produce non-finite rounding results nor absurdly padded display strings.
/// All previously valid, realistic precisions pass through unchanged.
#[must_use]
pub fn sanitize_precision(precision: usize) -> usize {
    precision.min(MAX_DECIMAL_PRECISION)
}

/// Validates the `step` prop of [`NumberInput`] (#114).
///
/// A step is **invalid** when it is non-finite (NaN/±∞) or negative — those
/// values previously propagated NaN into committed values or disabled both
/// steppers silently. Invalid steps are replaced by the precision-derived
/// default `10^-precision` (e.g. `1.0` at precision 0, `0.01` at precision
/// 2). `step == 0.0` is **valid** and passes through unchanged: it keeps the
/// historical no-op stepper behavior.
#[must_use]
pub fn sanitize_step(step: f64, precision: usize) -> f64 {
    if step.is_finite() && step >= 0.0 {
        step
    } else {
        10f64.powi(-(sanitize_precision(precision) as i32))
    }
}

/// Utility helper to format and clamp a numeric value according to bounds and precision.
#[must_use]
pub fn format_and_clamp_number(
    val: f64,
    min: Option<f64>,
    max: Option<f64>,
    precision: usize,
) -> f64 {
    let mut clamped = val;
    if let Some(min_v) = min {
        if clamped < min_v {
            clamped = min_v;
        }
    }
    if let Some(max_v) = max {
        if clamped > max_v {
            clamped = max_v;
        }
    }
    let factor = 10f64.powi(precision as i32);
    let rounded = (clamped * factor).round() / factor;
    // Guard (#114): with extreme precision or magnitude the intermediate
    // product can overflow to infinity and yield NaN; fall back to the
    // unrounded (but bounds-clamped) value instead of committing NaN.
    if rounded.is_finite() {
        rounded
    } else {
        clamped
    }
}

/// Format a number with given precision string representation.
#[must_use]
pub fn format_number_string(val: f64, precision: usize) -> String {
    if precision == 0 {
        format!("{:.0}", val.round())
    } else {
        format!("{val:.precision$}")
    }
}

/// Combines optional help and error IDs for `aria-describedby`.
#[must_use]
fn build_described_by(help_id: Option<&str>, err_id: Option<&str>) -> Option<String> {
    match (help_id, err_id) {
        (Some(h), Some(e)) => Some(format!("{h} {e}")),
        (Some(h), None) => Some(h.to_string()),
        (None, Some(e)) => Some(e.to_string()),
        (None, None) => None,
    }
}

/// Returns whether incrementing by `step` stays within `max` when enabled.
#[must_use]
fn can_step_increment(disabled: bool, current_val: f64, step: f64, max: Option<f64>) -> bool {
    !disabled && max.is_none_or(|m| current_val + step <= m + 1e-9)
}

/// Returns whether decrementing by `step` stays within `min` when enabled.
#[must_use]
fn can_step_decrement(disabled: bool, current_val: f64, step: f64, min: Option<f64>) -> bool {
    !disabled && min.is_none_or(|m| current_val - step >= m - 1e-9)
}

/// Builds the CSS class string for the `NumberInput` wrapper element.
#[must_use]
fn build_number_input_wrapper_classes(class: &str) -> String {
    let (_, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("number_input", class);
    ["sd-number-input-wrapper", class_modifiers.as_str(), class]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Builds the CSS class string for the `NumberInput` container element.
#[must_use]
fn build_number_input_container_classes(
    size: crate::a11y::ControlSize,
    has_error: bool,
    glow: Option<bool>,
    disabled: bool,
    class: &str,
) -> String {
    let resolved = crate::util::resolve_component_theme(
        "number_input",
        size,
        glow,
        class,
        "sd-number-input--glow",
    );
    let size_class = format!("sd-number-input{}", size.class_modifier());
    let error_class = if has_error {
        "sd-number-input--error"
    } else {
        ""
    };
    let disabled_class = if disabled {
        "sd-number-input--disabled"
    } else {
        ""
    };
    [
        "sd-number-input-container",
        size_class.as_str(),
        resolved.base_override.as_str(),
        error_class,
        resolved.radius_class.as_str(),
        resolved.glow_class.as_str(),
        disabled_class,
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Numeric `NumberInput` / `SpinButton` control with stepper buttons, decimal precision,
/// min/max bounds, prefix/suffix support, and keyboard navigation.
#[component]
pub fn NumberInput(
    #[props(optional)] value: Option<Signal<f64>>,
    #[props(default = 1.0)] step: f64,
    #[props(default)] min: Option<f64>,
    #[props(default)] max: Option<f64>,
    #[props(default = 0)] precision: usize,
    #[props(default)] prefix: Option<String>,
    #[props(default)] suffix: Option<String>,
    #[props(default)] label: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] help_text: Option<String>,
    #[props(default)] error: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] size: crate::a11y::ControlSize,
    #[props(default)] glow: Option<bool>,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
    #[props(default)] on_change: Option<EventHandler<f64>>,
) -> Element {
    // NOTE: no `mut` here on purpose — all writes go through shadowed local
    // copies inside the closures below (`Signal` is `Copy`), so an outer
    // mutable binding would be unused (clippy `-D warnings`, review #132).
    let value = crate::util::use_controllable_signal(value, || 0.0);
    // Validate props once at the top so every downstream use (formatting,
    // clamping, steppers, display sync) sees sanitized values (#114).
    let precision = sanitize_precision(precision);
    let step = sanitize_step(step, precision);
    let input_id = crate::a11y::use_unique_id("sd-number-input", id);
    let help_id = help_text.as_ref().map(|_| format!("{input_id}-help"));
    let err_id = error.as_ref().map(|_| format!("{input_id}-err"));
    let described_by = build_described_by(help_id.as_deref(), err_id.as_deref());

    let current_val = *value.read();
    let display_str = format_number_string(current_val, precision);
    let can_increment = can_step_increment(disabled, current_val, step, max);
    let can_decrement = can_step_decrement(disabled, current_val, step, min);

    let mut is_focused = use_signal(|| false);
    let mut raw_text = use_signal(|| display_str.clone());

    let do_update = move |new_val: f64| {
        let clamped = format_and_clamp_number(new_val, min, max, precision);
        let mut value = value;
        // No-change guard: skip the write and `on_change` when the committed value
        // equals the current one (e.g. blur without typing, or a stepper press at a
        // bound), so the single blur commit point does not emit redundant events.
        if *value.read() != clamped {
            *value.write() = clamped;
            if let Some(handler) = on_change.as_ref() {
                handler.call(clamped);
            }
        }
    };

    // Commit the raw field text with clamping (used on blur and Enter). An
    // empty or unparseable field leaves the committed value untouched, so the
    // last valid value is restored in the field instead of being clobbered by
    // the min fallback (issue #102 item 3).
    let mut commit_raw_text = move || {
        let text = raw_text();
        if let Ok(parsed) = text.trim().parse::<f64>() {
            do_update(parsed);
        }
        // Re-sync the visible raw text with the committed (clamped, or
        // unchanged) value so neither an out-of-range Enter (e.g. "15" with
        // max=10) nor an empty/invalid field leaves stale raw text on screen
        // (issue #90 deferred-clamp + review #132 non-blocking note).
        raw_text.set(format_number_string(*value.read(), precision));
    };

    // Base for stepper actions: while focused, prefer the in-progress raw
    // text so steppers keep working on top of freshly typed digits without
    // waiting for a blur/commit.
    let stepper_base = move || -> f64 {
        if is_focused() {
            raw_text().trim().parse::<f64>().unwrap_or(*value.read())
        } else {
            *value.read()
        }
    };

    let do_increment = move || {
        if can_increment {
            let current = stepper_base();
            do_update(current + step);
        }
    };

    let do_decrement = move || {
        if can_decrement {
            let current = stepper_base();
            do_update(current - step);
        }
    };

    let is_err = error.is_some();
    let wrapper_class = build_number_input_wrapper_classes(&class);
    let container_class =
        build_number_input_container_classes(size, is_err, glow, disabled, &class);
    let up_disabled_class = if !can_increment {
        "sd-number-input__stepper--disabled"
    } else {
        ""
    };
    let down_disabled_class = if !can_decrement {
        "sd-number-input__stepper--disabled"
    } else {
        ""
    };

    rsx! {
        div {
            class: "{wrapper_class}",
            if let Some(lbl) = &label {
                label {
                    r#for: "{input_id}",
                    class: "sd-number-input-label",
                    "{lbl}"
                }
            }

            div {
                class: "{container_class}",

                if let Some(pref) = &prefix {
                    span { class: "sd-number-input__prefix", "{pref}" }
                }

                input {
                    r#type: "text",
                    id: "{input_id}",
                    role: "spinbutton",
                    "aria-valuenow": "{current_val}",
                    "aria-valuemin": min.map(|v| v.to_string()),
                    "aria-valuemax": max.map(|v| v.to_string()),
                    "aria-invalid": if is_err { "true" } else { "false" },
                    "aria-describedby": described_by.as_deref(),
                    disabled,
                    placeholder: placeholder.as_deref(),
                    class: "sd-number-input__field",
                    value: if is_focused() { raw_text() } else { display_str.clone() },
                    onfocus: move |_| {
                        is_focused.set(true);
                        raw_text.set(display_str.clone());
                    },
                    onblur: move |_| {
                        is_focused.set(false);
                        // Single commit point: typing is committed once on blur.
                        // An empty or invalid field restores the last valid value
                        // instead of clobbering it with the min fallback (issue #102).
                        commit_raw_text();
                    },
                    oninput: move |e| {
                        // Track the raw text only; clamping and committing happen
                        // on blur/stepper/Enter so typing an intermediate value
                        // like "12" with max=10 is not blocked mid-keystroke
                        // (issue #90) and on_change commits once on focus exit
                        // instead of being duplicated between input and blur
                        // (issue #102 item 3).
                        raw_text.set(e.value());
                    },
                    onkeydown: move |e| {
                        match e.key() {
                            Key::ArrowUp => {
                                e.prevent_default();
                                do_increment();
                            }
                            Key::ArrowDown => {
                                e.prevent_default();
                                do_decrement();
                            }
                            Key::Home => {
                                if let Some(m) = min {
                                    e.prevent_default();
                                    do_update(m);
                                }
                            }
                            Key::End => {
                                if let Some(m) = max {
                                    e.prevent_default();
                                    do_update(m);
                                }
                            }
                            Key::Enter => {
                                commit_raw_text();
                            }
                            _ => {}
                        }
                    },
                }

                if let Some(suff) = &suffix {
                    span { class: "sd-number-input__suffix", "{suff}" }
                }

                // Steppers Vertical Column (+ / -)
                div {
                    class: "sd-number-input__steppers",
                    button {
                        r#type: "button",
                        tabindex: "-1",
                        disabled: !can_increment,
                        "aria-label": "Increment",
                        class: "sd-number-input__stepper sd-number-input__stepper--up {up_disabled_class}",
                        onclick: move |e| {
                            e.stop_propagation();
                            do_increment();
                        },
                        Icon { kind: IconKind::ChevronUp, size: 11 }
                    }
                    button {
                        r#type: "button",
                        tabindex: "-1",
                        disabled: !can_decrement,
                        "aria-label": "Decrement",
                        class: "sd-number-input__stepper sd-number-input__stepper--down {down_disabled_class}",
                        onclick: move |e| {
                            e.stop_propagation();
                            do_decrement();
                        },
                        Icon { kind: IconKind::ChevronDown, size: 11 }
                    }
                }
            }

            if let Some(err) = &error {
                p {
                    id: err_id.as_deref().unwrap_or(""),
                    class: "sd-number-input-error",
                    role: "alert",
                    Icon { kind: IconKind::AlertCircle, size: 14 }
                    span { "{err}" }
                }
            } else if let Some(help) = &help_text {
                p {
                    id: help_id.as_deref().unwrap_or(""),
                    class: "sd-number-input-help",
                    "{help}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_and_clamp_within_bounds() {
        let val = format_and_clamp_number(5.456, Some(0.0), Some(10.0), 2);
        assert!((val - 5.46).abs() < 1e-6);
    }

    #[test]
    fn test_format_and_clamp_under_min() {
        let val = format_and_clamp_number(-5.0, Some(0.0), Some(10.0), 1);
        assert!((val - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_format_and_clamp_over_max() {
        let val = format_and_clamp_number(15.0, Some(0.0), Some(10.0), 0);
        assert!((val - 10.0).abs() < 1e-6);
    }

    #[test]
    fn test_format_number_string_precision() {
        assert_eq!(format_number_string(42.0, 0), "42");
        assert_eq!(format_number_string(42.1234, 2), "42.12");
        assert_eq!(format_number_string(42.5, 1), "42.5");
    }

    // -- issue #114: step/precision validation --

    #[test]
    fn test_sanitize_precision_passes_valid_through() {
        assert_eq!(sanitize_precision(0), 0);
        assert_eq!(sanitize_precision(2), 2);
        assert_eq!(
            sanitize_precision(MAX_DECIMAL_PRECISION),
            MAX_DECIMAL_PRECISION
        );
    }

    #[test]
    fn test_sanitize_precision_clamps_extreme() {
        assert_eq!(sanitize_precision(usize::MAX), MAX_DECIMAL_PRECISION);
        assert_eq!(sanitize_precision(10_000), MAX_DECIMAL_PRECISION);
    }

    #[test]
    fn test_sanitize_step_passes_valid_through() {
        assert_eq!(sanitize_step(1.0, 0), 1.0);
        assert_eq!(sanitize_step(0.5, 2), 0.5);
        // Zero is valid and keeps the historical no-op stepper behavior.
        assert_eq!(sanitize_step(0.0, 2), 0.0);
    }

    #[test]
    fn test_sanitize_step_replaces_invalid() {
        // Precision-derived defaults: 10^-precision.
        assert_eq!(sanitize_step(f64::NAN, 0), 1.0);
        assert_eq!(sanitize_step(f64::INFINITY, 2), 0.01);
        assert_eq!(sanitize_step(-1.0, 3), 0.001);
    }

    #[test]
    fn test_format_and_clamp_extreme_precision_stays_finite() {
        // 10^400 overflows an f64 to +inf; the old code committed NaN here
        // (inf * val / inf). The finiteness guard must keep the clamped value.
        let val = format_and_clamp_number(1.5, Some(0.0), Some(10.0), 400);
        assert!((val - 1.5).abs() < 1e-9, "expected finite 1.5, got {val}");
    }
}
