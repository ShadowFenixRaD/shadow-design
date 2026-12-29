use std::rc::Rc;

use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

use crate::a11y::ControlSize;

use super::logic::{
    collect_groups, dropdown_anim_class, next_active_index, prev_active_index,
    select_chevron_class, select_container_class, select_create_item_class, select_menu_class,
    select_option_class, select_trigger_class, select_wrapper_class, toggle_multi_value,
};
use super::types::SelectItem;

/// Resolved DOM IDs and CSS classes shared across `Select`, `MultiSelect`, and `Combobox`.
pub(crate) struct SelectChrome {
    pub label_id: Option<String>,
    pub desc_id: Option<String>,
    pub err_id: Option<String>,
    pub listbox_id: String,
    pub aria_describedby: Option<String>,
    pub wrapper_cls: String,
    pub container_cls: &'static str,
    pub trigger_cls: String,
    pub menu_cls: String,
    pub chevron_cls: &'static str,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_select_chrome(
    base_id: &str,
    size: ControlSize,
    open: bool,
    has_label: bool,
    has_description: bool,
    has_error: bool,
    disabled: bool,
    glow: Option<bool>,
    class: &str,
) -> SelectChrome {
    let resolved = crate::util::resolve_component_theme(
        "select",
        ControlSize::Md,
        glow,
        class,
        "sd-select-trigger--glow",
    );
    let anim_class = dropdown_anim_class();
    let label_id = has_label.then(|| format!("{base_id}-label"));
    let desc_id = has_description.then(|| format!("{base_id}-desc"));
    let err_id = has_error.then(|| format!("{base_id}-err"));
    let listbox_id = format!("{base_id}-listbox");
    let aria_describedby = err_id.clone().or_else(|| desc_id.clone());

    SelectChrome {
        label_id,
        desc_id,
        err_id,
        listbox_id,
        aria_describedby,
        wrapper_cls: select_wrapper_class(&resolved.class_modifiers, class),
        container_cls: select_container_class(open),
        trigger_cls: select_trigger_class(
            size,
            open,
            has_error,
            disabled,
            &resolved.base_override,
            &resolved.radius_class,
            &resolved.glow_class,
        ),
        menu_cls: select_menu_class(
            anim_class,
            &resolved.radius_class,
            !resolved.glow_class.is_empty(),
        ),
        chevron_cls: select_chevron_class(open),
    }
}

/// Returns focus to the mounted trigger element asynchronously.
pub(crate) fn focus_mounted_trigger(trigger_mount: Signal<Option<Rc<MountedData>>>) {
    if let Some(m) = trigger_mount() {
        spawn(async move {
            let _ = m.set_focus(true).await;
        });
    }
}

/// Resets dropdown open/query/active state without changing focus.
pub(crate) fn reset_dropdown_state(
    mut is_open: Signal<bool>,
    search_query: Option<Signal<String>>,
    mut active: Signal<Option<usize>>,
) {
    is_open.set(false);
    if let Some(mut sq) = search_query {
        sq.set(String::new());
    }
    active.set(None);
}

/// Toggles dropdown open state and clears transient query/active state on close.
pub(crate) fn toggle_dropdown_open(
    mut is_open: Signal<bool>,
    search_query: Option<Signal<String>>,
    active: Signal<Option<usize>>,
) {
    if !is_open() {
        is_open.set(true);
    } else {
        reset_dropdown_state(is_open, search_query, active);
    }
}

/// Closes the dropdown menu, resets query/active state, and returns focus to the trigger.
pub(crate) fn close_select_menu(
    is_open: Signal<bool>,
    search_query: Signal<String>,
    active: Signal<Option<usize>>,
    trigger_mount: Signal<Option<Rc<MountedData>>>,
) {
    reset_dropdown_state(is_open, Some(search_query), active);
    focus_mounted_trigger(trigger_mount);
}

/// Commits a selected single value, fires `on_change`, and closes the menu.
pub(crate) fn commit_single_selection(
    mut value: Signal<Option<String>>,
    chosen: String,
    on_change: Option<EventHandler<Option<String>>>,
    is_open: Signal<bool>,
    search_query: Signal<String>,
    active: Signal<Option<usize>>,
    trigger_mount: Signal<Option<Rc<MountedData>>>,
) {
    *value.write() = Some(chosen.clone());
    if let Some(h) = &on_change {
        h.call(Some(chosen));
    }
    close_select_menu(is_open, search_query, active, trigger_mount);
}

/// Creates and selects a custom item in `Select`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn commit_single_create(
    value: Signal<Option<String>>,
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
    if let Some(hc) = &on_create {
        hc.call(trimmed.clone());
    }
    commit_single_selection(
        value,
        trimmed,
        on_change,
        is_open,
        search_query,
        active,
        trigger_mount,
    );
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

/// Result of shared dropdown keyboard navigation handling.
pub(crate) enum DropdownKeyAction {
    None,
    CommitIndex(usize),
    CommitCreate,
    Typeahead(String),
}

/// Shared keyboard navigation handler for `Select`, `MultiSelect`, and `Combobox`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_select_nav_key(
    e: &KeyboardEvent,
    mut is_open: Signal<bool>,
    search_query: Option<Signal<String>>,
    mut active: Signal<Option<usize>>,
    non_disabled: &[usize],
    item_count: usize,
    show_create: bool,
    searchable: bool,
    allow_home_end: bool,
    allow_space: bool,
    open_on_closed_enter: bool,
    trigger_mount: Option<Signal<Option<Rc<MountedData>>>>,
    allow_typeahead: bool,
) -> DropdownKeyAction {
    match e.key() {
        Key::ArrowDown => {
            e.prevent_default();
            if !is_open() {
                is_open.set(true);
                active.set(non_disabled.first().copied());
            } else {
                active.set(next_active_index(
                    non_disabled,
                    active(),
                    item_count,
                    show_create,
                ));
            }
        }
        Key::ArrowUp => {
            e.prevent_default();
            if !is_open() {
                is_open.set(true);
                active.set(non_disabled.last().copied());
            } else {
                active.set(prev_active_index(
                    non_disabled,
                    active(),
                    item_count,
                    show_create,
                ));
            }
        }
        Key::Home if allow_home_end && is_open() => {
            e.prevent_default();
            active.set(non_disabled.first().copied());
        }
        Key::End if allow_home_end && is_open() => {
            e.prevent_default();
            let end_idx = if show_create {
                Some(item_count)
            } else {
                non_disabled.last().copied()
            };
            active.set(end_idx);
        }
        Key::Enter => {
            if !is_open() {
                if open_on_closed_enter {
                    e.prevent_default();
                    is_open.set(true);
                    active.set(non_disabled.first().copied());
                }
            } else if let Some(idx) = active() {
                e.prevent_default();
                if idx < item_count {
                    return DropdownKeyAction::CommitIndex(idx);
                } else if show_create {
                    return DropdownKeyAction::CommitCreate;
                }
            } else if open_on_closed_enter {
                e.prevent_default();
            }
        }
        Key::Character(ref s) if allow_space && s == " " && (!searchable || !is_open()) => {
            e.prevent_default();
            if !is_open() {
                is_open.set(true);
                active.set(non_disabled.first().copied());
            } else if let Some(idx) = active() {
                return DropdownKeyAction::CommitIndex(idx);
            }
        }
        Key::Escape if trigger_mount.is_some() && is_open() => {
            e.prevent_default();
            reset_dropdown_state(is_open, search_query, active);
            if let Some(tm) = trigger_mount {
                focus_mounted_trigger(tm);
            }
        }
        Key::Tab if is_open() => {
            reset_dropdown_state(is_open, search_query, active);
        }
        Key::Character(ref s) if allow_typeahead && !searchable && !is_open() => {
            return DropdownKeyAction::Typeahead(s.clone());
        }
        _ => {}
    }
    DropdownKeyAction::None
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

/// Renders a list of `(index, SelectItem)` rows via [`SelectOption`], shared across grouped
/// and flat dropdown menus.
#[component]
pub(crate) fn SelectOptionRows(
    base_id: String,
    items: Vec<(usize, SelectItem)>,
    selected_values: Vec<String>,
    active_index: Option<usize>,
    #[props(default)] match_label_as_selected: bool,
    on_pick: EventHandler<String>,
) -> Element {
    rsx! {
        for (idx, item) in items {
            SelectOption {
                key: "{item.value}",
                id: "{base_id}-opt-{idx}",
                selected: if match_label_as_selected {
                    selected_values.iter().any(|v| v == &item.label || v == &item.value)
                } else {
                    selected_values.contains(&item.value)
                },
                active: active_index == Some(idx),
                item: item,
                on_pick: move |val: String| on_pick.call(val),
            }
        }
    }
}

/// Shared right-hand trigger action controls (loading spinner, clear button, chevron).
#[component]
pub(crate) fn SelectTriggerActions(
    loading: bool,
    show_clear: bool,
    clear_label: String,
    chevron_class: &'static str,
    on_clear: EventHandler<()>,
    #[props(default)] on_toggle: Option<EventHandler<()>>,
    #[props(default)] open: bool,
) -> Element {
    let locale = crate::locale::use_locale();
    rsx! {
        div { class: "sd-select-actions",
            if loading {
                div { class: "sd-select-action-btn",
                    Icon { kind: IconKind::Spinner, size: 14 }
                }
            } else {
                if show_clear {
                    button {
                        r#type: "button",
                        class: "sd-select-action-btn",
                        "aria-label": "{clear_label}",
                        title: "{clear_label}",
                        onclick: move |e| {
                            e.stop_propagation();
                            on_clear.call(());
                        },
                        Icon { kind: IconKind::X, size: 12 }
                    }
                }
                if let Some(toggle) = on_toggle {
                    button {
                        r#type: "button",
                        class: "sd-select-action-btn",
                        tabindex: "-1",
                        "aria-label": "{locale.toggle_suggestions}",
                        "aria-expanded": "{open}",
                        onclick: move |e| {
                            e.stop_propagation();
                            toggle.call(());
                        },
                        div { class: "{chevron_class}",
                            Icon { kind: IconKind::ChevronDown, size: 14 }
                        }
                    }
                } else {
                    div { class: "{chevron_class}",
                        Icon { kind: IconKind::ChevronDown, size: 14 }
                    }
                }
            }
        }
    }
}

/// Shared dropdown backdrop + `role="listbox"` container shell.
#[component]
pub(crate) fn SelectDropdownShell(
    listbox_id: String,
    menu_class: String,
    #[props(default)] label_id: Option<String>,
    #[props(default)] multiselectable: bool,
    #[props(default)] on_backdrop_close: Option<EventHandler<()>>,
    children: Element,
) -> Element {
    rsx! {
        if let Some(close) = on_backdrop_close {
            div {
                class: "sd-select-backdrop",
                // Click-through: do NOT stop propagation (A11Y-23) — the
                // outside click must still reach the document/target; the
                // close is idempotent.
                onclick: move |_| {
                    close.call(());
                },
            }
        }
        div {
            role: "listbox",
            id: "{listbox_id}",
            "aria-labelledby": label_id.as_deref(),
            "aria-multiselectable": if multiselectable { Some("true") } else { None },
            class: "{menu_class}",
            onclick: move |e| e.stop_propagation(),
            {children}
        }
    }
}

/// Complete dropdown menu shared by `Select` and `MultiSelect` (backdrop, listbox, search box,
/// and grouped/creatable options).
#[component]
pub(crate) fn SelectSearchableMenu(
    select_id: String,
    listbox_id: String,
    menu_class: String,
    label_id: Option<String>,
    multiselectable: bool,
    searchable: bool,
    search_placeholder: String,
    clear_label: String,
    is_open: Signal<bool>,
    mut search_query: Signal<String>,
    mut active: Signal<Option<usize>>,
    on_keydown: EventHandler<KeyboardEvent>,
    filtered_items: Vec<SelectItem>,
    selected_values: Vec<String>,
    nothing_found_text: String,
    create_label: Option<String>,
    on_pick: EventHandler<String>,
    on_create_pick: EventHandler<()>,
) -> Element {
    rsx! {
        SelectDropdownShell {
            listbox_id: listbox_id.clone(),
            menu_class: menu_class,
            label_id: label_id,
            multiselectable: multiselectable,
            on_backdrop_close: move |_| reset_dropdown_state(is_open, Some(search_query), active),
            if searchable {
                SelectSearchBox {
                    placeholder: search_placeholder,
                    query: search_query(),
                    clear_label: clear_label,
                    on_keydown: on_keydown,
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
                select_id: select_id,
                listbox_id: listbox_id,
                filtered_items: filtered_items,
                selected_values: selected_values,
                active_index: active(),
                nothing_found_text: nothing_found_text,
                create_label: create_label,
                on_pick: on_pick,
                on_create_pick: on_create_pick,
            }
        }
    }
}

/// Label and optional description header shared by Select, MultiSelect, and Combobox.
#[component]
pub(crate) fn SelectFieldHeader(
    label: Option<String>,
    label_id: Option<String>,
    label_for: Option<String>,
    description: Option<String>,
    desc_id: Option<String>,
) -> Element {
    rsx! {
        if let Some(lbl) = &label {
            label {
                id: if label_for.is_none() { label_id.as_deref() } else { None },
                r#for: label_for.as_deref(),
                class: "sd-select-label",
                "{lbl}"
            }
        }
        if let Some(desc) = &description {
            span {
                id: desc_id.as_deref(),
                class: "sd-select-description",
                "{desc}"
            }
        }
    }
}

/// Validation error message banner shared across select controls.
#[component]
pub(crate) fn SelectFieldError(err_id: Option<String>, error: Option<String>) -> Element {
    rsx! {
        if let Some(err) = &error {
            span {
                id: err_id.as_deref(),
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
                    let grp_header_id = grp_name.as_ref().map(|_| format!("{listbox_id}-grp-{g_idx}"));
                    let group_items: Vec<(usize, SelectItem)> = filtered_items
                        .iter()
                        .enumerate()
                        .filter(|(_, i)| &i.group == grp)
                        .map(|(idx, item)| (idx, item.clone()))
                        .collect();

                    rsx! {
                        div {
                            key: "{grp_key}",
                            role: "group",
                            "aria-labelledby": grp_header_id.as_deref(),
                            if let Some(name) = &grp_name {
                                div {
                                    id: grp_header_id.as_deref(),
                                    role: "presentation",
                                    class: "sd-select-group-header",
                                    "{name}"
                                }
                            }
                            SelectOptionRows {
                                base_id: select_id.clone(),
                                items: group_items,
                                selected_values: selected_values.clone(),
                                active_index: active_index,
                                on_pick: move |val: String| on_pick.call(val),
                            }
                        }
                    }
                }
            }

            if let Some(create_label_str) = create_label {
                {
                    let create_idx = filtered_items.len();
                    let create_cls = select_create_item_class(active_index == Some(create_idx));

                    rsx! {
                        div {
                            id: "{select_id}-opt-create",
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
