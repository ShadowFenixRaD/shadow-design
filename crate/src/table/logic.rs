use super::types::{DataTableColumn, SortDirection, TableAlign};

/// Builds the combined CSS class string for `Table`.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub(crate) fn table_classes(
    striped: bool,
    bordered: bool,
    hoverable: bool,
    compact: bool,
    sticky_header: bool,
    base_override: &str,
    class_modifiers: &str,
    class: &str,
) -> String {
    let striped_class = if striped { "sd-table--striped" } else { "" };
    let bordered_class = if bordered { "sd-table--bordered" } else { "" };
    let hover_class = if hoverable { "sd-table--hoverable" } else { "" };
    let compact_class = if compact { "sd-table--compact" } else { "" };
    let sticky_class = if sticky_header {
        "sd-table--sticky-header"
    } else {
        ""
    };
    crate::util::join_classes(&[
        "sd-table",
        striped_class,
        bordered_class,
        hover_class,
        compact_class,
        sticky_class,
        base_override,
        class_modifiers,
        class,
    ])
}

/// Builds the CSS class string for `TableRow`.
#[must_use]
pub(crate) fn table_row_classes(selected: bool, clickable: bool, class: &str) -> String {
    let sel_class = if selected {
        "sd-table-row--selected"
    } else {
        ""
    };
    let clickable_class = if clickable {
        "sd-table-row--clickable"
    } else {
        ""
    };
    crate::util::join_classes(&["sd-table-row", sel_class, clickable_class, class])
}

/// Builds the CSS class string for `TableCell`.
#[must_use]
pub(crate) fn table_cell_classes(
    align: TableAlign,
    sortable: bool,
    sort_direction: Option<SortDirection>,
    class: &str,
) -> String {
    let align_class = align.scss_class();
    let sortable_class = if sortable {
        "sd-table-cell--sortable"
    } else {
        ""
    };
    let sort_dir_class = sort_direction.map_or("", |d| d.scss_class());
    crate::util::join_classes(&[
        "sd-table-cell",
        align_class,
        sortable_class,
        sort_dir_class,
        class,
    ])
}

/// Returns the WAI-ARIA `aria-sort` value for a header cell sort direction.
#[must_use]
pub(crate) fn sort_aria_value(dir: SortDirection) -> &'static str {
    match dir {
        SortDirection::Ascending => "ascending",
        SortDirection::Descending => "descending",
        SortDirection::None => "none",
    }
}

/// Returns the sort indicator glyph for a header cell sort direction.
#[must_use]
pub(crate) fn sort_glyph(dir: SortDirection) -> &'static str {
    match dir {
        SortDirection::Ascending => "▲",
        SortDirection::Descending => "▼",
        SortDirection::None => "⇅",
    }
}

/// Returns CSS classes for a `DataTable` pagination page button.
#[must_use]
pub(crate) fn pagination_page_btn_class(is_current: bool) -> &'static str {
    if is_current {
        "px-2.5 py-1 rounded border text-xs transition-colors border-purple-500/50 bg-purple-950/60 text-purple-200 font-semibold"
    } else {
        "px-2.5 py-1 rounded border text-xs transition-colors border-white/[0.08] bg-zinc-900 text-zinc-400 hover:bg-zinc-800"
    }
}

/// Resolves the displayed sort direction for a header column.
#[must_use]
pub(crate) fn resolve_header_sort_direction(
    is_active: bool,
    sortable: bool,
    active_dir: SortDirection,
) -> Option<SortDirection> {
    if is_active {
        Some(active_dir)
    } else if sortable {
        Some(SortDirection::None)
    } else {
        None
    }
}

/// Computes the next sort key and direction when clicking a column header.
#[must_use]
pub(crate) fn compute_next_sort(
    is_active: bool,
    active_dir: SortDirection,
    col_key: &str,
) -> (Option<String>, SortDirection) {
    let next_dir = if is_active {
        active_dir.next()
    } else {
        SortDirection::Ascending
    };
    let next_key = if next_dir == SortDirection::None {
        None
    } else {
        Some(col_key.to_string())
    };
    (next_key, next_dir)
}

/// Computes total page count (at least 1).
#[must_use]
pub(crate) fn total_pages_count(total: usize, page_size: usize) -> usize {
    let safe_size = page_size.max(1);
    if total == 0 {
        1
    } else {
        total.div_ceil(safe_size)
    }
}

/// Sorts rows client-side when an active column provides a comparator.
pub(crate) fn sort_data_rows<T: Clone + 'static>(
    data: &[T],
    columns: &[DataTableColumn<T>],
    active_key: Option<&str>,
    active_dir: SortDirection,
) -> Vec<T> {
    let mut items = data.to_vec();
    let Some(key) = active_key else {
        return items;
    };
    if active_dir == SortDirection::None {
        return items;
    }
    let Some(col) = columns.iter().find(|c| c.key == key) else {
        return items;
    };
    let Some(comp) = &col.comparator else {
        return items;
    };
    items.sort_by(|a, b| {
        let ord = comp(a, b);
        if active_dir == SortDirection::Descending {
            ord.reverse()
        } else {
            ord
        }
    });
    items
}

/// Slices rows for client-side pagination based on the current page and page size.
///
/// Pagination always applies when the row set spans more than one page, regardless of
/// whether `total_items` is known (previously the page arguments were ignored in that case).
/// Out-of-range pages are clamped to the last available page instead of returning `[]`.
pub(crate) fn paginate_slice<T: Clone>(
    sorted_data: Vec<T>,
    current_page: usize,
    page_size: usize,
) -> Vec<T> {
    let safe_page_size = page_size.max(1);
    if sorted_data.len() > safe_page_size {
        // Clamp the page into the valid range so an out-of-range page (e.g. the
        // user was on page 5 when a filter shrank the data to fewer pages) never
        // yields an empty slice while rows exist (issue #101).
        let last_page = sorted_data.len().div_ceil(safe_page_size);
        let safe_page = current_page.clamp(1, last_page);
        let start = (safe_page - 1) * safe_page_size;
        let end = (start + safe_page_size).min(sorted_data.len());
        sorted_data[start..end].to_vec()
    } else {
        sorted_data
    }
}
