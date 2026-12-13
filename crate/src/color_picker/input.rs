use dioxus::prelude::*;

use crate::a11y::{use_unique_id, ControlSize};
use crate::close_button::{CloseButton, CloseButtonSize, CloseButtonVariant};

use super::color_math::{format_color, parse_color, parse_hex, parse_rgb};
use super::logic::{
    commit_color_change, input_field_class, input_wrapper_class, preview_css_color,
};
use super::picker::ColorPicker;
use super::types::{default_color_swatches, ColorFormat};

/// Properties for configuring the [`ColorInput`] form control.
#[derive(Props, Clone, PartialEq)]
pub struct ColorInputProps {
    /// Reactive string signal holding the current color value.
    #[props(optional)]
    pub value: Option<Signal<String>>,
    /// Format used for displaying and parsing the color (Hex, Rgb, Hsl).
    #[props(default = ColorFormat::Hex)]
    pub format: ColorFormat,
    /// Whether the color includes alpha transparency.
    #[props(default = false)]
    pub with_alpha: bool,
    /// Quick swatches shown in the popover picker.
    #[props(default = default_color_swatches())]
    pub swatches: Vec<String>,
    /// Label text displayed above the input.
    #[props(default)]
    pub label: Option<String>,
    /// Helper or description text displayed below the input.
    #[props(default)]
    pub description: Option<String>,
    /// Error message string. If present, highlights the input in an error state.
    #[props(default)]
    pub error: Option<String>,
    /// Placeholder text for the input when empty.
    #[props(default)]
    pub placeholder: Option<String>,
    /// Whether the input is disabled and non-interactive.
    #[props(default = false)]
    pub disabled: bool,
    /// Whether to display a clear button when the input is not empty.
    #[props(default = false)]
    pub clearable: bool,
    /// Optional additional CSS class names.
    #[props(default)]
    pub class: Option<String>,
    /// Callback triggered whenever the color value changes.
    #[props(default)]
    pub on_change: Option<EventHandler<String>>,
}

/// Form input with an interactive color swatch button and an anchored
/// popover dropdown [`ColorPicker`].
#[component]
pub fn ColorInput(props: ColorInputProps) -> Element {
    let mut value = crate::util::use_controllable_signal(props.value, || "#a855f7".to_string());
    let mut is_open = use_signal(|| false);
    let input_id = use_unique_id("color-input", None);

    let extra_class = props.class.as_deref().unwrap_or("");
    let resolved = crate::util::resolve_component_theme(
        "color_input",
        ControlSize::Md,
        None,
        extra_class,
        "",
    );

    let current_str = value.read().clone();
    let rgba = parse_color(&current_str);
    let swatch_color = preview_css_color(&rgba, props.with_alpha);
    let has_error = props.error.is_some();

    let wrapper_class = input_wrapper_class(
        has_error,
        props.disabled,
        &resolved.base_override,
        &resolved.class_modifiers,
        extra_class,
    );
    let input_class = input_field_class(has_error);

    let format_text = props.format;
    let alpha_text = props.with_alpha;
    let on_change = props.on_change;

    rsx! {
        div { class: "{wrapper_class}",
            if let Some(lbl) = &props.label {
                label {
                    class: "sd-color-input__label",
                    r#for: "{input_id}",
                    "{lbl}"
                }
            }

            div { class: "sd-color-input__container",
                button {
                    r#type: "button",
                    class: "sd-color-input__swatch-btn",
                    style: "background-color: {swatch_color};",
                    disabled: props.disabled,
                    title: "Open color picker",
                    aria_haspopup: "dialog",
                    aria_expanded: if *is_open.read() { "true" } else { "false" },
                    onclick: move |_| {
                        if !props.disabled {
                            let cur = *is_open.read();
                            is_open.set(!cur);
                        }
                    },
                }

                input {
                    id: "{input_id}",
                    r#type: "text",
                    class: "{input_class}",
                    value: "{current_str}",
                    placeholder: props.placeholder.as_deref().unwrap_or("#a855f7"),
                    disabled: props.disabled,
                    oninput: move |evt: FormEvent| {
                        let text = evt.value();
                        if let Some(parsed) = parse_hex(&text).or_else(|| parse_rgb(&text)) {
                            let formatted = format_color(&parsed, format_text, alpha_text);
                            commit_color_change(&mut value, on_change, formatted);
                        } else {
                            value.set(text);
                        }
                    },
                }

                if props.clearable && !current_str.is_empty() && !props.disabled {
                    CloseButton {
                        size: CloseButtonSize::Sm,
                        variant: CloseButtonVariant::Subtle,
                        aria_label: "Clear color".to_string(),
                        class: "sd-color-input__clear-btn",
                        onclick: move |_| {
                            commit_color_change(&mut value, on_change, String::new());
                        },
                    }
                }
            }

            if let Some(err) = &props.error {
                span { class: "sd-color-input__error-text", "{err}" }
            } else if let Some(desc) = &props.description {
                span { class: "sd-color-input__desc-text", "{desc}" }
            }

            if *is_open.read() && !props.disabled {
                div {
                    class: "sd-color-input__backdrop",
                    onclick: move |_| is_open.set(false),
                }
                div { class: "sd-color-input__popover",
                    ColorPicker {
                        value: value,
                        format: props.format,
                        with_alpha: props.with_alpha,
                        swatches: props.swatches.clone(),
                        on_change: props.on_change,
                    }
                }
            }
        }
    }
}
