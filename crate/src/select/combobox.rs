use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

use crate::locale::use_locale;

use super::logic::{
    active_option_id, aria_described_by, dropdown_anim_class, filter_items, next_active_index,
    non_disabled_indices, prev_active_index, select_chevron_class, select_container_class,
    select_menu_class, select_trigger_class, select_wrapper_class,
};
use super::shared::{SelectFieldError, SelectFieldHeader, SelectOption};
use super::types::SelectItem;

/// Combobox component combining free-text input with instant autocomplete suggestions
/// adhering to the APG Editable Combobox with List Autocomplete pattern.
#[component]
pub fn Combobox(
    /// Unique identifier for the combobox input.
    #[props(default)]
    id: Option<String>,
    /// Collection of available suggestions.
    #[props(default)]
    data: Vec<SelectItem>,
    /// Current text value bound reactively.
    #[props(optional)]
    value: Option<Signal<String>>,
    /// Placeholder text for the input field.
    #[props(default)]
    placeholder: Option<String>,
    /// Label text displayed above the input.
    #[props(default)]
    label: Option<String>,
    /// Help text displayed below the label.
    #[props(default)]
    description: Option<String>,
    /// Validation error message.
    #[props(default)]
    error: Option<String>,
    /// Disables the input field.
    #[props(default)]
    disabled: bool,
    /// Control height scale (`Sm`: 32px, `Md`: 40px, `Lg`: 48px).
    #[props(default)]
    size: crate::a11y::ControlSize,
    /// Shows a quick clear button (X) when the text is not empty.
    #[props(default)]
    clearable: bool,
    /// Shows an animated spinner.
    #[props(default)]
    loading: bool,
    /// Perimetric optical glow.
    #[props(default)]
    glow: Option<bool>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Callback invoked on text change.
    #[props(default)]
    on_change: Option<EventHandler<String>>,
) -> Element {
    let mut value = crate::util::use_controllable_signal(value, String::new);
    let locale = use_locale();
    let mut is_open = use_signal(|| false);
    let mut active = use_signal(|| None::<usize>);
    let mut escape_count = use_signal(|| 0usize);

    let resolved = crate::util::resolve_component_theme(
        "select",
        crate::a11y::ControlSize::Md,
        glow,
        &class,
        "sd-select-trigger--glow",
    );
    let anim_class = dropdown_anim_class();
    let combobox_id = crate::a11y::use_unique_id("sd-combobox", id);
    let input_id = format!("{combobox_id}-input");
    let desc_id = format!("{combobox_id}-desc");
    let err_id = format!("{combobox_id}-err");
    let listbox_id = format!("{combobox_id}-listbox");
    let aria_describedby = aria_described_by(
        error.is_some(),
        description.is_some(),
        &err_id,
        &desc_id,
    );

    let open = is_open();
    let current_text = value();
    let has_clear_btn = clearable && !current_text.is_empty() && !disabled;

    let q = current_text.trim().to_lowercase();
    let filtered_items = filter_items(&data, &q);
    let non_disabled = non_disabled_indices(&filtered_items);
    let active_opt_id = active_option_id(&combobox_id, active(), filtered_items.len());
    let placeholder_str = placeholder.unwrap_or_else(|| locale.combobox_placeholder.clone());

    let wrapper_cls = select_wrapper_class(&resolved.class_modifiers, &class);
    let container_cls = select_container_class(open);
    let trigger_cls = select_trigger_class(
        size,
        open,
        error.is_some(),
        disabled,
        &resolved.base_override,
        &resolved.radius_class,
        &resolved.glow_class,
    );
    let menu_cls = select_menu_class(anim_class, &resolved.radius_class);
    let chevron_cls = select_chevron_class(open);

    let key_items = filtered_items.clone();
    let non_disabled_keys = non_disabled.clone();
    let handle_input_keydown = move |e: KeyboardEvent| {
        if disabled {
            return;
        }
        match e.key() {
            Key::ArrowDown => {
                e.prevent_default();
                if !is_open() {
                    is_open.set(true);
                    active.set(non_disabled_keys.first().copied());
                } else {
                    active.set(next_active_index(
                        &non_disabled_keys,
                        active(),
                        key_items.len(),
                        false,
                    ));
                }
            }
            Key::ArrowUp => {
                e.prevent_default();
                if !is_open() {
                    is_open.set(true);
                    active.set(non_disabled_keys.last().copied());
                } else {
                    active.set(prev_active_index(
                        &non_disabled_keys,
                        active(),
                        key_items.len(),
                        false,
                    ));
                }
            }
            Key::Enter if is_open() => {
                if let Some(idx) = active() {
                    e.prevent_default();
                    if let Some(item) = key_items.get(idx) {
                        if !item.disabled {
                            let item_label = item.label.clone();
                            *value.write() = item_label.clone();
                            if let Some(h) = &on_change {
                                h.call(item_label);
                            }
                            is_open.set(false);
                            active.set(None);
                        }
                    }
                }
            }
            Key::Escape => {
                e.prevent_default();
                if is_open() {
                    is_open.set(false);
                    active.set(None);
                    escape_count.set(1);
                } else if escape_count() > 0 {
                    *value.write() = String::new();
                    if let Some(h) = &on_change {
                        h.call(String::new());
                    }
                    escape_count.set(0);
                }
            }
            Key::Tab if is_open() => {
                is_open.set(false);
                active.set(None);
            }
            _ => {}
        }
    };

    rsx! {
        div { class: "{wrapper_cls}",
            SelectFieldHeader {
                label: label.clone(),
                label_id: format!("{combobox_id}-label"),
                label_for: Some(input_id.clone()),
                description: description.clone(),
                desc_id: desc_id.clone(),
            }
            div {
                class: "{container_cls}",
                onfocusout: move |_| {
                    is_open.set(false);
                    active.set(None);
                },
                div { class: "{trigger_cls}",
                    input {
                        id: "{input_id}",
                        class: "sd-combobox-input",
                        r#type: "text",
                        role: "combobox",
                        placeholder: "{placeholder_str}",
                        disabled: disabled,
                        value: "{current_text}",
                        "aria-expanded": "{open && !filtered_items.is_empty()}",
                        "aria-controls": "{listbox_id}",
                        "aria-autocomplete": "list",
                        "aria-activedescendant": active_opt_id.as_deref(),
                        "aria-describedby": aria_describedby.as_deref(),
                        "aria-invalid": error.is_some(),
                        onfocus: move |_| is_open.set(true),
                        onclick: move |e| {
                            e.stop_propagation();
                            is_open.set(true);
                        },
                        oninput: move |e| {
                            let val = e.value();
                            *value.write() = val.clone();
                            is_open.set(true);
                            active.set(None);
                            escape_count.set(0);
                            if let Some(h) = &on_change {
                                h.call(val);
                            }
                        },
                        onkeydown: handle_input_keydown,
                    }
                    div { class: "sd-select-actions",
                        if loading {
                            div { class: "sd-select-action-btn",
                                Icon { kind: IconKind::Spinner, size: 14 }
                            }
                        } else {
                            if has_clear_btn {
                                button {
                                    r#type: "button",
                                    class: "sd-select-action-btn",
                                    "aria-label": "{locale.clear_text}",
                                    title: "{locale.clear_text}",
                                    onclick: move |e| {
                                        e.stop_propagation();
                                        *value.write() = String::new();
                                        if let Some(h) = &on_change {
                                            h.call(String::new());
                                        }
                                    },
                                    Icon { kind: IconKind::X, size: 12 }
                                }
                            }
                            button {
                                r#type: "button",
                                class: "sd-select-action-btn",
                                tabindex: "-1",
                                "aria-label": "Toggle suggestions",
                                "aria-expanded": "{open}",
                                onclick: move |e| {
                                    e.stop_propagation();
                                    let next = !is_open();
                                    is_open.set(next);
                                    if !next {
                                        active.set(None);
                                    }
                                },
                                div { class: "{chevron_cls}",
                                    Icon { kind: IconKind::ChevronDown, size: 14 }
                                }
                            }
                        }
                    }
                }

                if open && !filtered_items.is_empty() {
                    div {
                        role: "listbox",
                        id: "{listbox_id}",
                        class: "{menu_cls}",
                        onclick: move |e| e.stop_propagation(),
                        for (idx, item) in filtered_items.iter().enumerate() {
                            {
                                let picked_label = item.label.clone();
                                rsx! {
                                    SelectOption {
                                        key: "{item.value}",
                                        id: format!("{combobox_id}-opt-{idx}"),
                                        item: item.clone(),
                                        selected: current_text == item.label || current_text == item.value,
                                        active: active() == Some(idx),
                                        on_pick: move |_| {
                                            let pl = picked_label.clone();
                                            *value.write() = pl.clone();
                                            if let Some(h) = &on_change {
                                                h.call(pl);
                                            }
                                            is_open.set(false);
                                            active.set(None);
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
            }

            SelectFieldError { err_id: err_id, error: error.clone() }
        }
    }
}
