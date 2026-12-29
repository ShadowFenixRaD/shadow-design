use dioxus::prelude::*;

use shadow_icons::{RenderSvgIcon, SvgIcon};

/// Size of the SegmentedControl.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum SegmentedControlSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl SegmentedControlSize {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            SegmentedControlSize::Sm => "sd-segmented-control--sm",
            SegmentedControlSize::Md => "sd-segmented-control--md",
            SegmentedControlSize::Lg => "sd-segmented-control--lg",
        }
    }
}

/// Option for the `SegmentedControl` component.
#[derive(Clone, PartialEq, Debug)]
pub struct SegmentOption {
    pub value: String,
    pub label: String,
    pub icon: Option<SvgIcon>,
    pub disabled: bool,
}

impl SegmentOption {
    #[must_use]
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new_inner(value.into(), label.into())
    }

    #[must_use]
    fn new_inner(value: String, label: String) -> Self {
        Self {
            value,
            label,
            icon: None,
            disabled: false,
        }
    }

    #[must_use]
    pub fn with_icon(mut self, icon: SvgIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Builds the CSS class string for the `SegmentedControl` root container.
#[must_use]
fn build_segmented_control_classes(
    size: SegmentedControlSize,
    full_width: bool,
    disabled: bool,
    class: &str,
) -> String {
    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("segmented_control", class);
    let full_width_class = if full_width {
        "sd-segmented-control--full-width"
    } else {
        ""
    };
    let disabled_class = if disabled {
        "sd-segmented-control--disabled"
    } else {
        ""
    };
    [
        "sd-segmented-control",
        size.scss_class(),
        full_width_class,
        disabled_class,
        base_override.as_str(),
        class_modifiers.as_str(),
        class,
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Builds the CSS class string for a single `SegmentedControl` item button.
#[must_use]
fn build_segment_item_classes(is_active: bool, is_disabled: bool) -> String {
    let active_class = if is_active {
        "sd-segmented-control__item--active"
    } else {
        ""
    };
    let opt_disabled_class = if is_disabled {
        "sd-segmented-control__item--disabled"
    } else {
        ""
    };
    [
        "sd-segmented-control__item",
        active_class,
        opt_disabled_class,
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Tactile horizontal segmented selector with active theme highlight.
#[component]
pub fn SegmentedControl(
    #[props(default)] options: Vec<SegmentOption>,
    #[props(optional)] value: Option<Signal<String>>,
    #[props(default)] size: SegmentedControlSize,
    #[props(default)] full_width: bool,
    #[props(default)] disabled: bool,
    #[props(default)] on_change: Option<EventHandler<String>>,
    #[props(default)] class: String,
) -> Element {
    let mut value = crate::util::use_controllable_signal(value, || {
        options.first().map(|o| o.value.clone()).unwrap_or_default()
    });
    let root_class = build_segmented_control_classes(size, full_width, disabled, &class);
    let current_val = value();

    rsx! {
        div {
            class: "{root_class}",
            role: "radiogroup",

            for option in options {
                {
                    let is_active = option.value == current_val;
                    let opt_val = option.value.clone();
                    let is_opt_disabled = disabled || option.disabled;
                    let item_class = build_segment_item_classes(is_active, is_opt_disabled);

                    rsx! {
                        button {
                            key: "{option.value}",
                            r#type: "button",
                            role: "radio",
                            aria_checked: "{is_active}",
                            disabled: is_opt_disabled,
                            class: "{item_class}",
                            onclick: {
                                let opt_val_click = opt_val.clone();
                                move |_| {
                                    if !is_opt_disabled {
                                        *value.write() = opt_val_click.clone();
                                        if let Some(handler) = &on_change {
                                            handler.call(opt_val_click.clone());
                                        }
                                    }
                                }
                            },

                            if let Some(opt_icon) = option.icon {
                                RenderSvgIcon {
                                    icon: opt_icon,
                                    size: 14,
                                    class: "sd-segmented-control__icon".to_string(),
                                }
                            }

                            span {
                                class: "sd-segmented-control__label",
                                "{option.label}"
                            }
                        }
                    }
                }
            }
        }
    }
}
