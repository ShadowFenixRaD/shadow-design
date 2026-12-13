use crate::a11y::ControlSize;

use super::types::SelectItem;

/// Helper to determine the display label and placeholder state for a selected value.
#[must_use]
pub fn display_label(data: &[SelectItem], value: Option<&str>, placeholder: &str) -> (String, bool) {
    match value {
        Some(val) => {
            if let Some(item) = data.iter().find(|i| i.value == val) {
                (item.label.clone(), false)
            } else {
                (val.to_string(), false)
            }
        }
        None => (placeholder.to_string(), true),
    }
}

/// Helper to filter items based on a query string across label, value, and description.
#[must_use]
pub fn filter_items(data: &[SelectItem], q: &str) -> Vec<SelectItem> {
    let q = q.trim().to_lowercase();
    if q.is_empty() {
        data.to_vec()
    } else {
        data.iter()
            .filter(|i| {
                i.label.to_lowercase().contains(&q)
                    || i.value.to_lowercase().contains(&q)
                    || i.description
                        .as_deref()
                        .unwrap_or("")
                        .to_lowercase()
                        .contains(&q)
            })
            .cloned()
            .collect()
    }
}

/// Debug-only uniqueness check for `SelectItem::value`.
pub(crate) fn assert_unique_item_values(data: &[SelectItem]) {
    #[cfg(debug_assertions)]
    {
        let mut seen = std::collections::HashSet::new();
        for item in data {
            debug_assert!(
                seen.insert(&item.value),
                "Duplicate SelectItem value detected: '{}'. Each SelectItem must have a unique value.",
                item.value
            );
        }
    }
    #[cfg(not(debug_assertions))]
    let _ = data;
}

/// Merges base items with runtime-created items without duplicating values.
#[must_use]
pub(crate) fn merge_created_items(data: &[SelectItem], created: &[SelectItem]) -> Vec<SelectItem> {
    let mut merged = data.to_vec();
    for item in created {
        if !merged.iter().any(|existing| existing.value == item.value) {
            merged.push(item.clone());
        }
    }
    merged
}

/// Collects indices of enabled items in `items`.
#[must_use]
pub(crate) fn non_disabled_indices(items: &[SelectItem]) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| !item.disabled)
        .map(|(i, _)| i)
        .collect()
}

/// Preserves distinct group header ordering from filtered items.
#[must_use]
pub(crate) fn collect_groups(items: &[SelectItem]) -> Vec<Option<String>> {
    let mut groups = Vec::new();
    for item in items {
        if !groups.contains(&item.group) {
            groups.push(item.group.clone());
        }
    }
    groups
}

/// Returns `true` when `normalized_query` exactly matches an item's label or value (case-insensitive).
#[must_use]
pub(crate) fn has_exact_match(all_data: &[SelectItem], normalized_query: &str) -> bool {
    !normalized_query.is_empty()
        && all_data.iter().any(|i| {
            i.label.to_lowercase() == normalized_query
                || i.value.to_lowercase() == normalized_query
        })
}

/// Computes the `aria-activedescendant` DOM ID for the current active option.
#[must_use]
pub(crate) fn active_option_id(
    base_id: &str,
    active: Option<usize>,
    filtered_len: usize,
) -> Option<String> {
    active.map(|idx| {
        if idx < filtered_len {
            format!("{base_id}-opt-{idx}")
        } else {
            format!("{base_id}-opt-create")
        }
    })
}

/// Computes the next keyboard-navigable option index for `ArrowDown`.
#[must_use]
pub(crate) fn next_active_index(
    non_disabled: &[usize],
    current: Option<usize>,
    item_count: usize,
    allow_create: bool,
) -> Option<usize> {
    match current {
        None => non_disabled.first().copied(),
        Some(curr) => {
            let mut found = non_disabled.iter().copied().find(|&idx| idx > curr);
            if found.is_none() && allow_create && curr < item_count {
                found = Some(item_count);
            }
            found.or_else(|| non_disabled.first().copied())
        }
    }
}

/// Computes the previous keyboard-navigable option index for `ArrowUp`.
#[must_use]
pub(crate) fn prev_active_index(
    non_disabled: &[usize],
    current: Option<usize>,
    item_count: usize,
    allow_create: bool,
) -> Option<usize> {
    match current {
        None => non_disabled.last().copied(),
        Some(curr) => {
            let found = non_disabled.iter().rev().copied().find(|&idx| idx < curr);
            found.or_else(|| {
                if allow_create {
                    Some(item_count)
                } else {
                    non_disabled.last().copied()
                }
            })
        }
    }
}

/// Finds the first enabled item matching a typed prefix (for closed-select typeahead).
#[must_use]
pub(crate) fn find_typeahead_match(items: &[SelectItem], key: &str) -> Option<(usize, String)> {
    let target = key.to_lowercase();
    items
        .iter()
        .enumerate()
        .find(|(_, item)| !item.disabled && item.label.to_lowercase().starts_with(&target))
        .map(|(idx, item)| (idx, item.value.clone()))
}

/// Toggles membership of `val` in a multi-select value list.
#[must_use]
pub(crate) fn toggle_multi_value(current: &[String], val: &str) -> Vec<String> {
    let mut next = current.to_vec();
    if let Some(pos) = next.iter().position(|x| x == val) {
        next.remove(pos);
    } else {
        next.push(val.to_string());
    }
    next
}

/// Splits selected values into visible chips and overflow count.
#[must_use]
pub(crate) fn multi_display_slice(
    selected: &[String],
    max_display: Option<usize>,
) -> (Vec<String>, usize) {
    let limit = max_display.unwrap_or(usize::MAX);
    let visible = selected.iter().take(limit).cloned().collect();
    let overflow = selected.len().saturating_sub(limit);
    (visible, overflow)
}

/// Resolves the display label for a selected item value.
#[must_use]
pub(crate) fn resolve_item_label(all_data: &[SelectItem], val: &str) -> String {
    all_data
        .iter()
        .find(|i| i.value == val)
        .map_or_else(|| val.to_string(), |i| i.label.clone())
}

/// Computes `aria-describedby` prioritizing error over description.
#[must_use]
pub(crate) fn aria_described_by(
    has_error: bool,
    has_desc: bool,
    err_id: &str,
    desc_id: &str,
) -> Option<String> {
    if has_error {
        Some(err_id.to_string())
    } else if has_desc {
        Some(desc_id.to_string())
    } else {
        None
    }
}

/// Returns the dropdown enter animation class.
#[must_use]
pub(crate) fn dropdown_anim_class() -> &'static str {
    #[cfg(feature = "animation")]
    {
        crate::animation::Animations::DROPDOWN_ENTER
    }
    #[cfg(not(feature = "animation"))]
    {
        "animate-dropdown-enter"
    }
}

/// Joins non-empty CSS class tokens with single spaces.
#[must_use]
pub(crate) fn join_classes(parts: &[&str]) -> String {
    parts
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[must_use]
pub(crate) fn select_wrapper_class(class_modifiers: &str, extra: &str) -> String {
    join_classes(&["sd-select-wrapper", class_modifiers, extra])
}

#[must_use]
pub(crate) fn select_container_class(open: bool) -> &'static str {
    if open {
        "sd-select-container sd-select-container--open"
    } else {
        "sd-select-container"
    }
}

#[must_use]
pub(crate) fn select_trigger_class(
    size: ControlSize,
    open: bool,
    has_error: bool,
    disabled: bool,
    base_override: &str,
    radius_class: &str,
    glow_class: &str,
) -> String {
    let size_class = format!("sd-select-trigger{}", size.class_modifier());
    let open_cls = if open { "sd-select-trigger--open" } else { "" };
    let err_cls = if has_error { "sd-select-trigger--error" } else { "" };
    let dis_cls = if disabled { "sd-select-trigger--disabled" } else { "" };
    join_classes(&[
        "sd-select-trigger",
        &size_class,
        open_cls,
        err_cls,
        dis_cls,
        base_override,
        radius_class,
        glow_class,
    ])
}

#[must_use]
pub(crate) fn select_option_class(selected: bool, disabled: bool, active: bool) -> String {
    let sel_cls = if selected { "sd-select-item--selected" } else { "" };
    let dis_cls = if disabled { "sd-select-item--disabled" } else { "" };
    let act_cls = if active { "sd-select-item--active" } else { "" };
    join_classes(&["sd-select-item", sel_cls, dis_cls, act_cls])
}

#[must_use]
pub(crate) fn select_menu_class(anim_class: &str, radius_class: &str) -> String {
    join_classes(&["sd-select-menu", anim_class, radius_class])
}

#[must_use]
pub(crate) fn select_chevron_class(open: bool) -> &'static str {
    if open {
        "sd-select-chevron sd-select-chevron--open"
    } else {
        "sd-select-chevron"
    }
}

#[must_use]
pub(crate) fn select_create_item_class(is_active: bool) -> &'static str {
    if is_active {
        "sd-select-item sd-select-item--creatable sd-select-item--active"
    } else {
        "sd-select-item sd-select-item--creatable"
    }
}
