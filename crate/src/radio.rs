use dioxus::prelude::*;

#[cfg(feature = "icon")]
use shadow_icons::{Icon, IconKind};

/// Orientation for the radio group layout.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RadioOrientation {
    #[default]
    Vertical,
    Horizontal,
}

impl RadioOrientation {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            RadioOrientation::Vertical => "sd-radio-group--vertical",
            RadioOrientation::Horizontal => "sd-radio-group--horizontal",
        }
    }
}

/// Shared context provided by `RadioGroup` to child `Radio` and `RadioCard` components.
#[derive(Clone, PartialEq)]
pub struct RadioContext {
    pub value: Signal<String>,
    pub name: Option<String>,
    pub disabled: bool,
}

/// Builds the CSS class string for the `RadioGroup` wrapper element.
#[must_use]
fn build_radio_group_wrapper_classes(class: &str) -> String {
    let (_, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("radio_group", class);
    ["sd-radio-group-wrapper", class_modifiers.as_str(), class]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Builds the CSS class string for the `RadioGroup` items container.
#[must_use]
fn build_radio_group_items_classes(orientation: RadioOrientation, class: &str) -> String {
    let (base_override, _) =
        crate::util::resolve_component_base_and_modifiers("radio_group", class);
    [
        "sd-radio-group-items",
        orientation.scss_class(),
        base_override.as_str(),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Builds the CSS class string for the `Radio` root `<label>` element.
#[must_use]
fn build_radio_classes(disabled: bool, class: &str) -> String {
    let disabled_class = if disabled { "sd-radio--disabled" } else { "" };
    ["sd-radio", disabled_class, class]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Returns the CSS class string for the visual radio circle indicator.
#[must_use]
fn build_radio_circle_classes(is_selected: bool) -> &'static str {
    if is_selected {
        "sd-radio__circle sd-radio__circle--checked"
    } else {
        "sd-radio__circle"
    }
}

/// Builds the CSS class string for `RadioCard`.
#[must_use]
fn build_radio_card_classes(is_selected: bool, disabled: bool, class: &str) -> String {
    let selected_class = if is_selected { "sd-radio-card--selected" } else { "" };
    let disabled_class = if disabled { "sd-radio-card--disabled" } else { "" };
    ["sd-radio-card", selected_class, disabled_class, class]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Semantic grouping for mutually exclusive radio buttons.
#[component]
pub fn RadioGroup(
    #[props(optional)] value: Option<Signal<String>>,
    #[props(default)] name: Option<String>,
    #[props(default)] orientation: RadioOrientation,
    #[props(default)] label: Option<String>,
    #[props(default)] help_text: Option<String>,
    #[props(default)] error: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
    #[props(default)] children: Element,
) -> Element {
    let value = crate::util::use_controllable_signal(value, String::new);
    let group_id = crate::a11y::use_unique_id("sd-radio-group", id);
    let name_str = name.clone().unwrap_or_else(|| group_id.clone());

    provide_context(RadioContext {
        value,
        name: Some(name_str),
        disabled,
    });

    let wrapper_class = build_radio_group_wrapper_classes(&class);
    let items_class = build_radio_group_items_classes(orientation, &class);
    let is_err = error.is_some();

    rsx! {
        div {
            class: "{wrapper_class}",
            role: "radiogroup",
            "aria-labelledby": label.as_ref().map(|_| format!("{group_id}-label")),
            "aria-invalid": if is_err { "true" } else { "false" },

            if let Some(lbl) = &label {
                span {
                    id: "{group_id}-label",
                    class: "sd-radio-group-label",
                    "{lbl}"
                }
            }

            div {
                class: "{items_class}",
                {children}
            }

            if let Some(err) = &error {
                p {
                    class: "sd-radio-group-error",
                    role: "alert",
                    shadow_icons::Icon { kind: shadow_icons::IconKind::AlertCircle, size: 14 }
                    span { "{err}" }
                }
            } else if let Some(help) = &help_text {
                p { class: "sd-radio-group-help", "{help}" }
            }
        }
    }
}

/// Classic circular radio button with an animated center dot and label/description.
#[component]
pub fn Radio(
    value: String,
    #[props(default)] checked: Option<Signal<String>>,
    #[props(default)] name: Option<String>,
    #[props(default)] label: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
    #[props(default)] on_change: Option<EventHandler<String>>,
) -> Element {
    let ctx = try_use_context::<RadioContext>();
    let active_signal = checked.or_else(|| ctx.as_ref().map(|c| c.value));
    let parent_disabled = ctx.as_ref().is_some_and(|c| c.disabled);
    let is_disabled = disabled || parent_disabled;
    let group_name = name.or_else(|| ctx.and_then(|c| c.name));

    let radio_id = crate::a11y::use_unique_id("sd-radio", id);
    let is_selected = active_signal.is_some_and(|s| *s.read() == value);

    let root_class = build_radio_classes(is_disabled, &class);
    let circle_class = build_radio_circle_classes(is_selected);

    let value_for_click = value.clone();
    let handle_select = move || {
        if !is_disabled {
            if let Some(mut sig) = active_signal {
                *sig.write() = value_for_click.clone();
            }
            if let Some(handler) = on_change {
                handler.call(value_for_click.clone());
            }
        }
    };

    rsx! {
        label {
            r#for: "{radio_id}",
            class: "{root_class}",
            onclick: {
                let handle = handle_select;
                move |_| {
                    handle();
                }
            },

            input {
                r#type: "radio",
                id: "{radio_id}",
                name: group_name.as_deref().unwrap_or_default(),
                value: "{value}",
                checked: is_selected,
                disabled: is_disabled,
                class: "sd-radio__input sr-only",
                tabindex: "-1",
                "aria-hidden": "true",
            }

            span {
                class: "{circle_class}",
                span { class: "sd-radio__dot" }
            }

            if label.is_some() || description.is_some() {
                span { class: "sd-radio__content",
                    if let Some(lbl) = &label {
                        span { class: "sd-radio__label", "{lbl}" }
                    }
                    if let Some(desc) = &description {
                        span { class: "sd-radio__description", "{desc}" }
                    }
                }
            }
        }
    }
}

/// Rich radio selection card with icon, title, description, optional badge, and active glow.
#[component]
pub fn RadioCard(
    value: String,
    #[props(default)] checked: Option<Signal<String>>,
    #[props(default)] name: Option<String>,
    #[props(default)] title: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] icon: Option<IconKind>,
    #[props(default)] badge: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
    #[props(default)] on_change: Option<EventHandler<String>>,
    #[props(default)] children: Element,
) -> Element {
    let ctx = try_use_context::<RadioContext>();
    let active_signal = checked.or_else(|| ctx.as_ref().map(|c| c.value));
    let parent_disabled = ctx.as_ref().is_some_and(|c| c.disabled);
    let is_disabled = disabled || parent_disabled;
    let group_name = name.or_else(|| ctx.and_then(|c| c.name));

    let card_id = crate::a11y::use_unique_id("sd-radio-card", id);
    let is_selected = active_signal.is_some_and(|s| *s.read() == value);

    let card_class = build_radio_card_classes(is_selected, is_disabled, &class);
    let circle_class = build_radio_circle_classes(is_selected);
    let val_click1 = value.clone();
    let val_click2 = value.clone();

    rsx! {
        div {
            class: "{card_class}",
            role: "radio",
            "aria-checked": "{is_selected}",
            tabindex: if is_disabled { "-1" } else { "0" },
            onclick: move |e| {
                e.prevent_default();
                if !is_disabled {
                    if let Some(mut sig) = active_signal {
                        *sig.write() = val_click1.clone();
                    }
                    if let Some(handler) = on_change {
                        handler.call(val_click1.clone());
                    }
                }
            },
            onkeydown: move |e| {
                if (e.key() == Key::Enter || e.key() == Key::Character(" ".to_string())) && !is_disabled {
                    e.prevent_default();
                    if let Some(mut sig) = active_signal {
                        *sig.write() = val_click2.clone();
                    }
                    if let Some(handler) = on_change {
                        handler.call(val_click2.clone());
                    }
                }
            },

            input {
                r#type: "radio",
                id: "{card_id}",
                name: group_name.as_deref().unwrap_or_default(),
                value: "{value}",
                checked: is_selected,
                disabled: is_disabled,
                class: "sr-only",
            }

            div { class: "sd-radio-card__header",
                div { class: "flex items-center gap-3",
                    if let Some(ic) = icon {
                        span { class: "sd-radio-card__icon",
                            Icon { kind: ic, size: 20 }
                        }
                    }

                    div { class: "flex flex-col",
                        if let Some(t) = &title {
                            span { class: "sd-radio-card__title", "{t}" }
                        }
                        if let Some(desc) = &description {
                            span { class: "sd-radio-card__description", "{desc}" }
                        }
                    }
                }

                div { class: "flex items-center gap-2",
                    if let Some(b) = &badge {
                        span { class: "sd-radio-card__badge", "{b}" }
                    }

                    span {
                        class: "{circle_class}",
                        span { class: "sd-radio__dot" }
                    }
                }
            }

            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_radio_orientation_classes() {
        assert_eq!(RadioOrientation::Vertical.scss_class(), "sd-radio-group--vertical");
        assert_eq!(RadioOrientation::Horizontal.scss_class(), "sd-radio-group--horizontal");
    }

    #[test]
    fn test_radio_orientation_default() {
        assert_eq!(RadioOrientation::default(), RadioOrientation::Vertical);
    }
}
