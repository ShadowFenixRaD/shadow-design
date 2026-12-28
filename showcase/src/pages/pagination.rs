use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn PaginationPage() -> Element {
    let mut page = use_signal(|| 1);
    let mut total_pages = use_signal(|| 12);
    let siblings = use_signal(|| 1);
    let boundaries = use_signal(|| 1);
    let mut size = use_signal(|| ControlSize::Md);
    let show_edges = use_signal(|| true);
    let show_controls = use_signal(|| true);
    let is_disabled = use_signal(|| false);

    let props: &'static [PropRow] = &[
        PropRow {
            name: "page",
            r#type: "Signal<usize>",
            default: "use_signal(|| 1)",
            description:
                "Bidirectional reactive signal linked to the current page (1-indexed)",
        },
        PropRow {
            name: "total",
            r#type: "usize",
            default: "-",
            description:
                "Total number of calculated pages (e.g., total_items / items_per_page)",
        },
        PropRow {
            name: "siblings",
            r#type: "usize",
            default: "1",
            description:
                "Number of adjacent pages shown before and after the active page before ellipses",
        },
        PropRow {
            name: "boundaries",
            r#type: "usize",
            default: "1",
            description: "Number of always visible pages at the start and end of the range",
        },
        PropRow {
            name: "show_edges",
            r#type: "bool",
            default: "false",
            description: "Shows First Page («) and Last Page (») jump buttons",
        },
        PropRow {
            name: "show_controls",
            r#type: "bool",
            default: "true",
            description: "Shows Previous (‹) and Next (›) navigation buttons",
        },
        PropRow {
            name: "size",
            r#type: "ControlSize",
            default: "ControlSize::Md",
            description: "Control size: ControlSize::Sm, Md, or Lg",
        },
        PropRow {
            name: "on_change",
            r#type: "Option<EventHandler<usize>>",
            default: "None",
            description: "Callback emitted on every page transition",
        },
    ];

let current_p = page();
    let records = (1..=4)
        .map(|i| {
            let id = (current_p - 1) * 4 + i;
            (
                id,
                format!("TX-NODE-{:04}", id),
                format!("0x{:x}..{:x}", id * 1234, id * 9876),
                id % 2 == 0,
            )
        })
        .collect::<Vec<_>>();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Pagination" }
                Text { dimmed: true, size: TextSize::Sm, "Numbered pagination navigation bar with elliptic jump calculation, directional controls, quick edge jumps, and responsive support." }
            }

            FeatureBanner { feature_name: "pagination" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-6",
                        div { class: "p-4 rounded-xl sd-surface border border-white/[0.08] grid grid-cols-1 md:grid-cols-3 gap-4 text-xs font-mono",
                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Total Pages:" }
                                div { class: "flex gap-2",
                                    button {
                                        r#type: "button",
                                        class: if total_pages() == 8 {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| {
                                            total_pages.set(8);
                                            // Keep the current page inside the new range.
                                            page.set(page().min(8));
                                        },
                                        "8 Pages"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if total_pages() == 15 {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| {
                                            total_pages.set(15);
                                            // Keep the current page inside the new range.
                                            page.set(page().min(15));
                                        },
                                        "15 Pages"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if total_pages() == 30 {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| {
                                            total_pages.set(30);
                                            // Clamp is a no-op when growing, but keeps
                                            // the invariant explicit for every transition.
                                            page.set(page().min(30));
                                        },
                                        "30 Pages"
                                    }
                                }
                            }

                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Control Size:" }
                                div { class: "flex gap-2",
                                    button {
                                        r#type: "button",
                                        class: if size() == ControlSize::Sm {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| size.set(ControlSize::Sm),
                                        "Small"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if size() == ControlSize::Md {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| size.set(ControlSize::Md),
                                        "Medium"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if size() == ControlSize::Lg {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| size.set(ControlSize::Lg),
                                        "Large"
                                    }
                                }
                            }

                            div { class: "flex flex-col justify-center space-y-2 pt-2 md:pt-0 border-t md:border-t-0 md:border-l border-white/[0.06] md:pl-4",
                                Checkbox {
                                    checked: show_edges,
                                    label: Some("Show Edges (« / »)".to_string()),
                                }
                                Checkbox {
                                    checked: show_controls,
                                    label: Some("Show Prev/Next Controls".to_string()),
                                }
                                Checkbox {
                                    checked: is_disabled,
                                    label: Some("Disable Bar".to_string()),
                                }
                            }
                        }

                        div { class: "p-6 rounded-xl bg-zinc-950 border border-white/[0.08] shadow-2xl space-y-6",
                            div { class: "flex items-center justify-between text-xs font-mono text-zinc-400 pb-3 border-b border-white/[0.06]",
                                span { "PAGINATED AUDIT TABLE (REAL-TIME RECORDS)" }
                                span { class: "sd-text-accent font-bold", "Page {page()} of {total_pages()}" }
                            }

                            div { class: "space-y-2",
                                for (id, name, hash, verified) in records {
                                    div {
                                        key: "{id}",
                                        class: "p-3 rounded-lg bg-zinc-950/60 border border-white/[0.04] flex items-center justify-between hover:border-white/[0.1] transition-colors",
                                        div { class: "flex items-center gap-3",
                                            span { class: "text-xs font-mono sd-text-accent font-bold w-12", "#{id:03}" }
                                            div {
                                                div { class: "text-xs font-medium text-zinc-200", "{name}" }
                                                div { class: "text-[10px] font-mono text-zinc-500", "Cryptographic digest: {hash}" }
                                            }
                                        }
                                        Badge {
                                            content: if verified { "VERIFIED".to_string() } else { "PENDING".to_string() },
                                            variant: if verified { BadgeVariant::Success } else { BadgeVariant::Default },
                                        }
                                    }
                                }
                            }

                            div { class: "pt-4 border-t border-white/[0.06] flex items-center justify-between flex-wrap gap-4",
                                div { class: "text-[11px] font-mono text-zinc-500",
                                    "Displaying 4 items per page"
                                }
                                Pagination {
                                    page: page,
                                    total: total_pages(),
                                    siblings: siblings(),
                                    boundaries: boundaries(),
                                    show_controls: show_controls(),
                                    show_edges: show_edges(),
                                    size: size(),
                                    disabled: is_disabled(),
                                }
                            }
                        }
                    }
                },
                snippet: "pagination_1.rs",
                props: props,
            }
        }
    }
}
