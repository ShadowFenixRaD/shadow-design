use dioxus::prelude::*;

use super::logic::{
    sort_aria_value, sort_glyph, table_cell_classes, table_classes, table_row_classes,
};
use super::types::{SortDirection, TableAlign};

/// Main container for high-performance semantic tables.
#[component]
pub fn Table(
    #[props(default)] striped: bool,
    #[props(default)] bordered: bool,
    #[props(default = true)] hoverable: bool,
    #[props(default)] compact: bool,
    #[props(default)] sticky_header: bool,
    #[props(default)] class: String,
    #[props(default)] id: Option<String>,
    children: Element,
) -> Element {
    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("table", &class);
    let combined_table_class = table_classes(
        striped,
        bordered,
        hoverable,
        compact,
        sticky_header,
        &base_override,
        &class_modifiers,
        &class,
    );

    rsx! {
        div {
            class: "sd-table-container",
            id: id,
            table {
                class: "{combined_table_class}",
                {children}
            }
        }
    }
}

/// Table header (`<thead>`).
#[component]
pub fn TableHeader(
    #[props(default)] class: String,
    children: Element,
) -> Element {
    rsx! {
        thead {
            class: "sd-table-header {class}",
            {children}
        }
    }
}

/// Table body (`<tbody>`).
#[component]
pub fn TableBody(
    #[props(default)] class: String,
    children: Element,
) -> Element {
    rsx! {
        tbody {
            class: "sd-table-body {class}",
            {children}
        }
    }
}

/// Table footer (`<tfoot>`).
#[component]
pub fn TableFooter(
    #[props(default)] class: String,
    children: Element,
) -> Element {
    rsx! {
        tfoot {
            class: "sd-table-footer {class}",
            {children}
        }
    }
}

/// Single table row (`<tr>`) supporting selected state and click interactivity.
#[component]
pub fn TableRow(
    #[props(default)] selected: bool,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let row_class = table_row_classes(selected, onclick.is_some(), &class);

    rsx! {
        tr {
            class: "{row_class}",
            onclick: move |e| {
                if let Some(h) = &onclick {
                    h.call(e);
                }
            },
            {children}
        }
    }
}

/// Single table cell: data cell (`<td>`) or header cell (`<th>`), supporting alignment and interactive sorting.
#[component]
pub fn TableCell(
    #[props(default)] is_header: bool,
    #[props(default)] align: TableAlign,
    #[props(default)] sort_direction: Option<SortDirection>,
    #[props(default)] on_sort: Option<EventHandler<()>>,
    #[props(default)] col_span: Option<usize>,
    #[props(default)] class: String,
    #[props(default)] style: Option<String>,
    children: Element,
) -> Element {
    let combined_class = table_cell_classes(align, on_sort.is_some(), sort_direction, &class);
    let cs_attr = col_span.map(|n| n.to_string());

    if is_header {
        let aria_sort = sort_direction.map(sort_aria_value);

        rsx! {
            th {
                class: "{combined_class}",
                style: style,
                colspan: cs_attr.as_deref(),
                aria_sort: aria_sort,
                onclick: move |_| {
                    if let Some(h) = &on_sort {
                        h.call(());
                    }
                },
                div {
                    class: "sd-table-cell__inner",
                    span { class: "sd-table-cell__label", {children} }
                    if let Some(dir) = sort_direction {
                        span {
                            class: "sd-table-cell__sort-icon",
                            aria_hidden: "true",
                            "{sort_glyph(dir)}"
                        }
                    }
                }
            }
        }
    } else {
        rsx! {
            td {
                class: "{combined_class}",
                style: style,
                colspan: cs_attr.as_deref(),
                {children}
            }
        }
    }
}
