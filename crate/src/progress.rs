use dioxus::prelude::*;

/// Available sizes for the progress bar.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum ProgressSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ProgressSize {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            ProgressSize::Sm => "sd-progress--sm",
            ProgressSize::Md => "sd-progress--md",
            ProgressSize::Lg => "sd-progress--lg",
        }
    }
}

/// Semantic color variants for `Progress`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum ProgressVariant {
    #[default]
    Primary,
    Success,
    Warning,
    Danger,
}

impl ProgressVariant {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            ProgressVariant::Primary => "sd-progress--primary",
            ProgressVariant::Success => "sd-progress--success",
            ProgressVariant::Warning => "sd-progress--warning",
            ProgressVariant::Danger => "sd-progress--danger",
        }
    }
}

/// ProgressBar / Progress component for displaying upload progress, chunk transfers, and beacon scans.
#[component]
pub fn ProgressBar(
    #[props(default = 0.0)] value: f32,
    #[props(default)] size: ProgressSize,
    #[props(default)] variant: ProgressVariant,
    #[props(default)] indeterminate: bool,
    #[props(default)] show_label: bool,
    #[props(default)] label: Option<String>,
    #[props(default)] class: String,
) -> Element {
    // Panic-free clamp: NaN maps to 0.0 instead of panicking (issue #101).
    let clamped_val = crate::util::clamp_f32(value, 0.0, 100.0);
    let size_class = size.scss_class();
    let variant_class = variant.scss_class();
    let indeterminate_class = if indeterminate {
        "sd-progress--indeterminate"
    } else {
        ""
    };

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("progress", &class);

    let display_label = if let Some(lbl) = label {
        lbl
    } else if show_label && !indeterminate {
        format!("{:.0}%", clamped_val)
    } else {
        String::new()
    };

    let bar_width = if indeterminate {
        "100%".to_string()
    } else {
        format!("{:.1}%", clamped_val)
    };

    rsx! {
        div {
            class: "sd-progress-wrapper {class}",
            if !display_label.is_empty() {
                div {
                    class: "sd-progress__header",
                    span { class: "sd-progress__label", "{display_label}" }
                }
            }
            div {
                class: "sd-progress {size_class} {variant_class} {indeterminate_class} {base_override} {class_modifiers}",
                role: "progressbar",
                aria_valuenow: (!indeterminate).then(|| format!("{clamped_val}")),
                aria_valuemin: "0",
                aria_valuemax: "100",

                div {
                    class: "sd-progress__bar",
                    style: "width: {bar_width};",
                }
            }
        }
    }
}

/// Alias per `ProgressBar` per convenienza.
pub use ProgressBar as Progress;

#[cfg(test)]
mod tests {
    /// Mirrors the component's internal clamping expression.
    fn clamped(value: f32) -> f32 {
        crate::util::clamp_f32(value, 0.0, 100.0)
    }

    #[test]
    fn clamps_within_range() {
        assert_eq!(clamped(42.5), 42.5);
        assert_eq!(clamped(-10.0), 0.0);
        assert_eq!(clamped(150.0), 100.0);
    }

    #[test]
    fn nan_does_not_panic_and_defaults_to_zero() {
        assert_eq!(clamped(f32::NAN), 0.0);
    }

    #[test]
    fn infinities_are_clamped() {
        assert_eq!(clamped(f32::INFINITY), 100.0);
        assert_eq!(clamped(f32::NEG_INFINITY), 0.0);
    }
}
