use dioxus::prelude::*;

use shadow_icons::{Icon, IconKind};

// Shared roving-tabindex / keyboard-navigation rules (issue #88), the same
// ones the tablist uses since issues #93/#212.
use crate::roving::{
    keyboard_nav_target, roving_tabindex_stop, KeyboardDirection, RegisteredOption,
};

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

/// Internal coordination state for keyboard navigation inside a
/// `RadioGroup` (issue #88, WAI-ARIA radiogroup pattern). Provided by
/// `RadioGroup` and consumed by `Radio`/`RadioCard`; crate-private and not
/// part of the public API.
#[derive(Clone)]
pub(crate) struct RadioNavCtx {
    /// Registry of mounted radio options in render order (see
    /// [`crate::roving`]); entries are inserted/refreshed by post-render
    /// effects and removed on unmount, never from a render body.
    options: Signal<Vec<RegisteredOption>>,
    /// Value of the option that should receive DOM focus next. The keyboard
    /// handler sets this; the matching `Radio`/`RadioCard` consumes it
    /// (resets to `None`) and moves focus onto its own element.
    focus_request: Signal<Option<String>>,
}

/// Applies a radio selection: writes the shared value signal (when present)
/// and fires the optional `on_change` handler with the selected value.
fn apply_selection(
    active: Option<Signal<String>>,
    on_change: Option<EventHandler<String>>,
    value: String,
) {
    if let Some(mut sig) = active {
        *sig.write() = value.clone();
    }
    if let Some(handler) = on_change {
        handler.call(value);
    }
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
    let selected_class = if is_selected {
        "sd-radio-card--selected"
    } else {
        ""
    };
    let disabled_class = if disabled {
        "sd-radio-card--disabled"
    } else {
        ""
    };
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

    // Keyboard-navigation coordination for the group (issue #88): the
    // options registry and the DOM focus request channel shared by the
    // child `Radio`/`RadioCard` components.
    let nav_options = use_signal(Vec::new);
    let nav_focus_request = use_signal(|| None);
    provide_context(RadioNavCtx {
        options: nav_options,
        focus_request: nav_focus_request,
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
                    Icon { kind: IconKind::AlertCircle, size: 14 }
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

    let nav_ctx = try_use_context::<RadioNavCtx>();

    let radio_id = crate::a11y::use_unique_id("sd-radio", id);
    let is_selected = active_signal.is_some_and(|s| *s.read() == value);

    // Register this radio in the group's navigation registry from a
    // post-render effect (same rules as the tablist, issues #93/#212): the
    // render body stays pure and effects run in mount order, so the
    // registry order matches the render order.
    let reg_nav = nav_ctx.clone();
    use_effect(use_reactive(
        (&value, &is_disabled),
        move |(value, disabled)| {
            let Some(mut nav) = reg_nav.clone() else {
                return;
            };
            let mut registry = nav.options.write();
            match registry.iter_mut().find(|o| o.value == value) {
                Some(entry) if entry.disabled != disabled => entry.disabled = disabled,
                Some(_) => {}
                None => registry.push(RegisteredOption { value, disabled }),
            }
        },
    ));

    // Deregister on unmount so removed radios stop participating in
    // keyboard navigation and the roving tabindex.
    let drop_nav = nav_ctx.clone();
    let drop_value = value.clone();
    use_drop(move || {
        if let Some(mut nav) = drop_nav {
            nav.options.write().retain(|o| o.value != drop_value);
        }
    });

    // Consume focus requests addressed to this radio and move DOM focus onto
    // its label (best-effort; no-op without a document evaluator).
    let focus_nav = nav_ctx.clone();
    let focus_value = value.clone();
    let focus_label_id = format!("{radio_id}-radio");
    use_effect(move || {
        let Some(mut nav) = focus_nav.clone() else {
            return;
        };
        let should_focus = {
            let requested = nav.focus_request.read();
            requested.as_deref() == Some(focus_value.as_str())
        };
        if should_focus {
            nav.focus_request.set(None);
            let id_js = crate::a11y::js_string(&focus_label_id);
            let _ = document::eval(&format!("document.getElementById({id_js})?.focus();"));
        }
    });

    let root_class = build_radio_classes(is_disabled, &class);
    let circle_class = build_radio_circle_classes(is_selected);

    // Roving tabindex (issue #88, WAI-ARIA radiogroup): inside a
    // `RadioGroup` exactly one enabled radio carries `tabindex=0` — the
    // selected one, else the first enabled one. A standalone radio (no
    // `RadioGroup` context) is always a tab stop when enabled.
    let active_value = active_signal
        .as_ref()
        .map(|s| s.read().clone())
        .unwrap_or_default();
    let tabindex = match &nav_ctx {
        Some(nav) => {
            let registry = nav.options.read();
            if roving_tabindex_stop(&registry, &active_value, &value, is_disabled, is_selected) {
                "0"
            } else {
                "-1"
            }
        }
        None => {
            if is_disabled {
                "-1"
            } else {
                "0"
            }
        }
    };

    let value_for_click = value.clone();
    let handle_select = move || {
        if !is_disabled {
            apply_selection(active_signal, on_change, value_for_click.clone());
        }
    };

    // Keyboard support for the focusable label (issue #88): Enter/Space
    // select this radio; Arrow/Home/End move the selection through the
    // group registry (skipping disabled radios, wrapping at the ends) and
    // request DOM focus for the target radio.
    let nav_keydown = nav_ctx.clone();
    let keydown_value = value.clone();
    let handle_keydown = move |e: KeyboardEvent| {
        if e.key() == Key::Enter || e.key() == Key::Character(" ".to_string()) {
            e.prevent_default();
            if !is_disabled {
                apply_selection(active_signal, on_change, keydown_value.clone());
            }
            return;
        }
        let direction = match e.key() {
            Key::ArrowDown | Key::ArrowRight => KeyboardDirection::Next,
            Key::ArrowUp | Key::ArrowLeft => KeyboardDirection::Prev,
            Key::Home => KeyboardDirection::Home,
            Key::End => KeyboardDirection::End,
            _ => return,
        };
        let Some(mut nav) = nav_keydown.clone() else {
            return;
        };
        e.prevent_default();
        let next = {
            let registry = nav.options.read();
            keyboard_nav_target(&registry, &keydown_value, direction)
        };
        if let Some(next) = next.filter(|v| *v != keydown_value) {
            if !is_disabled {
                apply_selection(active_signal, on_change, next.clone());
            }
            nav.focus_request.set(Some(next));
        }
    };

    rsx! {
        label {
            r#for: "{radio_id}",
            id: "{radio_id}-radio",
            role: "radio",
            "aria-checked": "{is_selected}",
            "aria-disabled": if is_disabled { "true" } else { "false" },
            tabindex: tabindex,
            class: "{root_class}",
            onclick: {
                let handle = handle_select;
                move |_| {
                    handle();
                }
            },
            onkeydown: handle_keydown,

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

    let nav_ctx = try_use_context::<RadioNavCtx>();

    let card_id = crate::a11y::use_unique_id("sd-radio-card", id);
    let is_selected = active_signal.is_some_and(|s| *s.read() == value);

    // Register this card in the group's navigation registry from a
    // post-render effect (same rules as the tablist, issues #93/#212), so
    // plain radios and cards share one arrow-key navigation order.
    let reg_nav = nav_ctx.clone();
    use_effect(use_reactive(
        (&value, &is_disabled),
        move |(value, disabled)| {
            let Some(mut nav) = reg_nav.clone() else {
                return;
            };
            let mut registry = nav.options.write();
            match registry.iter_mut().find(|o| o.value == value) {
                Some(entry) if entry.disabled != disabled => entry.disabled = disabled,
                Some(_) => {}
                None => registry.push(RegisteredOption { value, disabled }),
            }
        },
    ));

    // Deregister on unmount so removed cards stop participating in
    // keyboard navigation and the roving tabindex.
    let drop_nav = nav_ctx.clone();
    let drop_value = value.clone();
    use_drop(move || {
        if let Some(mut nav) = drop_nav {
            nav.options.write().retain(|o| o.value != drop_value);
        }
    });

    // Consume focus requests addressed to this card and move DOM focus onto
    // the card element (best-effort; no-op without a document evaluator).
    let focus_nav = nav_ctx.clone();
    let focus_value = value.clone();
    let focus_card_id = format!("{card_id}-card");
    use_effect(move || {
        let Some(mut nav) = focus_nav.clone() else {
            return;
        };
        let should_focus = {
            let requested = nav.focus_request.read();
            requested.as_deref() == Some(focus_value.as_str())
        };
        if should_focus {
            nav.focus_request.set(None);
            let id_js = crate::a11y::js_string(&focus_card_id);
            let _ = document::eval(&format!("document.getElementById({id_js})?.focus();"));
        }
    });

    let card_class = build_radio_card_classes(is_selected, is_disabled, &class);
    let circle_class = build_radio_circle_classes(is_selected);
    let val_click1 = value.clone();
    let val_click2 = value.clone();

    // Roving tabindex (issue #88): inside a `RadioGroup` the card follows
    // the same single-tab-stop rule as plain radios. Standalone cards keep
    // the previous behavior: every enabled card is a tab stop.
    let active_value = active_signal
        .as_ref()
        .map(|s| s.read().clone())
        .unwrap_or_default();
    let tabindex = match &nav_ctx {
        Some(nav) => {
            let registry = nav.options.read();
            if roving_tabindex_stop(&registry, &active_value, &value, is_disabled, is_selected) {
                "0"
            } else {
                "-1"
            }
        }
        None => {
            if is_disabled {
                "-1"
            } else {
                "0"
            }
        }
    };

    let nav_keydown = nav_ctx.clone();
    let kd_value = value.clone();

    rsx! {
        div {
            id: "{card_id}-card",
            class: "{card_class}",
            role: "radio",
            "aria-checked": "{is_selected}",
            "aria-disabled": if is_disabled { "true" } else { "false" },
            tabindex: tabindex,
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
            onkeydown: move |e: KeyboardEvent| {
                if (e.key() == Key::Enter || e.key() == Key::Character(" ".to_string())) && !is_disabled {
                    e.prevent_default();
                    if let Some(mut sig) = active_signal {
                        *sig.write() = val_click2.clone();
                    }
                    if let Some(handler) = on_change {
                        handler.call(val_click2.clone());
                    }
                    return;
                }
                // Arrow/Home/End navigation across the whole group
                // (radios and cards share the registry), issue #88.
                let direction = match e.key() {
                    Key::ArrowDown | Key::ArrowRight => KeyboardDirection::Next,
                    Key::ArrowUp | Key::ArrowLeft => KeyboardDirection::Prev,
                    Key::Home => KeyboardDirection::Home,
                    Key::End => KeyboardDirection::End,
                    _ => return,
                };
                let Some(mut nav) = nav_keydown.clone() else {
                    return;
                };
                e.prevent_default();
                let next = {
                    let registry = nav.options.read();
                    keyboard_nav_target(&registry, &kd_value, direction)
                };
                if let Some(next) = next.filter(|v| *v != kd_value) {
                    if !is_disabled {
                        if let Some(mut sig) = active_signal {
                            *sig.write() = next.clone();
                        }
                        if let Some(handler) = on_change {
                            handler.call(next.clone());
                        }
                    }
                    nav.focus_request.set(Some(next));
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
        assert_eq!(
            RadioOrientation::Vertical.scss_class(),
            "sd-radio-group--vertical"
        );
        assert_eq!(
            RadioOrientation::Horizontal.scss_class(),
            "sd-radio-group--horizontal"
        );
    }

    #[test]
    fn test_radio_orientation_default() {
        assert_eq!(RadioOrientation::default(), RadioOrientation::Vertical);
    }
}
