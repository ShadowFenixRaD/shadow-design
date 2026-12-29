use crate::a11y::ControlSize;
use crate::close_button::{CloseButton, CloseButtonSize, CloseButtonVariant};
use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind, RenderSvgIcon, SvgIcon};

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

/// Returns the BEM modifier class for leading/trailing icon padding.
#[must_use]
fn input_icon_class(has_left: bool, has_right: bool) -> &'static str {
    match (has_left, has_right) {
        (true, true) => "sd-input--has-both-icons",
        (true, false) => "sd-input--has-left-icon",
        (false, true) => "sd-input--has-right-icon",
        (false, false) => "",
    }
}

/// Returns the pointer-events CSS style for non-interactive icon wrappers.
#[must_use]
fn icon_pointer_style(is_custom: bool) -> &'static str {
    if is_custom {
        "pointer-events: auto;"
    } else {
        "pointer-events: none;"
    }
}

/// Clears the value and notifies `on_change` with the new (empty) value.
///
/// Clearing is a value-change event (library convention, see issue #158):
/// sibling components (`Textarea`, single/multi `Select`) all fire their
/// change callback on clear, so parents tracking state through `on_change`
/// (dirty-tracking, validation, server sync) stay in sync with the field.
fn clear_input_value(value: &mut Signal<String>, on_change: &Option<EventHandler<String>>) {
    *value.write() = String::new();
    if let Some(h) = on_change {
        h.call(String::new());
    }
}

/// Builds the CSS class string for the `TextInput` wrapper element.
#[must_use]
fn build_input_wrapper_classes(class: &str) -> String {
    let (_, class_modifiers) = crate::util::resolve_component_base_and_modifiers("input", class);
    ["sd-input-wrapper", class_modifiers.as_str(), class]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Builds the CSS class string for the `<input>` element inside `TextInput`.
#[must_use]
fn build_input_classes(
    size: ControlSize,
    has_left: bool,
    has_right: bool,
    has_error: bool,
    glow: Option<bool>,
    class: &str,
) -> String {
    let resolved =
        crate::util::resolve_component_theme("input", size, glow, class, "sd-input--glow");
    let error_class = if has_error { "sd-input--error" } else { "" };
    let size_class = format!("sd-input{}", size.class_modifier());
    [
        "sd-input",
        size_class.as_str(),
        resolved.base_override.as_str(),
        input_icon_class(has_left, has_right),
        error_class,
        resolved.radius_class.as_str(),
        resolved.glow_class.as_str(),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

#[component]
pub fn TextInput(
    #[props(optional)] value: Option<Signal<String>>,
    #[props(default)] size: ControlSize,
    #[props(default)] label: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] description: Option<String>,
    /// Legacy alias for `description`; ignored when `description` is set.
    #[props(default)]
    help_text: Option<String>,
    #[props(default)] error: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] required: bool,
    #[props(default)] clearable: bool,
    #[props(default)] glow: Option<bool>,
    #[props(default)] left_icon: Option<SvgIcon>,
    #[props(default)] right_icon: Option<SvgIcon>,
    #[props(default)] on_left_icon_click: Option<EventHandler<MouseEvent>>,
    #[props(default)] on_right_icon_click: Option<EventHandler<MouseEvent>>,
    #[props(default)] left_icon_label: Option<String>,
    #[props(default)] right_icon_label: Option<String>,
    #[props(default)] input_type: Option<String>,
    /// Callback fired on every input change with the current text value.
    #[props(default)]
    on_change: Option<EventHandler<String>>,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut value = crate::util::use_controllable_signal(value, String::new);
    let description = description.or(help_text);
    let itype = input_type.unwrap_or_else(|| "text".to_string());
    let input_id = crate::a11y::use_unique_id("sd-input", id);
    let help_id = description.as_ref().map(|_| format!("{input_id}-help"));
    let err_id = error.as_ref().map(|_| format!("{input_id}-err"));
    let described_by = build_described_by(help_id.as_deref(), err_id.as_deref());

    let has_clear = clearable && !value().is_empty() && !disabled;
    let has_left = left_icon.is_some();
    let has_right = right_icon.is_some() || has_clear;
    let left_pointer_style = icon_pointer_style(matches!(&left_icon, Some(SvgIcon::Custom(_))));
    let right_pointer_style = icon_pointer_style(matches!(&right_icon, Some(SvgIcon::Custom(_))));

    let wrapper_class = build_input_wrapper_classes(&class);
    let input_class = build_input_classes(size, has_left, has_right, error.is_some(), glow, &class);
    let locale = crate::locale::use_locale();

    rsx! {
        div {
            class: "{wrapper_class}",
            if let Some(lbl) = label {
                label {
                    r#for: "{input_id}",
                    class: "sd-input-label",
                    "{lbl}"
                    if required {
                        span {
                            class: "sd-input-required",
                            "aria-hidden": "true",
                            " *"
                        }
                    }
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
                    required,
                    "aria-required": if required { "true" } else { "false" },
                    "aria-invalid": if error.is_some() { "true" } else { "false" },
                    "aria-describedby": described_by.as_deref(),
                    class: "{input_class}",
                    oninput: move |e| {
                        let new_val = e.value();
                        *value.write() = new_val.clone();
                        if let Some(h) = &on_change {
                            h.call(new_val);
                        }
                    },
                    ..attributes,
                }
                if has_clear {
                    CloseButton {
                        size: CloseButtonSize::Sm,
                        variant: CloseButtonVariant::Transparent,
                        aria_label: locale.clear_text.clone(),
                        class: "sd-input-icon sd-input-icon--right sd-input-icon--interactive",
                        onclick: move |e: MouseEvent| {
                            e.stop_propagation();
                            clear_input_value(&mut value, &on_change);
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
            if let Some(help) = description.as_ref() {
                div {
                    id: help_id.as_deref().unwrap_or(""),
                    class: "sd-input-help",
                    "{help}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Regression test for issue #158: clearing the value must fire
    /// `on_change` with an empty string, matching the `Textarea` and
    /// `Select` convention, instead of silently skipping the callback.
    #[test]
    fn test_clear_fires_on_change_with_empty_string() {
        let mut dom = VirtualDom::new(|| {
            let mut value = use_signal(|| "hello".to_string());
            let mut seen = use_signal(Vec::<String>::new);
            let on_change: Option<EventHandler<String>> =
                Some(EventHandler::new(move |v: String| {
                    seen.write().push(v);
                }));

            clear_input_value(&mut value, &on_change);

            assert_eq!(value(), String::new(), "clear must empty the value");
            assert_eq!(
                seen(),
                vec![String::new()],
                "clear must notify on_change exactly once, with an empty string"
            );

            rsx! { div {} }
        });
        dom.rebuild_in_place();
    }

    /// Clearing without an `on_change` handler must still empty the value
    /// (zero-config behavior unchanged).
    #[test]
    fn test_clear_without_on_change_still_empties_value() {
        let mut dom = VirtualDom::new(|| {
            let mut value = use_signal(|| "hello".to_string());

            clear_input_value(&mut value, &None);

            assert_eq!(value(), String::new());

            rsx! { div {} }
        });
        dom.rebuild_in_place();
    }
}
