use std::rc::Rc;

use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

use crate::locale::use_locale;

use super::logic::{
    active_option_id, aria_described_by, assert_unique_item_values, dropdown_anim_class,
    filter_items, has_exact_match, merge_created_items, multi_display_slice, next_active_index,
    non_disabled_indices, prev_active_index, resolve_item_label, select_chevron_class,
    select_container_class, select_menu_class, select_trigger_class, select_wrapper_class,
};
use super::shared::{
    commit_multi_create, focus_mounted_trigger, toggle_multi_selection, SelectFieldError,
    SelectFieldHeader, SelectGroupedOptions, SelectSearchBox,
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
    let select_id = crate::a11y::use_unique_id("sd-multiselect", id);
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
                            toggle_multi_selection(values, on_change, &item.value);
                        }
                    } else if show_create_option {
                        commit_multi_create(
                            values,
                            local_created,
                            search_query,
                            active,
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
                            toggle_multi_selection(values, on_change, &item.value);
                        }
                    }
                }
            }
            Key::Escape if is_open() => {
                e.prevent_default();
                is_open.set(false);
                search_query.set(String::new());
                active.set(None);
                focus_mounted_trigger(trigger_mount);
            }
            Key::Tab if is_open() => {
                is_open.set(false);
                search_query.set(String::new());
                active.set(None);
            }
            _ => {}
        }
    });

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
                                                        "aria-label": format!("{}: {}", locale.remove, item_label),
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
                                        *values.write() = Vec::new();
                                        if let Some(h) = &on_change {
                                            h.call(Vec::new());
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
                        "aria-multiselectable": "true",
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
                            selected_values: selected_vals,
                            active_index: active(),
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
            }

            SelectFieldError { err_id: err_id, error: error.clone() }
        }
    }
}
