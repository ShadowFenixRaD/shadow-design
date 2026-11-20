use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn BreadcrumbsPage() -> Element {
    let mut separator_choice = use_signal(|| 0); // 0: Chevron, 1: Slash, 2: Dot, 3: Arrow
    let mut max_items_choice = use_signal(|| Some(3));
    let mut is_expanded = use_signal(|| false);
    let with_icons = use_signal(|| true);

    let items_data = vec![
        BreadcrumbData::new("Root")
            .with_href("#/dashboard")
            .with_icon(crate::phosphor::phosphor(IconKind::Box)),
        BreadcrumbData::new("Infrastructure")
            .with_href("#/infrastructure")
            .with_icon(crate::phosphor::phosphor(IconKind::Server)),
        BreadcrumbData::new("P2P Mesh Nodes")
            .with_href("#/mesh-nodes")
            .with_icon(crate::phosphor::phosphor(IconKind::Wifi)),
        BreadcrumbData::new("Security & Encryption")
            .with_href("#/security")
            .with_icon(crate::phosphor::phosphor(IconKind::ShieldCheck)),
        BreadcrumbData::new("Audit Log #42").with_icon(crate::phosphor::phosphor(IconKind::Lock)),
    ];

    let items_without_icons = items_data
        .iter()
        .map(|it| {
            let mut b = BreadcrumbData::new(&it.label);
            if let Some(ref h) = it.href {
                b = b.with_href(h);
            }
            b
        })
        .collect::<Vec<_>>();

    let props = vec![
        PropRow {
            name: "items",
            r#type: "Option<Vec<BreadcrumbData>>",
            default: "None",
            description: "Declarative list of navigation items (supports automatic ellipsis)",
        },
        PropRow {
            name: "max_items",
            r#type: "Option<usize>",
            default: "None",
            description: "Maximum visible items threshold. When exceeded, middle items collapse into an '...' ellipsis",
        },
        PropRow {
            name: "expanded",
            r#type: "Option<Signal<bool>>",
            default: "None",
            description: "Optional bidirectional reactive control for ellipsis expansion state",
        },
        PropRow {
            name: "on_toggle_expand",
            r#type: "Option<EventHandler<bool>>",
            default: "None",
            description: "Callback triggered when expanding or collapsing the path",
        },
        PropRow {
            name: "items_before_collapse",
            r#type: "usize",
            default: "1",
            description: "Number of items preserved at the beginning before the ellipsis",
        },
        PropRow {
            name: "items_after_collapse",
            r#type: "usize",
            default: "1",
            description: "Number of items preserved at the end after the ellipsis",
        },
        PropRow {
            name: "separator / separator_text",
            r#type: "Option<Element> / Option<String>",
            default: "IconKind::ChevronRight",
            description: "Custom visual or text separator (e.g. native SVG chevron, slash '/', '•')",
        },
    ];

    let code_snippet = r#"Breadcrumbs {
    max_items: Some(3),
    items: vec![
        BreadcrumbData::new("Root").with_href("/"),
        BreadcrumbData::new("Cluster").with_href("/cluster"),
        BreadcrumbData::new("Mesh P2P").with_href("/mesh"),
        BreadcrumbData::new("Audit Log #42"),
    ],
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Breadcrumbs" }
                Text { dimmed: true, size: TextSize::Sm, "Hierarchical breadcrumb navigation with customizable separators, context icons, and smart ellipsis collapsing for deep paths." }
            }

            FeatureBanner { feature_name: "breadcrumbs" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-6",                        // Interactive control toolbar
                        div { class: "p-4 rounded-xl bg-zinc-950/80 border border-white/[0.08] grid grid-cols-1 md:grid-cols-3 gap-4 text-xs font-mono",
                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Separator:" }
                                div { class: "grid grid-cols-2 gap-1.5",
                                    button {
                                        r#type: "button",
                                        class: if separator_choice() == 0 {
                                            "px-2 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| separator_choice.set(0),
                                        "Chevron (›)"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if separator_choice() == 1 {
                                            "px-2 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| separator_choice.set(1),
                                        "Slash (/)"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if separator_choice() == 2 {
                                            "px-2 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| separator_choice.set(2),
                                        "Dot (•)"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if separator_choice() == 3 {
                                            "px-2 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| separator_choice.set(3),
                                        "Arrow (→)"
                                    }
                                }
                            }

                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Max Items Collapse:" }
                                div { class: "flex gap-2 flex-wrap",
                                    button {
                                        r#type: "button",
                                        class: if max_items_choice().is_none() || is_expanded() {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| {
                                            max_items_choice.set(None);
                                            is_expanded.set(true);
                                        },
                                        "All (5)"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if max_items_choice() == Some(4) && !is_expanded() {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| {
                                            max_items_choice.set(Some(4));
                                            is_expanded.set(false);
                                        },
                                        "Max 4"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if max_items_choice() == Some(3) && !is_expanded() {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| {
                                            max_items_choice.set(Some(3));
                                            is_expanded.set(false);
                                        },
                                        "Max 3"
                                    }
                                }
                            }

                            div { class: "flex items-center pt-2 md:pt-0 border-t md:border-l border-white/[0.06] md:pl-4",
                                Checkbox {
                                    checked: with_icons,
                                    label: Some("Include Vector Icons".to_string()),
                                }
                            }
                        }

                        // Main preview box
                        div { class: "p-8 rounded-xl bg-zinc-950/90 border border-white/[0.08] shadow-2xl space-y-6",
                            div { class: "text-[11px] font-mono text-zinc-400 mb-2 flex items-center justify-between",
                                span { "REACTIVE HIERARCHICAL BREADCRUMB" }
                                span { class: "sd-text-accent", "Sep: {separator_choice()} | Max: {max_items_choice():?} | Expanded: {is_expanded()}" }
                            }

                            div { class: "p-4 rounded-lg bg-zinc-950/80 border border-white/[0.06]",
                                Breadcrumbs {
                                    items: if with_icons() { items_data.clone() } else { items_without_icons.clone() },
                                    max_items: max_items_choice(),
                                    expanded: is_expanded,
                                    separator_text: match separator_choice() {
                                        1 => Some("/".to_string()),
                                        2 => Some("•".to_string()),
                                        3 => Some("→".to_string()),
                                        _ => None,
                                    },
                                }
                            }

                            // Direct compositional demo (manual BreadcrumbItem)
                            div { class: "pt-4 border-t border-white/[0.06] space-y-3",
                                div { class: "text-xs font-semibold text-zinc-400 uppercase tracking-wider text-[10px]", "Direct Composition (Manual RSX):" }
                                Breadcrumbs {
                                    BreadcrumbItem { href: "#/", "Home" }
                                    li { class: "sd-breadcrumbs__separator", "›" }
                                    BreadcrumbItem { href: "#/settings", "Settings" }
                                    li { class: "sd-breadcrumbs__separator", "›" }
                                    BreadcrumbItem { is_current: true, "Cryptography & HSM Keys" }
                                }
                            }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}