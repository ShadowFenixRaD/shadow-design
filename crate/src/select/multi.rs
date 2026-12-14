use std::rc::Rc;

use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

use crate::locale::use_locale;

use super::logic::{
    active_option_id, assert_unique_item_values, filter_items, has_exact_match,
    merge_created_items, multi_display_slice, non_disabled_indices, resolve_item_label,
};
use super::shared::{
    commit_multi_create, focus_mounted_trigger, handle_select_nav_key, resolve_select_chrome,
    toggle_dropdown_open, toggle_multi_selection, DropdownKeyAction, SelectFieldError,
    SelectFieldHeader, SelectSearchableMenu, SelectTriggerActions,
};
use super::types::SelectItem;

/// Multi-choice `MultiSelect` component with dismissible tag chips, live search,
/// and keyboard-operable WAI-ARIA combobox/listbox pattern.
#[component]
pub fn MultiSelect(
    /// Unique identifier for the multi-select control.
    #[props(default)]
    id: Option<String>,
    /// Collection of selectable items.
    #[props(default)]
    data: Vec<SelectItem>,
    /// Vector of currently selected values bound reactively.
    #[props(optional)]
    values: Option<Signal<Vec<String>>>,
    /// Placeholder text when no values are selected.
    #[props(default)]
    placeholder: Option<String>,
    /// Placeholder for the search input.
    #[props(default)]
    search_placeholder: Option<String>,
    /// Text displayed when no items match the search query.
    #[props(default)]
    nothing_found: Option<String>,
    /// Label text displayed above the control.
    #[props(default)]
    label: Option<String>,
    /// Help or description text displayed below the label.
    #[props(default)]
    description: Option<String>,
    /// Validation error message.
    #[props(default)]
    error: Option<String>,
    /// Disables all interactions with the control.
    #[props(default)]
    disabled: bool,
    /// Control height scale (`Sm`: 32px, `Md`: 40px, `Lg`: 48px).
    #[props(default)]
    size: crate::a11y::ControlSize,
    /// Enables live filtering search bar.
    #[props(default)]
    searchable: bool,
    /// Shows a clear button (X) to remove all selected values.
    #[props(default)]
    clearable: bool,
    /// Allows the user to add custom values typed into search.
    #[props(default)]
    creatable: bool,
    /// Shows an animated spinner.
    #[props(default)]
    loading: bool,
    /// Maximum number of chips/tags rendered in the trigger.
    #[props(default)]
    max_selected_display: Option<usize>,
    /// Perimetric optical glow.
    #[props(default)]
    glow: Option<bool>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Callback invoked when the list of selected values changes.
    #[props(default)]
    on_change: Option<EventHandler<Vec<String>>>,
    /// Callback invoked when a new custom tag is created.
    #[props(default)]
    on_create: Option<EventHandler<String>>,
) -> Element {
    let mut values = crate::util::use_controllable_signal(values, Vec::new);
    let locale = use_locale();
    let is_open = use_signal(|| false);
    let search_query = use_signal(String::new);
    let active = use_signal(|| None::<usize>);
    let local_created = use_signal(Vec::<SelectItem>::new);
    let mut trigger_mount = use_signal(|| None::<Rc<MountedData>>);

    assert_unique_item_values(&data);

    let open = is_open();
    let select_id = crate::a11y::use_unique_id("sd-multiselect", id);
    let chrome = resolve_select_chrome(
        &select_id,
        size,
        open,
        label.is_some(),
        description.is_some(),
        error.is_some(),
        disabled,
        glow,
        &class,
    );

    let selected_vals = values();
    let is_empty = selected_vals.is_empty();
    let all_data = merge_created_items(&data, &local_created.read());

    let q = search_query().trim().to_lowercase();
    let filtered_items = filter_items(&all_data, &q);
    let show_create_option = creatable && !q.is_empty() && !has_exact_match(&all_data, &q);
    let non_disabled = non_disabled_indices(&filtered_items);
    let active_opt_id = active_option_id(&select_id, active(), filtered_items.len());
    let has_clear_btn = clearable && !is_empty && !disabled;
    let (displayed_slice, overflow_count) =
        multi_display_slice(&selected_vals, max_selected_display);

    let placeholder_text = placeholder.unwrap_or_else(|| locale.multiselect_placeholder.clone());
    let search_placeholder_text =
        search_placeholder.unwrap_or_else(|| locale.search_placeholder.clone());
    let nothing_found_text = nothing_found.unwrap_or_else(|| locale.nothing_found.clone());
    let create_label = show_create_option.then(|| {
        let trimmed = search_query().trim().to_string();
        locale.format_add(&trimmed)
    });

    let key_items = filtered_items.clone();
    let non_disabled_keys = non_disabled.clone();
    let handle_keydown = EventHandler::new(move |e: KeyboardEvent| {
        if disabled {
            return;
        }
        match handle_select_nav_key(
            &e,
            is_open,
            Some(search_query),
            active,
            &non_disabled_keys,
            key_items.len(),
            show_create_option,
            searchable,
            true,
            true,
            true,
            Some(trigger_mount),
            false,
        ) {
            DropdownKeyAction::CommitIndex(idx) => {
                if let Some(item) = key_items.get(idx) {
                    if !item.disabled {
                        toggle_multi_selection(values, on_change, &item.value);
                    }
                }
            }
            DropdownKeyAction::CommitCreate => {
                commit_multi_create(
                    values,
                    local_created,
                    search_query,
                    active,
                    on_create,
                    on_change,
                );
            }
            DropdownKeyAction::Typeahead(_) | DropdownKeyAction::None => {}
        }
    });

    rsx! {
        div { class: "{chrome.wrapper_cls}",
            SelectFieldHeader {
                label: label.clone(),
                label_id: chrome.label_id.clone(),
                label_for: None,
                description: description.clone(),
                desc_id: chrome.desc_id,
            }
            div { class: "{chrome.container_cls}",
                div {
                    role: "combobox",
                    id: "{select_id}",
                    tabindex: if disabled { "-1" } else { "0" },
                    "aria-haspopup": "listbox",
                    "aria-expanded": "{open}",
                    "aria-controls": "{chrome.listbox_id}",
                    "aria-labelledby": chrome.label_id.as_deref(),
                    "aria-describedby": chrome.aria_describedby.as_deref(),
                    "aria-disabled": if disabled { "true" } else { "false" },
                    "aria-invalid": error.is_some(),
                    "aria-activedescendant": active_opt_id.as_deref(),
                    class: "{chrome.trigger_cls}",
                    onmounted: move |m| trigger_mount.set(Some(m.data())),
                    onclick: move |_| {
                        if !disabled {
                            toggle_dropdown_open(is_open, Some(search_query), active);
                        }
                    },
                    onkeydown: move |e| handle_keydown.call(e),
                    div { class: "sd-select-value",
                        if is_empty {
                            span { class: "sd-select-value--placeholder", "{placeholder_text}" }
                        } else {
                            div { class: "sd-select-tags",
                                for val in displayed_slice.iter() {
                                    {
                                        let item_label = resolve_item_label(&all_data, val);
                                        let v_remove = val.clone();
                                        rsx! {
                                            div {
                                                key: "{val}",
                                                class: "sd-select-chip",
                                                span { "{item_label}" }
                                                if !disabled {
                                                    button {
                                                        r#type: "button",
                                                        class: "sd-select-chip__remove",
                                                        "aria-label": "{locale.remove}: {item_label}",
                                                        title: "{locale.remove}",
                                                        onclick: move |e| {
                                                            e.stop_propagation();
                                                            toggle_multi_selection(values, on_change, &v_remove);
                                                        },
                                                        Icon { kind: IconKind::X, size: 10 }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if overflow_count > 0 {
                                    span { class: "sd-select-chip-counter", "+{overflow_count}" }
                                }
                            }
                        }
                    }
                    SelectTriggerActions {
                        loading: loading,
                        show_clear: has_clear_btn,
                        clear_label: locale.clear_selection.clone(),
                        chevron_class: chrome.chevron_cls,
                        on_clear: move |_| {
                            *values.write() = Vec::new();
                            if let Some(h) = &on_change {
                                h.call(Vec::new());
                            }
                            focus_mounted_trigger(trigger_mount);
                        },
                    }
                }

                if open {
                    SelectSearchableMenu {
                        select_id: select_id.clone(),
                        listbox_id: chrome.listbox_id.clone(),
                        menu_class: chrome.menu_cls,
                        label_id: chrome.label_id.clone(),
                        multiselectable: true,
                        searchable: searchable,
                        search_placeholder: search_placeholder_text,
                        clear_label: locale.clear_text.clone(),
                        is_open: is_open,
                        search_query: search_query,
                        active: active,
                        on_keydown: handle_keydown,
                        filtered_items: filtered_items,
                        selected_values: selected_vals,
                        nothing_found_text: nothing_found_text,
                        create_label: create_label,
                        on_pick: move |val: String| toggle_multi_selection(values, on_change, &val),
                        on_create_pick: move |_| {
                            commit_multi_create(
                                values,
                                local_created,
                                search_query,
                                active,
                                on_create,
                                on_change,
                            );
                        },
                    }
                }
            }

            SelectFieldError { err_id: chrome.err_id, error: error.clone() }
        }
    }
}
