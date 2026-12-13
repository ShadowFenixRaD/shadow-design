use dioxus::prelude::{EventHandler, Key, Signal, WritableExt};

use crate::a11y::ControlSize;

use super::color_math::rgba_to_hex;
use super::types::Rgba;

/// Joins non-empty CSS class tokens with single spaces.
#[must_use]
pub(crate) fn join_classes(parts: &[&str]) -> String {
    parts
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Builds the CSS class list for the `ColorPicker` root container.
#[must_use]
pub(crate) fn picker_container_class(
    size: ControlSize,
    disabled: bool,
    base_override: &str,
    class_modifiers: &str,
    extra: &str,
) -> String {
    let size_modifier = match size {
        ControlSize::Sm => "sd-color-picker--sm",
        ControlSize::Md => "sd-color-picker--md",
        ControlSize::Lg => "sd-color-picker--lg",
    };
    let disabled_modifier = if disabled { "sd-color-picker--disabled" } else { "" };
    join_classes(&[
        "sd-color-picker",
        size_modifier,
        disabled_modifier,
        base_override,
        class_modifiers,
        extra,
    ])
}

/// Builds the CSS class list for the `ColorInput` wrapper.
#[must_use]
pub(crate) fn input_wrapper_class(
    has_error: bool,
    disabled: bool,
    base_override: &str,
    class_modifiers: &str,
    extra: &str,
) -> String {
    let error_modifier = if has_error { "sd-color-input--error" } else { "" };
    let disabled_modifier = if disabled { "sd-color-input--disabled" } else { "" };
    join_classes(&[
        "sd-color-input",
        error_modifier,
        disabled_modifier,
        base_override,
        class_modifiers,
        extra,
    ])
}

/// Builds the CSS class list for the `ColorInput` text field.
#[must_use]
pub(crate) fn input_field_class(has_error: bool) -> String {
    let error_cls = if has_error { "sd-color-input__field--error" } else { "" };
    join_classes(&["sd-color-input__field", error_cls])
}

/// Returns the CSS class string for a quick swatch button.
#[must_use]
pub(crate) fn swatch_button_class(is_active: bool) -> &'static str {
    if is_active {
        "sd-color-picker__swatch sd-color-picker__swatch--active"
    } else {
        "sd-color-picker__swatch"
    }
}

/// Formats an RGBA color for inline CSS `background-color` previews.
#[must_use]
pub(crate) fn preview_css_color(rgba: &Rgba, with_alpha: bool) -> String {
    if with_alpha {
        format!("rgba({}, {}, {}, {:.2})", rgba.r, rgba.g, rgba.b, rgba.a)
    } else {
        rgba_to_hex(rgba, false)
    }
}

/// Computes saturation/brightness deltas for arrow-key navigation in the 2D gradient area.
#[must_use]
pub(crate) fn saturation_step_from_key(key: &Key) -> Option<(f32, f32)> {
    const STEP: f32 = 2.0;
    match key {
        Key::ArrowLeft => Some((-STEP, 0.0)),
        Key::ArrowRight => Some((STEP, 0.0)),
        Key::ArrowUp => Some((0.0, STEP)),
        Key::ArrowDown => Some((0.0, -STEP)),
        _ => None,
    }
}

/// Maps local click coordinates inside the saturation area to `(saturation, brightness)` percentages.
#[must_use]
pub(crate) fn saturation_from_coords(x: f64, y: f64, width: f64, height: f64) -> (f32, f32) {
    let w = width.max(1.0);
    let h = height.max(1.0);
    let s_pct = ((x / w).clamp(0.0, 1.0) * 100.0) as f32;
    let v_pct = ((1.0 - (y / h)).clamp(0.0, 1.0) * 100.0) as f32;
    (s_pct, v_pct)
}

/// Updates the reactive color signal and fires `on_change` if attached.
pub(crate) fn commit_color_change(
    value: &mut Signal<String>,
    on_change: Option<EventHandler<String>>,
    formatted: String,
) {
    value.set(formatted.clone());
    if let Some(handler) = on_change {
        handler.call(formatted);
    }
}
