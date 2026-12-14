use dioxus::prelude::*;

use crate::locale::use_locale;

use super::logic::{
    active_option_id, filter_items, non_disabled_indices, resolve_item_label,
};
use super::shared::{
    handle_select_nav_key, reset_dropdown_state, resolve_select_chrome, toggle_dropdown_open,
    DropdownKeyAction, SelectDropdownShell, SelectFieldError, SelectFieldHeader, SelectOptionRows,
    SelectTriggerActions,
};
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

    let open = is_open();
    let combobox_id = crate::a11y::use_unique_id("sd-combobox", id);
    let input_id = format!("{combobox_id}-input");
    let chrome = resolve_select_chrome(
        &combobox_id,
        size,
        open,
        label.is_some(),
        description.is_some(),
        error.is_some(),
        disabled,
        glow,
        &class,
    );

    let current_text = value();
    let has_clear_btn = clearable && !current_text.is_empty() && !disabled;

    let q = current_text.trim().to_lowercase();
    let filtered_items = filter_items(&data, &q);
    let non_disabled = non_disabled_indices(&filtered_items);
    let active_opt_id = active_option_id(&combobox_id, active(), filtered_items.len());
    let placeholder_str = placeholder.unwrap_or_else(|| locale.combobox_placeholder.clone());

    let key_items = filtered_items.clone();
    let non_disabled_keys = non_disabled.clone();
    let handle_input_keydown = move |e: KeyboardEvent| {
        if disabled {
            return;
        }
        if e.key() == Key::Escape {
            e.prevent_default();
            if is_open() {
                reset_dropdown_state(is_open, None, active);
                escape_count.set(1);
            } else if escape_count() > 0 {
                *value.write() = String::new();
                if let Some(h) = &on_change {
                    h.call(String::new());
                }
                escape_count.set(0);
            }
            return;
        }

        if let DropdownKeyAction::CommitIndex(idx) = handle_select_nav_key(
            &e,
            is_open,
            None,
            active,
            &non_disabled_keys,
            key_items.len(),
            false,
            true,
            false,
            false,
            false,
            None,
            false,
        ) {
            if let Some(item) = key_items.get(idx) {
                if !item.disabled {
                    let item_label = item.label.clone();
                    *value.write() = item_label.clone();
                    if let Some(h) = &on_change {
                        h.call(item_label);
                    }
                    reset_dropdown_state(is_open, None, active);
                }
            }
        }
    };

    let pick_items = filtered_items.clone();

    rsx! {
        div { class: "{chrome.wrapper_cls}",
            SelectFieldHeader {
                label: label.clone(),
                label_id: chrome.label_id,
                label_for: Some(input_id.clone()),
                description: description.clone(),
                desc_id: chrome.desc_id,
            }
            div {
                class: "{chrome.container_cls}",
                onfocusout: move |_| reset_dropdown_state(is_open, None, active),
                div { class: "{chrome.trigger_cls}",
                    input {
                        id: "{input_id}",
                        class: "sd-combobox-input",
                        r#type: "text",
                        role: "combobox",
                        placeholder: "{placeholder_str}",
                        disabled: disabled,
                        value: "{current_text}",
                        "aria-expanded": "{open && !filtered_items.is_empty()}",
                        "aria-controls": "{chrome.listbox_id}",
                        "aria-autocomplete": "list",
                        "aria-activedescendant": active_opt_id.as_deref(),
                        "aria-describedby": chrome.aria_describedby.as_deref(),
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
                    SelectTriggerActions {
                        loading: loading,
                        show_clear: has_clear_btn,
                        clear_label: locale.clear_text.clone(),
                        chevron_class: chrome.chevron_cls,
                        open: open,
                        on_clear: move |_| {
                            *value.write() = String::new();
                            if let Some(h) = &on_change {
                                h.call(String::new());
                            }
                        },
                        on_toggle: move |_| toggle_dropdown_open(is_open, None, active),
                    }
                }

                if open && !filtered_items.is_empty() {
                    SelectDropdownShell {
                        listbox_id: chrome.listbox_id.clone(),
                        menu_class: chrome.menu_cls,
                        SelectOptionRows {
                            base_id: combobox_id,
                            items: filtered_items.clone().into_iter().enumerate().collect(),
                            selected_values: vec![current_text.clone()],
                            active_index: active(),
                            match_label_as_selected: true,
                            on_pick: move |val: String| {
                                let picked_label = resolve_item_label(&pick_items, &val);
                                *value.write() = picked_label.clone();
                                if let Some(h) = &on_change {
                                    h.call(picked_label);
                                }
                                reset_dropdown_state(is_open, None, active);
                            },
                        }
                    }
                }
            }

            SelectFieldError { err_id: chrome.err_id, error: error.clone() }
        }
    }
}
