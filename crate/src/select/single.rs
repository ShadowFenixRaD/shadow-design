use std::rc::Rc;

use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

use crate::locale::use_locale;

use super::logic::{
    active_option_id, aria_described_by, assert_unique_item_values, display_label,
    dropdown_anim_class, filter_items, find_typeahead_match, has_exact_match,
    merge_created_items, next_active_index, non_disabled_indices, prev_active_index,
    select_chevron_class, select_container_class, select_menu_class, select_trigger_class,
    select_wrapper_class,
};
use super::shared::{
    close_select_menu, commit_single_create, focus_mounted_trigger, SelectFieldError,
    SelectFieldHeader, SelectGroupedOptions, SelectSearchBox,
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
    let mut is_open = use_signal(|| false);
    let mut search_query = use_signal(String::new);
    let mut active = use_signal(|| None::<usize>);
    let local_created = use_signal(Vec::<SelectItem>::new);
    let mut trigger_mount = use_signal(|| None::<Rc<MountedData>>);

    assert_unique_item_values(&data);

    let resolved = crate::util::resolve_component_theme(
        "select",
        crate::a11y::ControlSize::Md,
        glow,
        &class,
        "sd-select-trigger--glow",
    );
    let anim_class = dropdown_anim_class();
    let select_id = crate::a11y::use_unique_id("sd-select", id);
    let label_id = format!("{select_id}-label");
    let desc_id = format!("{select_id}-desc");
    let err_id = format!("{select_id}-err");
    let listbox_id = format!("{select_id}-listbox");
    let aria_describedby = aria_described_by(
        error.is_some(),
        description.is_some(),
        &err_id,
        &desc_id,
    );

    let open = is_open();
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
                        show_create_option,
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
                        show_create_option,
                    ));
                }
            }
            Key::Home if is_open() => {
                e.prevent_default();
                active.set(non_disabled_keys.first().copied());
            }
            Key::End if is_open() => {
                e.prevent_default();
                let end_idx = if show_create_option {
                    Some(key_items.len())
                } else {
                    non_disabled_keys.last().copied()
                };
                active.set(end_idx);
            }
            Key::Enter => {
                e.prevent_default();
                if !is_open() {
                    is_open.set(true);
                    active.set(non_disabled_keys.first().copied());
                } else if let Some(idx) = active() {
                    if let Some(item) = key_items.get(idx) {
                        if !item.disabled {
                            let chosen = item.value.clone();
                            *value.write() = Some(chosen.clone());
                            if let Some(h) = &on_change {
                                h.call(Some(chosen));
                            }
                            close_select_menu(is_open, search_query, active, trigger_mount);
                        }
                    } else if show_create_option {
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
                }
            }
            Key::Character(ref s) if s == " " && (!searchable || !is_open()) => {
                e.prevent_default();
                if !is_open() {
                    is_open.set(true);
                    active.set(non_disabled_keys.first().copied());
                } else if let Some(idx) = active() {
                    if let Some(item) = key_items.get(idx) {
                        if !item.disabled {
                            let chosen = item.value.clone();
                            *value.write() = Some(chosen.clone());
                            if let Some(h) = &on_change {
                                h.call(Some(chosen));
                            }
                            close_select_menu(is_open, search_query, active, trigger_mount);
                        }
                    }
                }
            }
            Key::Escape if is_open() => {
                e.prevent_default();
                close_select_menu(is_open, search_query, active, trigger_mount);
            }
            Key::Tab if is_open() => {
                is_open.set(false);
                search_query.set(String::new());
                active.set(None);
            }
            Key::Character(ref s) if !searchable && !is_open() => {
                if let Some((idx, chosen)) = find_typeahead_match(&key_items, s) {
                    *value.write() = Some(chosen.clone());
                    if let Some(h) = &on_change {
                        h.call(Some(chosen));
                    }
                    active.set(Some(idx));
                }
            }
            _ => {}
        }
    });

    let selected_values: Vec<String> = current_val.into_iter().collect();

    rsx! {
        div { class: "{wrapper_cls}",
            SelectFieldHeader {
                label: label.clone(),
                label_id: label_id.clone(),
                label_for: None,
                description: description.clone(),
                desc_id: desc_id.clone(),
            }
            div { class: "{container_cls}",
                div {
                    role: "combobox",
                    id: "{select_id}",
                    tabindex: if disabled { "-1" } else { "0" },
                    "aria-haspopup": "listbox",
                    "aria-expanded": "{open}",
                    "aria-controls": "{listbox_id}",
                    "aria-labelledby": if label.is_some() { Some(label_id.as_str()) } else { None },
                    "aria-describedby": aria_describedby.as_deref(),
                    "aria-disabled": if disabled { "true" } else { "false" },
                    "aria-invalid": error.is_some(),
                    "aria-activedescendant": active_opt_id.as_deref(),
                    class: "{trigger_cls}",
                    onmounted: move |m| trigger_mount.set(Some(m.data())),
                    onclick: move |_| {
                        if !disabled {
                            let next = !is_open();
                            is_open.set(next);
                            if !next {
                                search_query.set(String::new());
                                active.set(None);
                            }
                        }
                    },
                    onkeydown: move |e| handle_keydown.call(e),
                    div {
                        class: if is_placeholder { "sd-select-value sd-select-value--placeholder" } else { "sd-select-value" },
                        "{display_lbl}"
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
                                    "aria-label": "{locale.clear_selection}",
                                    title: "{locale.clear_selection}",
                                    onclick: move |e| {
                                        e.stop_propagation();
                                        *value.write() = None;
                                        if let Some(h) = &on_change {
                                            h.call(None);
                                        }
                                        focus_mounted_trigger(trigger_mount);
                                    },
                                    Icon { kind: IconKind::X, size: 12 }
                                }
                            }
                            div { class: "{chevron_cls}",
                                Icon { kind: IconKind::ChevronDown, size: 14 }
                            }
                        }
                    }
                }

                if open {
                    div {
                        class: "sd-select-backdrop",
                        onclick: move |e| {
                            e.stop_propagation();
                            is_open.set(false);
                            search_query.set(String::new());
                            active.set(None);
                        },
                    }
                    div {
                        role: "listbox",
                        id: "{listbox_id}",
                        "aria-labelledby": if label.is_some() { Some(label_id.as_str()) } else { None },
                        class: "{menu_cls}",
                        onclick: move |e| e.stop_propagation(),

                        if searchable {
                            SelectSearchBox {
                                placeholder: search_placeholder_text,
                                query: search_query(),
                                clear_label: locale.clear_text.clone(),
                                on_keydown: handle_keydown,
                                on_input: move |val| {
                                    search_query.set(val);
                                    active.set(None);
                                },
                                on_clear: move |_| {
                                    search_query.set(String::new());
                                    active.set(None);
                                },
                            }
                        }

                        SelectGroupedOptions {
                            select_id: select_id.clone(),
                            listbox_id: listbox_id.clone(),
                            filtered_items: filtered_items,
                            selected_values: selected_values,
                            active_index: active(),
                            nothing_found_text: nothing_found_text,
                            create_label: create_label,
                            on_pick: move |val: String| {
                                *value.write() = Some(val.clone());
                                if let Some(h) = &on_change {
                                    h.call(Some(val));
                                }
                                close_select_menu(is_open, search_query, active, trigger_mount);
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
            }

            SelectFieldError { err_id: err_id, error: error.clone() }
        }
    }
}
