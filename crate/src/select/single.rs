use std::rc::Rc;

use dioxus::prelude::*;

use crate::locale::use_locale;

use super::logic::{
    active_option_id, assert_unique_item_values, display_label, filter_items, find_typeahead_match,
    has_exact_match, merge_created_items, non_disabled_indices,
};
use super::shared::{
    commit_single_create, commit_single_selection, focus_mounted_trigger, handle_select_nav_key,
    resolve_select_chrome, toggle_dropdown_open, DropdownKeyAction, SelectFieldError,
    SelectFieldHeader, SelectSearchableMenu, SelectTriggerActions,
};
use super::types::SelectItem;

/// Single-choice `Select` dropdown component with support for live search, option grouping,
/// runtime creatable values, and keyboard-operable WAI-ARIA combobox/listbox pattern.
#[component]
pub fn Select(
    /// Unique identifier for the select control and associated labels.
    #[props(default)]
    id: Option<String>,
    /// Collection of selectable items.
    #[props(default)]
    data: Vec<SelectItem>,
    /// Currently selected value bound reactively.
    #[props(optional)]
    value: Option<Signal<Option<String>>>,
    /// Placeholder text displayed when no item is selected.
    #[props(default)]
    placeholder: Option<String>,
    /// Placeholder for the search input when `searchable` is true.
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
    /// Validation error message displayed below the control.
    #[props(default)]
    error: Option<String>,
    /// Disables all interactions with the control.
    #[props(default)]
    disabled: bool,
    /// Control height scale (`Sm`: 32px, `Md`: 40px, `Lg`: 48px).
    #[props(default)]
    size: crate::a11y::ControlSize,
    /// Enables live filtering search bar inside the dropdown menu.
    #[props(default)]
    searchable: bool,
    /// Shows a quick clear button (X) when a value is selected.
    #[props(default)]
    clearable: bool,
    /// Allows the user to create and select custom values typed into search.
    #[props(default)]
    creatable: bool,
    /// Shows an animated loading spinner.
    #[props(default)]
    loading: bool,
    /// Perimetric optical glow coordinated with the active theme.
    #[props(default)]
    glow: Option<bool>,
    /// Additional CSS or SCSS classes.
    #[props(default)]
    class: String,
    /// Callback invoked when the selected value changes (or `None` on clear).
    #[props(default)]
    on_change: Option<EventHandler<Option<String>>>,
    /// Callback invoked when a custom value is created.
    #[props(default)]
    on_create: Option<EventHandler<String>>,
) -> Element {
    let mut value = crate::util::use_controllable_signal(value, || None);
    let locale = use_locale();
    let is_open = use_signal(|| false);
    let search_query = use_signal(String::new);
    let mut active = use_signal(|| None::<usize>);
    let local_created = use_signal(Vec::<SelectItem>::new);
    let mut trigger_mount = use_signal(|| None::<Rc<MountedData>>);

    assert_unique_item_values(&data);

    let open = is_open();
    let select_id = crate::a11y::use_unique_id("sd-select", id);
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

    let current_val = value();
    let all_data = merge_created_items(&data, &local_created.read());

    let placeholder_text = placeholder.unwrap_or_else(|| locale.select_placeholder.clone());
    let (display_lbl, is_placeholder) =
        display_label(&all_data, current_val.as_deref(), &placeholder_text);

    let q = search_query().trim().to_lowercase();
    let filtered_items = filter_items(&all_data, &q);
    let show_create_option = creatable && !q.is_empty() && !has_exact_match(&all_data, &q);
    let non_disabled = non_disabled_indices(&filtered_items);
    let active_opt_id = active_option_id(&select_id, active(), filtered_items.len());
    let has_clear_btn = clearable && current_val.is_some() && !disabled;

    let search_placeholder_text =
        search_placeholder.unwrap_or_else(|| locale.search_placeholder.clone());
    let nothing_found_text = nothing_found.unwrap_or_else(|| locale.nothing_found.clone());
    let create_label = show_create_option.then(|| {
        let trimmed = search_query().trim().to_string();
        locale.format_create(&trimmed)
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
            true,
        ) {
            DropdownKeyAction::CommitIndex(idx) => {
                if let Some(item) = key_items.get(idx) {
                    if !item.disabled {
                        commit_single_selection(
                            value,
                            item.value.clone(),
                            on_change,
                            is_open,
                            search_query,
                            active,
                            trigger_mount,
                        );
                    }
                }
            }
            DropdownKeyAction::CommitCreate => {
                commit_single_create(
                    value,
                    local_created,
                    is_open,
                    search_query,
                    active,
                    trigger_mount,
                    on_create,
                    on_change,
                );
            }
            DropdownKeyAction::Typeahead(s) => {
                if let Some((idx, chosen)) = find_typeahead_match(&key_items, &s) {
                    *value.write() = Some(chosen.clone());
                    if let Some(h) = &on_change {
                        h.call(Some(chosen));
                    }
                    active.set(Some(idx));
                }
            }
            DropdownKeyAction::None => {}
        }
    });

    let selected_values: Vec<String> = current_val.into_iter().collect();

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
                    div {
                        class: if is_placeholder { "sd-select-value sd-select-value--placeholder" } else { "sd-select-value" },
                        "{display_lbl}"
                    }
                    SelectTriggerActions {
                        loading: loading,
                        show_clear: has_clear_btn,
                        clear_label: locale.clear_selection.clone(),
                        chevron_class: chrome.chevron_cls,
                        on_clear: move |_| {
                            *value.write() = None;
                            if let Some(h) = &on_change {
                                h.call(None);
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
                        multiselectable: false,
                        searchable: searchable,
                        search_placeholder: search_placeholder_text,
                        clear_label: locale.clear_text.clone(),
                        is_open: is_open,
                        search_query: search_query,
                        active: active,
                        on_keydown: handle_keydown,
                        filtered_items: filtered_items,
                        selected_values: selected_values,
                        nothing_found_text: nothing_found_text,
                        create_label: create_label,
                        on_pick: move |val: String| {
                            commit_single_selection(
                                value,
                                val,
                                on_change,
                                is_open,
                                search_query,
                                active,
                                trigger_mount,
                            );
                        },
                        on_create_pick: move |_| {
                            commit_single_create(
                                value,
                                local_created,
                                is_open,
                                search_query,
                                active,
                                trigger_mount,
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
