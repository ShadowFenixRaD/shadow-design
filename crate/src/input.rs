use shadow_icons::{Icon, IconKind, RenderSvgIcon, SvgIcon};
use crate::close_button::{CloseButton, CloseButtonSize, CloseButtonVariant};
use crate::a11y::ControlSize;
use dioxus::prelude::*;

#[component]
pub fn TextInput(
    #[props(optional)] value: Option<Signal<String>>,
    #[props(default)] size: ControlSize,
    #[props(default)] label: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] help_text: Option<String>,
    #[props(default)] error: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] clearable: bool,
    #[props(default)] glow: Option<bool>,
    #[props(default)] left_icon: Option<SvgIcon>,
    #[props(default)] right_icon: Option<SvgIcon>,
    #[props(default)] on_left_icon_click: Option<EventHandler<MouseEvent>>,
    #[props(default)] on_right_icon_click: Option<EventHandler<MouseEvent>>,
    #[props(default)] left_icon_label: Option<String>,
    #[props(default)] right_icon_label: Option<String>,
    #[props(default)] input_type: Option<String>,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
) -> Element {
    let mut value = crate::util::use_controllable_signal(value, String::new);
    let itype = input_type.unwrap_or_else(|| "text".to_string());
    let input_id = crate::a11y::use_unique_id("sd-input", id);
    let help_id = if help_text.is_some() {
        Some(format!("{}-help", input_id))
    } else {
        None
    };
    let err_id = if error.is_some() {
        Some(format!("{}-err", input_id))
    } else {
        None
    };
    let described_by = match (&help_id, &err_id) {
        (Some(h), Some(e)) => Some(format!("{} {}", h, e)),
        (Some(h), None) => Some(h.clone()),
        (None, Some(e)) => Some(e.clone()),
        (None, None) => None,
    };

    let resolved = crate::util::resolve_component_theme("input", size, glow, &class, "sd-input--glow");
    let base_override = resolved.base_override;
    let class_modifiers = resolved.class_modifiers;
    let radius_class = resolved.radius_class;
    let glow_class = resolved.glow_class;

    #[cfg(feature = "theme")]
    let error_class = crate::theme::use_theme().read().input_border_class(error.is_some()).to_string();
    #[cfg(not(feature = "theme"))]
    let error_class = if error.is_some() { "sd-input--error".to_string() } else { String::new() };

    let has_clear = clearable && !value().is_empty() && !disabled;
    let has_left = left_icon.is_some();
    let has_right = right_icon.is_some() || has_clear;
    let is_left_custom = matches!(&left_icon, Some(SvgIcon::Custom(_)));
    let is_right_custom = matches!(&right_icon, Some(SvgIcon::Custom(_)));
    let left_pointer_style = if is_left_custom {
        "pointer-events: auto;"
    } else {
        "pointer-events: none;"
    };
    let right_pointer_style = if is_right_custom {
        "pointer-events: auto;"
    } else {
        "pointer-events: none;"
    };

    let icon_class = match (has_left, has_right) {
        (true, true) => "sd-input--has-both-icons",
        (true, false) => "sd-input--has-left-icon",
        (false, true) => "sd-input--has-right-icon",
        (false, false) => "",
    };

    let size_class = format!("sd-input{}", size.class_modifier());
    let locale = crate::locale::use_locale();

    rsx! {
        div {
            class: "sd-input-wrapper {class_modifiers} {class}",
            if let Some(lbl) = label {
                label {
                    r#for: "{input_id}",
                    class: "sd-input-label",
                    "{lbl}"
                }
            }
            div {
                class: "sd-input-container",
                if let Some(licon) = left_icon {
                    if let Some(handler) = on_left_icon_click {
                        button {
                            r#type: "button",
                            class: "sd-input-icon sd-input-icon--left sd-input-icon--interactive",
                            "aria-label": left_icon_label.as_deref(),
                            title: left_icon_label.as_deref(),
                            onclick: move |e: MouseEvent| {
                                e.stop_propagation();
                                handler.call(e);
                            },
                            RenderSvgIcon { icon: licon, size: 16 }
                        }
                    } else {
                        div {
                            class: "sd-input-icon sd-input-icon--left",
                            style: "{left_pointer_style}",
                            RenderSvgIcon { icon: licon, size: 16 }
                        }
                    }
                }
                input {
                    r#type: "{itype}",
                    id: "{input_id}",
                    value: "{value}",
                    placeholder: placeholder.as_deref().unwrap_or_default(),
                    disabled,
                    "aria-invalid": if error.is_some() { "true" } else { "false" },
                    "aria-describedby": described_by.as_deref(),
                    class: "sd-input {size_class} {base_override} {icon_class} {error_class} {radius_class} {glow_class}",
                    oninput: move |e| {
                        *value.write() = e.value();
                    },
                }
                if has_clear {
                    CloseButton {
                        size: CloseButtonSize::Sm,
                        variant: CloseButtonVariant::Transparent,
                        aria_label: locale.clear_text.clone(),
                        class: "sd-input-icon sd-input-icon--right sd-input-icon--interactive",
                        onclick: move |e: MouseEvent| {
                            e.stop_propagation();
                            *value.write() = String::new();
                        },
                    }
                } else if let Some(ricon) = right_icon {
                    if let Some(handler) = on_right_icon_click {
                        button {
                            r#type: "button",
                            class: "sd-input-icon sd-input-icon--right sd-input-icon--interactive",
                            "aria-label": right_icon_label.as_deref(),
                            title: right_icon_label.as_deref(),
                            onclick: move |e: MouseEvent| {
                                e.stop_propagation();
                                handler.call(e);
                            },
                            RenderSvgIcon { icon: ricon, size: 16 }
                        }
                    } else {
                        div {
                            class: "sd-input-icon sd-input-icon--right",
                            style: "{right_pointer_style}",
                            RenderSvgIcon { icon: ricon, size: 16 }
                        }
                    }
                }
            }
            if let Some(err) = error.as_ref() {
                div {
                    id: err_id.as_deref().unwrap_or(""),
                    class: "sd-input-error",
                    role: "alert",
                    Icon { kind: IconKind::AlertCircle, size: 14, class: "sd-input-error__icon" }
                    span { "{err}" }
                }
            }
            if let Some(help) = help_text.as_ref() {
                div {
                    id: help_id.as_deref().unwrap_or(""),
                    class: "sd-input-help",
                    "{help}"
                }
            }
        }
    }
}
