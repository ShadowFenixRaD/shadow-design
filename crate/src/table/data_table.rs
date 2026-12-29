use dioxus::prelude::*;

use super::logic::{
    compute_next_sort, paginate_slice, pagination_page_btn_class, resolve_header_sort_direction,
    sort_data_rows, total_pages_count,
};
use super::components::{Table, TableBody, TableCell, TableHeader, TableRow};
use super::types::{DataTableColumn, SortDirection, TableAlign};

const PAGINATION_STEP_BTN_CLASS: &str = "px-2.5 py-1 rounded border border-white/[0.08] bg-zinc-900 text-zinc-300 disabled:opacity-40 disabled:cursor-not-allowed hover:bg-zinc-800 transition-colors";

#[allow(clippy::too_many_arguments)]
fn apply_column_sort(
    is_active_col: bool,
    active_sort_dir: SortDirection,
    col_key: &str,
    sort_key: Option<Signal<Option<String>>>,
    mut internal_sort_key: Signal<Option<String>>,
    sort_direction: Option<Signal<SortDirection>>,
    mut internal_sort_dir: Signal<SortDirection>,
    page: Option<Signal<usize>>,
    mut internal_page: Signal<usize>,
    on_sort: Option<EventHandler<(String, SortDirection)>>,
) {
    let (next_key, next_dir) = compute_next_sort(is_active_col, active_sort_dir, col_key);
    if let Some(mut sk) = sort_key {
        sk.set(next_key);
    } else {
        internal_sort_key.set(next_key);
    }
    if let Some(mut sd) = sort_direction {
        sd.set(next_dir);
    } else {
        internal_sort_dir.set(next_dir);
    }
    if let Some(mut p) = page {
        p.set(1);
    } else {
        internal_page.set(1);
    }
    if let Some(h) = &on_sort {
        h.call((col_key.to_string(), next_dir));
    }
}

#[component]
fn DataTableLoadingOverlay() -> Element {
    rsx! {
        div {
            class: "sd-data-table__loading-overlay",
            div { class: "sd-data-table__loading-spinner" }
            span { class: "sd-data-table__loading-text", "Loading data..." }
        }
    }
}

#[component]
fn DataTableHeaderCell(
    header: String,
    align: TableAlign,
    sort_direction: Option<SortDirection>,
    width: Option<String>,
    on_sort: Option<EventHandler<()>>,
) -> Element {
    rsx! {
        TableCell {
            is_header: true,
            align: align,
            sort_direction: sort_direction,
            on_sort: on_sort,
            style: width.map(|w| format!("width: {w};")),
            "{header}"
        }
    }
}

#[component]
fn DataTableEmptyRow(col_span: usize, empty_state: Option<Element>) -> Element {
    rsx! {
        TableRow {
            TableCell {
                class: "sd-table-cell--empty text-center py-10",
                col_span: Some(col_span),
                if let Some(empty) = empty_state {
                    {empty}
                } else {
                    div { class: "text-zinc-500 py-6 text-sm font-mono", "No data available" }
                }
            }
        }
    }
}

#[component]
fn DataTablePagination(
    on_page_change: EventHandler<usize>,
    current_page: usize,
    total: usize,
    total_pages: usize,
) -> Element {
    rsx! {
        div { class: "sd-data-table__pagination flex items-center justify-between px-4 py-3 border-t border-white/[0.08] text-xs text-zinc-400 font-mono",
            div {
                "Items: "
                span { class: "text-zinc-200 font-semibold", "{total}" }
                " • Page "
                span { class: "text-zinc-200 font-semibold", "{current_page}" }
                " of "
                span { class: "text-zinc-200 font-semibold", "{total_pages}" }
            }
            div { class: "flex items-center gap-1.5",
                button {
                    class: PAGINATION_STEP_BTN_CLASS,
                    disabled: current_page <= 1,
                    onclick: move |_| {
                        if current_page > 1 {
                            on_page_change.call(current_page - 1);
                        }
                    },
                    "« Prec"
                }
                for p_num in 1..=total_pages {
                    button {
                        key: "{p_num}",
                        class: "{pagination_page_btn_class(p_num == current_page)}",
                        onclick: move |_| on_page_change.call(p_num),
                        "{p_num}"
                    }
                }
                button {
                    class: PAGINATION_STEP_BTN_CLASS,
                    disabled: current_page >= total_pages,
                    onclick: move |_| {
                        if current_page < total_pages {
                            on_page_change.call(current_page + 1);
                        }
                    },
                    "Succ »"
                }
            }
        }
    }
}

/// Generic DataTable component over row type `T`.
/// Includes interactive sorting, dynamic pagination, empty state, and loading overlay.
#[component]
pub fn DataTable<T: Clone + PartialEq + 'static>(
    data: Vec<T>,
    columns: Vec<DataTableColumn<T>>,
    #[props(default)] page: Option<Signal<usize>>,
    #[props(default = 10)] page_size: usize,
    #[props(default)] total_items: Option<usize>,
    #[props(default)] sort_key: Option<Signal<Option<String>>>,
    #[props(default)] sort_direction: Option<Signal<SortDirection>>,
    #[props(default)] on_sort: Option<EventHandler<(String, SortDirection)>>,
    #[props(default)] on_row_click: Option<EventHandler<T>>,
    #[props(default)] loading: bool,
    #[props(default)] empty_state: Option<Element>,
    #[props(default)] striped: bool,
    #[props(default)] bordered: bool,
    #[props(default)] compact: bool,
    #[props(default = true)] hoverable: bool,
    #[props(default)] class: String,
) -> Element {
    let internal_sort_key = use_signal(|| None::<String>);
    let internal_sort_dir = use_signal(|| SortDirection::None);
    let mut internal_page = use_signal(|| 1usize);

    let active_sort_key = sort_key.map_or_else(&*internal_sort_key, |s| s());
    let active_sort_dir = sort_direction.map_or_else(&*internal_sort_dir, |s| s());
    let requested_page = page.map_or(internal_page(), |p| p());

    // Route page changes to the caller-provided signal when present, otherwise to the
    // internal fallback state, so the pagination UI works with and without a `page` prop.
    let set_page: EventHandler<usize> = if page.is_some() {
        EventHandler::new(move |next: usize| {
            if let Some(mut p) = page {
                p.set(next);
            }
        })
    } else {
        EventHandler::new(move |next: usize| {
            internal_page.set(next);
        })
    };

    let sorted_data = sort_data_rows(&data, &columns, active_sort_key.as_deref(), active_sort_dir);
    let total = total_items.unwrap_or(sorted_data.len());
    let total_pages = total_pages_count(total, page_size);
    // Clamp the requested page into the valid range: after filtering, a stale
    // signal value could point past the last page (issue #101). total_pages is
    // always >= 1, so the clamp bounds are well-ordered. `paginate_slice` clamps
    // against the actual row count as well, keeping both consistent.
    let current_page = requested_page.clamp(1, total_pages);
    let display_items = paginate_slice(sorted_data, current_page, page_size);

    rsx! {
        div { class: "sd-data-table-wrapper {class}",
            if loading {
                DataTableLoadingOverlay {}
            }

            Table {
                striped: striped,
                bordered: bordered,
                compact: compact,
                hoverable: hoverable,
                TableHeader {
                    TableRow {
                        for col in &columns {
                            {
                                let col_key = col.key.clone();
                                let is_active_col = active_sort_key.as_ref() == Some(&col_key);
                                // A sortable flag without a comparator would render a clickable
                                // header whose sort is inert; only offer sorting when it works.
                                let is_sortable = col.sortable && col.comparator.is_some();
                                let col_dir = resolve_header_sort_direction(
                                    is_active_col,
                                    is_sortable,
                                    active_sort_dir,
                                );
                                let on_sort_handler = is_sortable.then(|| {
                                    let c_key = col_key.clone();
                                    EventHandler::new(move |_| {
                                        apply_column_sort(
                                            is_active_col,
                                            active_sort_dir,
                                            &c_key,
                                            sort_key,
                                            internal_sort_key,
                                            sort_direction,
                                            internal_sort_dir,
                                            page,
                                            internal_page,
                                            on_sort,
                                        );
                                    })
                                });

                                rsx! {
                                    DataTableHeaderCell {
                                        key: "{col_key}",
                                        header: col.header.clone(),
                                        align: col.align,
                                        sort_direction: col_dir,
                                        width: col.width.clone(),
                                        on_sort: on_sort_handler,
                                    }
                                }
                            }
                        }
                    }
                }
                TableBody {
                    if display_items.is_empty() {
                        DataTableEmptyRow {
                            col_span: columns.len(),
                            empty_state: empty_state,
                        }
                    } else {
                        for (idx, item) in display_items.iter().enumerate() {
                            {
                                let on_click_row = on_row_click.as_ref().map(|h| {
                                    let it = item.clone();
                                    let h_clone = *h;
                                    EventHandler::new(move |_| h_clone.call(it.clone()))
                                });

                                rsx! {
                                    TableRow {
                                        key: "{idx}",
                                        onclick: on_click_row,
                                        for col in &columns {
                                            TableCell {
                                                key: "{col.key}",
                                                align: col.align,
                                                {(col.render)(item)}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            DataTablePagination {
                on_page_change: set_page,
                current_page: current_page,
                total: total,
                total_pages: total_pages,
            }
        }
    }
}
