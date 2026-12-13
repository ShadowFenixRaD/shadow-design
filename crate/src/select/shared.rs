use std::rc::Rc;

use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

use super::logic::{
    collect_groups, select_create_item_class, select_option_class, toggle_multi_value,
};
use super::types::SelectItem;

/// Returns focus to the mounted trigger element asynchronously.
pub(crate) fn focus_mounted_trigger(trigger_mount: Signal<Option<Rc<MountedData>>>) {
    if let Some(m) = trigger_mount() {
        spawn(async move {
            let _ = m.set_focus(true).await;
        });
    }
}

/// Closes the dropdown menu, resets query/active state, and returns focus to the trigger.
pub(crate) fn close_select_menu(
    mut is_open: Signal<bool>,
    mut search_query: Signal<String>,
    mut active: Signal<Option<usize>>,
    trigger_mount: Signal<Option<Rc<MountedData>>>,
) {
    is_open.set(false);
    search_query.set(String::new());
    active.set(None);
    focus_mounted_trigger(trigger_mount);
}

/// Creates and selects a custom item in `Select`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn commit_single_create(
    mut value: Signal<Option<String>>,
    mut local_created: Signal<Vec<SelectItem>>,
    is_open: Signal<bool>,
    search_query: Signal<String>,
    active: Signal<Option<usize>>,
    trigger_mount: Signal<Option<Rc<MountedData>>>,
    on_create: Option<EventHandler<String>>,
    on_change: Option<EventHandler<Option<String>>>,
) {
    let trimmed = search_query().trim().to_string();
    if trimmed.is_empty() {
        return;
    }
    let new_item = SelectItem::new(trimmed.clone(), trimmed.clone());
    local_created.write().push(new_item);
    *value.write() = Some(trimmed.clone());
    if let Some(hc) = &on_create {
        hc.call(trimmed.clone());
    }
    if let Some(h) = &on_change {
        h.call(Some(trimmed));
    }
    close_select_menu(is_open, search_query, active, trigger_mount);
}

/// Toggles a selected value in `MultiSelect`.
pub(crate) fn toggle_multi_selection(
    mut values: Signal<Vec<String>>,
    on_change: Option<EventHandler<Vec<String>>>,
    val: &str,
) {
    let next = toggle_multi_value(&values(), val);
    *values.write() = next.clone();
    if let Some(h) = &on_change {
        h.call(next);
    }
}

/// Creates and selects a custom item in `MultiSelect`.
pub(crate) fn commit_multi_create(
    mut values: Signal<Vec<String>>,
    mut local_created: Signal<Vec<SelectItem>>,
    mut search_query: Signal<String>,
    mut active: Signal<Option<usize>>,
    on_create: Option<EventHandler<String>>,
    on_change: Option<EventHandler<Vec<String>>>,
) {
    let trimmed = search_query().trim().to_string();
    if trimmed.is_empty() {
        return;
    }
    let new_item = SelectItem::new(trimmed.clone(), trimmed.clone());
    local_created.write().push(new_item);
    let mut cur = values();
    if !cur.contains(&trimmed) {
        cur.push(trimmed.clone());
    }
    *values.write() = cur.clone();
    if let Some(hc) = &on_create {
        hc.call(trimmed);
    }
    if let Some(h) = &on_change {
        h.call(cur);
    }
    search_query.set(String::new());
    active.set(None);
}

/// Reusable accessible option item component shared across Select, MultiSelect, and Combobox.
#[component]
pub(crate) fn SelectOption(
    id: String,
    item: SelectItem,
    selected: bool,
    active: bool,
    on_pick: EventHandler<String>,
) -> Element {
    let mut opt_mount = use_signal(|| None::<Rc<MountedData>>);
    let item_val = item.value.clone();
    let item_disabled = item.disabled;
    let opt_class = select_option_class(selected, item_disabled, active);

    use_effect(move || {
        if active {
            if let Some(m) = opt_mount() {
                spawn(async move {
                    let _ = m.scroll_to(ScrollBehavior::Instant).await;
                });
            }
        }
    });

    rsx! {
        div {
            id: "{id}",
            role: "option",
            tabindex: "-1",
            "aria-selected": "{selected}",
            "aria-disabled": if item_disabled { "true" } else { "false" },
            class: "{opt_class}",
            onmounted: move |m| opt_mount.set(Some(m.data())),
            onmousedown: move |e| e.prevent_default(),
            onclick: move |e| {
                e.stop_propagation();
                if !item_disabled {
                    on_pick.call(item_val.clone());
                }
            },
            div {
                class: "sd-select-item-content",
                span { class: "sd-select-item-label", "{item.label}" }
                if let Some(desc_txt) = item.description {
                    span { class: "sd-select-item-description", "{desc_txt}" }
                }
            }
            if selected {
                div {
                    class: "sd-select-item-check",
                    Icon { kind: IconKind::Check, size: 14 }
                }
            }
        }
    }
}

/// Label and optional description header shared by Select, MultiSelect, and Combobox.
#[component]
pub(crate) fn SelectFieldHeader(
    label: Option<String>,
    label_id: String,
    label_for: Option<String>,
    description: Option<String>,
    desc_id: String,
) -> Element {
    rsx! {
        if let Some(lbl) = &label {
            label {
                id: if label_for.is_none() { Some(label_id.as_str()) } else { None },
                r#for: label_for.as_deref(),
                class: "sd-select-label",
                "{lbl}"
            }
        }
        if let Some(desc) = &description {
            span {
                id: "{desc_id}",
                class: "sd-select-description",
                "{desc}"
            }
        }
    }
}

/// Validation error message banner shared across select controls.
#[component]
pub(crate) fn SelectFieldError(err_id: String, error: Option<String>) -> Element {
    rsx! {
        if let Some(err) = &error {
            span {
                id: "{err_id}",
                class: "sd-select-error",
                role: "alert",
                Icon { kind: IconKind::AlertCircle, size: 14 }
                span { "{err}" }
            }
        }
    }
}

/// Search bar rendered inside `Select` and `MultiSelect` dropdown menus.
#[component]
pub(crate) fn SelectSearchBox(
    placeholder: String,
    query: String,
    clear_label: String,
    on_keydown: EventHandler<KeyboardEvent>,
    on_input: EventHandler<String>,
    on_clear: EventHandler<()>,
) -> Element {
    rsx! {
        div {
            class: "sd-select-search-container",
            Icon { kind: IconKind::Search, size: 13, class: "sd-select-search-icon" }
            input {
                class: "sd-select-search-input",
                placeholder: "{placeholder}",
                value: "{query}",
                autofocus: true,
                onkeydown: move |e| on_keydown.call(e),
                oninput: move |e| on_input.call(e.value()),
                onclick: move |e| e.stop_propagation(),
            }
            if !query.is_empty() {
                button {
                    r#type: "button",
                    class: "sd-select-search-clear",
                    "aria-label": "{clear_label}",
                    onclick: move |e| {
                        e.stop_propagation();
                        on_clear.call(());
                    },
                    Icon { kind: IconKind::X, size: 11 }
                }
            }
        }
    }
}

/// Grouped option list + optional creatable item shared between `Select` and `MultiSelect`.
#[component]
pub(crate) fn SelectGroupedOptions(
    select_id: String,
    listbox_id: String,
    filtered_items: Vec<SelectItem>,
    selected_values: Vec<String>,
    active_index: Option<usize>,
    nothing_found_text: String,
    create_label: Option<String>,
    on_pick: EventHandler<String>,
    on_create_pick: EventHandler<()>,
) -> Element {
    let show_create = create_label.is_some();
    let groups = collect_groups(&filtered_items);

    rsx! {
        if filtered_items.is_empty() && !show_create {
            div { class: "sd-select-empty", "{nothing_found_text}" }
        } else {
            for (g_idx, grp) in groups.iter().enumerate() {
                {
                    let grp_name = grp.clone();
                    let grp_key = grp_name.clone().unwrap_or_else(|| "__default__".to_string());
                    let grp_header_id = format!("{listbox_id}-grp-{g_idx}");
                    rsx! {
                        div {
                            key: "{grp_key}",
                            role: "group",
                            "aria-labelledby": if grp_name.is_some() { Some(grp_header_id.as_str()) } else { None },
                            if let Some(name) = &grp_name {
                                div {
                                    id: "{grp_header_id}",
                                    role: "presentation",
                                    class: "sd-select-group-header",
                                    "{name}"
                                }
                            }
                            for (idx, item) in filtered_items.iter().enumerate().filter(|(_, i)| &i.group == grp) {
                                SelectOption {
                                    key: "{item.value}",
                                    id: format!("{select_id}-opt-{idx}"),
                                    item: item.clone(),
                                    selected: selected_values.contains(&item.value),
                                    active: active_index == Some(idx),
                                    on_pick: move |val: String| on_pick.call(val),
                                }
                            }
                        }
                    }
                }
            }

            if let Some(create_label_str) = create_label {
                {
                    let create_idx = filtered_items.len();
                    let create_cls = select_create_item_class(active_index == Some(create_idx));
                    let create_id = format!("{select_id}-opt-create");

                    rsx! {
                        div {
                            id: "{create_id}",
                            role: "option",
                            tabindex: "-1",
                            "aria-selected": "false",
                            class: "{create_cls}",
                            onmousedown: move |e| e.prevent_default(),
                            onclick: move |e| {
                                e.stop_propagation();
                                on_create_pick.call(());
                            },
                            div {
                                class: "sd-select-item-content",
                                span { class: "sd-select-item-label", "{create_label_str}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
