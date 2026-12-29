use dioxus::prelude::*;

use crate::a11y::ControlSize;

/// Builds the CSS class string for the `Switch` root container.
#[must_use]
fn build_switch_root_classes(disabled: bool, class: &str) -> String {
    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("switch", class);
    let disabled_class = if disabled { "sd-switch--disabled" } else { "" };
    [
        "sd-switch",
        base_override.as_str(),
        disabled_class,
        class_modifiers.as_str(),
        class,
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Builds the CSS class string for the `Switch` track button.
#[must_use]
fn build_switch_track_classes(
    is_checked: bool,
    glow: Option<bool>,
    size: ControlSize,
    class: &str,
) -> String {
    let checked_class = if is_checked {
        "sd-switch__track--checked"
    } else {
        ""
    };
    let effective_glow = if is_checked { glow } else { Some(false) };
    let resolved = crate::util::resolve_component_theme(
        "switch",
        size,
        effective_glow,
        class,
        "sd-switch__track--glow",
    );
    let size_class = format!("sd-switch__track{}", size.class_modifier());
    [
        "sd-switch__track",
        size_class.as_str(),
        checked_class,
        resolved.glow_class.as_str(),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Returns the CSS class string for the `Switch` thumb element.
#[must_use]
fn switch_thumb_class(is_checked: bool) -> &'static str {
    if is_checked {
        "sd-switch__thumb sd-switch__thumb--checked"
    } else {
        "sd-switch__thumb"
    }
}

#[component]
pub fn Switch(
    #[props(optional)] checked: Option<Signal<bool>>,
    #[props(default)] label: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] glow: Option<bool>,
    #[props(default)] size: ControlSize,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
    #[props(default)] on_change: Option<EventHandler<bool>>,
    /// Extra native/global attributes (aria-*, data-*, style, ...) spread onto the focusable track `<button>`.
    /// Custom CSS classes should be passed via the `class` prop instead.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let checked = crate::util::use_controllable_signal(checked, || false);
    let is_checked = *checked.read();
    let switch_id = crate::a11y::use_unique_id("sd-switch", id);
    let label_id = label.as_ref().map(|_| format!("{switch_id}-label"));
    let desc_id = description.as_ref().map(|_| format!("{switch_id}-desc"));

    let root_class = build_switch_root_classes(disabled, &class);
    let track_class = build_switch_track_classes(is_checked, glow, size, &class);
    let thumb_class = switch_thumb_class(is_checked);

    let do_toggle = move || {
        if !disabled {
            let next = !*checked.read();
            let mut checked = checked;
            *checked.write() = next;
            if let Some(handler) = on_change.as_ref() {
                handler.call(next);
            }
        }
    };

    rsx! {
        div {
            class: "{root_class}",
            button {
                r#type: "button",
                role: "switch",
                id: "{switch_id}",
                class: "{track_class}",
                disabled: disabled,
                "aria-checked": if is_checked { "true" } else { "false" },
                "aria-labelledby": label_id.as_deref(),
                "aria-describedby": desc_id.as_deref(),
                onclick: move |_| do_toggle(),
                ..attributes,
                span {
                    class: "{thumb_class}",
                    "aria-hidden": "true",
                }
            }
            if label.is_some() || description.is_some() {
                div {
                    class: "sd-switch__label-group",
                    onclick: move |_| do_toggle(),
                    if let Some(lbl) = label {
                        span {
                            id: label_id.as_deref(),
                            class: "sd-switch__label",
                            "{lbl}"
                        }
                    }
                    if let Some(desc) = description {
                        span {
                            id: desc_id.as_deref(),
                            class: "sd-switch__description",
                            "{desc}"
                        }
                    }
                }
            }
        }
    }
}
