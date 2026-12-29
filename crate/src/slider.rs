use crate::locale::use_locale;
use crate::tooltip::{Tooltip, TooltipPosition};
use dioxus::prelude::*;

/// Graduated tick or reference mark on a `Slider` or `RangeSlider`.
#[derive(Clone, PartialEq, Debug)]
pub struct SliderMark {
    pub value: f64,
    pub label: Option<String>,
}

impl SliderMark {
    #[must_use]
    pub fn new(value: f64, label: impl Into<String>) -> Self {
        Self::new_inner(value, label.into())
    }

    #[must_use]
    fn new_inner(value: f64, label: String) -> Self {
        Self {
            value,
            label: Some(label),
        }
    }

    #[must_use]
    pub fn point(value: f64) -> Self {
        Self { value, label: None }
    }
}

/// Helper to compute the normalized percentage [0.0, 100.0] of a value between min and max.
/// `NaN` in `val` or non-finite bounds yield `0.0` instead of propagating `NaN`.
/// A `+inf`/`-inf` value with finite bounds falls through to `f64::clamp` and maps
/// to `100.0`/`0.0` (prior zero-config behavior preserved; `f64` arithmetic
/// overflows to `±inf` rather than panicking).
#[must_use]
pub fn calc_percentage(val: f64, min: f64, max: f64) -> f64 {
    if val.is_nan() || !min.is_finite() || !max.is_finite() {
        return 0.0;
    }
    if (max - min).abs() < 1e-9 {
        return 0.0;
    }
    ((val - min) / (max - min) * 100.0).clamp(0.0, 100.0)
}

/// Helper to snap a value to the specified step. Uses a panic-free clamp, so an
/// inverted range (`min > max`) or non-finite inputs cannot crash rendering.
#[must_use]
pub fn snap_to_step(val: f64, min: f64, max: f64, step: f64) -> f64 {
    if !step.is_finite() || step <= 0.0 {
        return crate::util::clamp_f64(val, min, max);
    }
    let steps = ((val - min) / step).round();
    let snapped = min + steps * step;
    crate::util::clamp_f64(snapped, min, max)
}

/// Clamps the lower bound of a `RangeSlider` so it does not exceed `current_high`.
#[must_use]
fn clamp_range_min(new_min: f64, current_high: f64, min: f64, max: f64, step: f64) -> f64 {
    snap_to_step(new_min, min, max, step).min(current_high)
}

/// Clamps the upper bound of a `RangeSlider` so it does not fall below `current_low`.
#[must_use]
fn clamp_range_max(new_max: f64, current_low: f64, min: f64, max: f64, step: f64) -> f64 {
    snap_to_step(new_max, min, max, step).max(current_low)
}

/// Builds the CSS class string for the `Slider` / `RangeSlider` wrapper element.
#[must_use]
fn build_slider_wrapper_classes(class: &str) -> String {
    let (_, class_modifiers) = crate::util::resolve_component_base_and_modifiers("slider", class);
    ["sd-slider-wrapper", class_modifiers.as_str(), class]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Builds the CSS class string for the `Slider` / `RangeSlider` container element.
#[must_use]
fn build_slider_container_classes(glow: Option<bool>, disabled: bool, class: &str) -> String {
    let resolved = crate::util::resolve_component_theme(
        "slider",
        crate::a11y::ControlSize::Md,
        glow,
        class,
        "sd-slider--glow",
    );
    let disabled_class = if disabled { "sd-slider--disabled" } else { "" };
    [
        "sd-slider-container",
        resolved.base_override.as_str(),
        resolved.glow_class.as_str(),
        disabled_class,
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Returns the CSS class string for a slider graduation mark.
#[must_use]
fn slider_mark_class(is_active: bool) -> &'static str {
    if is_active {
        "sd-slider__mark sd-slider__mark--active"
    } else {
        "sd-slider__mark"
    }
}

/// Single graduated `Slider` with highlighted track, ticks, and floating tooltip.
#[component]
pub fn Slider(
    #[props(optional)] value: Option<Signal<f64>>,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    #[props(default)] marks: Vec<SliderMark>,
    #[props(default = true)] show_tooltip: bool,
    #[props(default)] label: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] glow: Option<bool>,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
    #[props(default)] on_change: Option<EventHandler<f64>>,
) -> Element {
    let mut value = crate::util::use_controllable_signal(value, || min);
    let locale = use_locale();
    let slider_id = crate::a11y::use_unique_id("sd-slider", id);
    let mut is_hovered = use_signal(|| false);

    let current_val = *value.read();
    let percent = calc_percentage(current_val, min, max);
    let wrapper_class = build_slider_wrapper_classes(&class);
    let container_class = build_slider_container_classes(glow, disabled, &class);

    let mut do_update = move |new_val: f64| {
        let snapped = snap_to_step(new_val, min, max, step);
        *value.write() = snapped;
        if let Some(handler) = on_change {
            handler.call(snapped);
        }
    };

    let tooltip_visible = show_tooltip && !disabled && *is_hovered.read();

    rsx! {
        div {
            class: "{wrapper_class}",
            if let Some(lbl) = &label {
                div { class: "flex items-center justify-between mb-1.5",
                    label {
                        r#for: "{slider_id}",
                        class: "sd-slider-label",
                        "{lbl}"
                    }
                    span { class: "sd-slider-value-display", "{current_val:.1}" }
                }
            }

            div {
                class: "{container_class}",
                onmouseenter: move |_| is_hovered.set(true),
                onmouseleave: move |_| is_hovered.set(false),

                // Native accessible range input overlaid
                input {
                    r#type: "range",
                    id: "{slider_id}",
                    min: "{min}",
                    max: "{max}",
                    step: "{step}",
                    value: "{current_val}",
                    // Localized fallback aria-label (#114).
                    "aria-label": "{locale.slider}",
                    "aria-valuemin": "{min}",
                    "aria-valuemax": "{max}",
                    "aria-valuenow": "{current_val}",
                    disabled,
                    class: "sd-slider__native",
                    oninput: move |e| {
                        if let Ok(v) = e.value().parse::<f64>() {
                            do_update(v);
                        }
                    },
                }

                // Styled visual track
                div { class: "sd-slider__track",
                    div {
                        class: "sd-slider__bar",
                        style: "width: {percent}%;",
                    }
                }

                // Marks
                if !marks.is_empty() {
                    div { class: "sd-slider__marks",
                        for mark in &marks {
                            {
                                let mark_pct = calc_percentage(mark.value, min, max);
                                let mark_class = slider_mark_class(mark.value <= current_val);
                                rsx! {
                                    div {
                                        key: "{mark.value}",
                                        class: "{mark_class}",
                                        style: "left: {mark_pct}%;",
                                        if let Some(mlbl) = &mark.label {
                                            span { class: "sd-slider__mark-label", "{mlbl}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Visual Thumb with Tooltip
                div {
                    class: "sd-slider__thumb-wrapper",
                    style: "left: {percent}%;",
                    Tooltip {
                        content: format!("{current_val:.1}"),
                        position: TooltipPosition::Top,
                        opened: Some(tooltip_visible),
                        div { class: "sd-slider__thumb" }
                    }
                }
            }
        }
    }
}

/// Dual-thumb `RangeSlider` component for selecting a `(min, max)` interval.
#[component]
pub fn RangeSlider(
    #[props(optional)] value: Option<Signal<(f64, f64)>>,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    #[props(default)] marks: Vec<SliderMark>,
    #[props(default = true)] show_tooltip: bool,
    #[props(default)] label: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] glow: Option<bool>,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
    #[props(default)] on_change: Option<EventHandler<(f64, f64)>>,
) -> Element {
    let mut value = crate::util::use_controllable_signal(value, || (min, max));
    let locale = use_locale();
    let slider_id = crate::a11y::use_unique_id("sd-range-slider", id);
    let mut is_hovered = use_signal(|| false);

    let (val_min, val_max) = *value.read();
    let pct_min = calc_percentage(val_min, min, max);
    let pct_max = calc_percentage(val_max, min, max);
    let bar_width = (pct_max - pct_min).max(0.0);

    let wrapper_class = build_slider_wrapper_classes(&class);
    let container_class = build_slider_container_classes(glow, disabled, &class);

    let mut update_min = move |new_min: f64| {
        let (_, current_high) = *value.read();
        let safe_low = clamp_range_min(new_min, current_high, min, max, step);
        *value.write() = (safe_low, current_high);
        if let Some(handler) = on_change {
            handler.call((safe_low, current_high));
        }
    };

    let mut update_max = move |new_max: f64| {
        let (current_low, _) = *value.read();
        let safe_high = clamp_range_max(new_max, current_low, min, max, step);
        *value.write() = (current_low, safe_high);
        if let Some(handler) = on_change {
            handler.call((current_low, safe_high));
        }
    };

    let tooltip_visible = show_tooltip && !disabled && *is_hovered.read();

    rsx! {
        div {
            class: "{wrapper_class}",
            if let Some(lbl) = &label {
                div { class: "flex items-center justify-between mb-1.5",
                    label {
                        r#for: "{slider_id}-min",
                        class: "sd-slider-label",
                        "{lbl}"
                    }
                    span { class: "sd-slider-value-display", "{val_min:.1} - {val_max:.1}" }
                }
            }

            div {
                class: "{container_class}",
                onmouseenter: move |_| is_hovered.set(true),
                onmouseleave: move |_| is_hovered.set(false),

                // Native inputs for min and max
                input {
                    r#type: "range",
                    id: "{slider_id}-min",
                    min: "{min}",
                    max: "{max}",
                    step: "{step}",
                    value: "{val_min}",
                    // Localized bound aria-labels (#114).
                    "aria-label": "{locale.format_slider_bound(label.as_deref(), false)}",
                    "aria-valuemin": "{min}",
                    "aria-valuemax": "{max}",
                    "aria-valuenow": "{val_min}",
                    disabled,
                    class: "sd-slider__native sd-slider__native--range",
                    oninput: move |e| {
                        if let Ok(v) = e.value().parse::<f64>() {
                            update_min(v);
                        }
                    },
                }
                input {
                    r#type: "range",
                    id: "{slider_id}-max",
                    min: "{min}",
                    max: "{max}",
                    step: "{step}",
                    value: "{val_max}",
                    "aria-label": "{locale.format_slider_bound(label.as_deref(), true)}",
                    "aria-valuemin": "{min}",
                    "aria-valuemax": "{max}",
                    "aria-valuenow": "{val_max}",
                    disabled,
                    class: "sd-slider__native sd-slider__native--range",
                    oninput: move |e| {
                        if let Ok(v) = e.value().parse::<f64>() {
                            update_max(v);
                        }
                    },
                }

                // Styled visual track
                div { class: "sd-slider__track",
                    div {
                        class: "sd-slider__bar",
                        style: "left: {pct_min}%; width: {bar_width}%;",
                    }
                }

                // Marks
                if !marks.is_empty() {
                    div { class: "sd-slider__marks",
                        for mark in &marks {
                            {
                                let mark_pct = calc_percentage(mark.value, min, max);
                                let mark_class =
                                    slider_mark_class(mark.value >= val_min && mark.value <= val_max);
                                rsx! {
                                    div {
                                        key: "{mark.value}",
                                        class: "{mark_class}",
                                        style: "left: {mark_pct}%;",
                                        if let Some(mlbl) = &mark.label {
                                            span { class: "sd-slider__mark-label", "{mlbl}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Thumbs
                div {
                    class: "sd-slider__thumb-wrapper",
                    style: "left: {pct_min}%;",
                    Tooltip {
                        content: format!("{val_min:.1}"),
                        position: TooltipPosition::Top,
                        opened: Some(tooltip_visible),
                        div { class: "sd-slider__thumb" }
                    }
                }
                div {
                    class: "sd-slider__thumb-wrapper",
                    style: "left: {pct_max}%;",
                    Tooltip {
                        content: format!("{val_max:.1}"),
                        position: TooltipPosition::Top,
                        opened: Some(tooltip_visible),
                        div { class: "sd-slider__thumb" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calc_percentage_bounds() {
        assert_eq!(calc_percentage(0.0, 0.0, 100.0), 0.0);
        assert_eq!(calc_percentage(50.0, 0.0, 100.0), 50.0);
        assert_eq!(calc_percentage(100.0, 0.0, 100.0), 100.0);
        assert_eq!(calc_percentage(-10.0, 0.0, 100.0), 0.0);
        assert_eq!(calc_percentage(150.0, 0.0, 100.0), 100.0);
    }

    #[test]
    fn test_calc_percentage_equal_min_max() {
        assert_eq!(calc_percentage(50.0, 50.0, 50.0), 0.0);
    }

    #[test]
    fn test_snap_to_step() {
        assert_eq!(snap_to_step(4.2, 0.0, 10.0, 1.0), 4.0);
        assert_eq!(snap_to_step(4.7, 0.0, 10.0, 1.0), 5.0);
        assert_eq!(snap_to_step(23.0, 0.0, 100.0, 5.0), 25.0);
        assert_eq!(snap_to_step(105.0, 0.0, 100.0, 10.0), 100.0);
    }

    #[test]
    fn calc_percentage_nan_and_infinity_inputs_do_not_panic() {
        let nan = f64::NAN;
        assert_eq!(calc_percentage(nan, 0.0, 100.0), 0.0);
        assert_eq!(calc_percentage(50.0, nan, 100.0), 0.0);
        assert_eq!(calc_percentage(50.0, 0.0, nan), 0.0);
        // +inf clamps to the upper bound, preserving prior zero-config behavior.
        assert_eq!(calc_percentage(f64::INFINITY, 0.0, 100.0), 100.0);
        assert_eq!(calc_percentage(f64::NEG_INFINITY, 0.0, 100.0), 0.0);
    }

    #[test]
    fn calc_percentage_inverted_range_is_ordered_not_panic() {
        // min > max must not crash: bounds are treated as the swapped interval.
        let pct = calc_percentage(50.0, 100.0, 0.0);
        assert!(pct.is_finite());
        assert!((0.0..=100.0).contains(&pct));
    }

    #[test]
    fn snap_to_step_inverted_range_does_not_panic() {
        let snapped = snap_to_step(50.0, 100.0, 0.0, 5.0);
        assert!(snapped.is_finite());
        assert!((0.0..=100.0).contains(&snapped));
    }

    #[test]
    fn snap_to_step_nan_value_does_not_panic() {
        let snapped = snap_to_step(f64::NAN, 0.0, 100.0, 5.0);
        assert!(snapped.is_finite());
        // NaN value falls back to the ordered lower bound.
        assert_eq!(snapped, 0.0);
    }

    #[test]
    fn snap_to_step_nan_step_falls_back_to_safe_clamp() {
        let snapped = snap_to_step(150.0, 0.0, 100.0, f64::NAN);
        assert_eq!(snapped, 100.0);
    }

    #[test]
    fn test_slider_marks() {
        let m1 = SliderMark::new(10.0, "Start");
        assert_eq!(m1.value, 10.0);
        assert_eq!(m1.label.as_deref(), Some("Start"));

        let m2 = SliderMark::point(50.0);
        assert_eq!(m2.value, 50.0);
        assert_eq!(m2.label, None);
    }
}
