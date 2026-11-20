use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[derive(Clone, PartialEq, Debug)]
pub struct PeerRecord {
    pub id: &'static str,
    pub name: &'static str,
    pub latency: u32,
    pub region: &'static str,
    pub status: &'static str,
    pub tx_rate: &'static str,
}

#[component]
pub fn TablesPage() -> Element {
    let striped = use_signal(|| true);
    let bordered = use_signal(|| false);
    let hoverable = use_signal(|| true);
    let compact = use_signal(|| false);
    let loading = use_signal(|| false);

    let page = use_signal(|| 1usize);
    let sort_key = use_signal(|| Some("latency".to_string()));
    let sort_direction = use_signal(|| SortDirection::Ascending);

    let all_records = vec![
        PeerRecord { id: "node-01", name: "Relay Alpha", latency: 8, region: "EU-Central", status: "Online", tx_rate: "128 MB/s" },
        PeerRecord { id: "node-02", name: "Relay Beta", latency: 14, region: "EU-West", status: "Online", tx_rate: "94 MB/s" },
        PeerRecord { id: "node-03", name: "Gate Gamma", latency: 26, region: "US-East", status: "Online", tx_rate: "65 MB/s" },
        PeerRecord { id: "node-04", name: "Router Delta", latency: 42, region: "US-West", status: "Syncing", tx_rate: "31 MB/s" },
        PeerRecord { id: "node-05", name: "Relay Epsilon", latency: 58, region: "AP-East", status: "Online", tx_rate: "48 MB/s" },
        PeerRecord { id: "node-06", name: "Storage Zeta", latency: 74, region: "SA-East", status: "Syncing", tx_rate: "19 MB/s" },
        PeerRecord { id: "node-07", name: "Sensor Eta", latency: 91, region: "AF-South", status: "Offline", tx_rate: "0 MB/s" },
        PeerRecord { id: "node-08", name: "Cluster Theta", latency: 110, region: "OC-East", status: "Offline", tx_rate: "0 MB/s" },
    ];

    let columns = vec![
        DataTableColumn::text("id", "Node ID", |r: &PeerRecord| r.id.to_string())
            .with_width("110px"),
        DataTableColumn::new("name", "Device Name", |r: &PeerRecord| {
            let name = r.name;
            rsx! {
                span { class: "font-semibold text-zinc-100", "{name}" }
            }
        })
        .with_sort_by(|r: &PeerRecord| r.name),
        DataTableColumn::text("region", "Region", |r: &PeerRecord| r.region.to_string())
            .with_width("130px"),
        DataTableColumn::new("latency", "Latency", |r: &PeerRecord| {
            let lat = r.latency;
            let badge_variant = if lat < 30 {
                BadgeVariant::Success
            } else if lat < 70 {
                BadgeVariant::Warning
            } else {
                BadgeVariant::Danger
            };
            let label_str = format!("{lat} ms");
            rsx! {
                Badge { variant: badge_variant, label: label_str }
            }
        })
        .with_align(TableAlign::Center)
        .with_width("120px")
        .with_sort_by(|r: &PeerRecord| r.latency),
        DataTableColumn::new("status", "Status", |r: &PeerRecord| {
            let st = r.status;
            let (dot_color, text_color) = match st {
                "Online" => ("bg-emerald-400 shadow-sm", "text-emerald-300"),
                "Syncing" => ("bg-purple-400 shadow-sm", "text-purple-300"),
                _ => ("bg-zinc-600", "text-zinc-500"),
            };
            rsx! {
                div { class: "inline-flex items-center gap-2",
                    span { class: "w-2 h-2 rounded-full {dot_color}" }
                    span { class: "text-xs font-mono {text_color}", "{st}" }
                }
            }
        })
        .with_width("120px")
        .with_sort_by(|r: &PeerRecord| r.status),
        DataTableColumn::text("tx_rate", "Throughput", |r: &PeerRecord| r.tx_rate.to_string())
            .with_align(TableAlign::Right)
            .with_width("130px")
            .with_sort_by(|r: &PeerRecord| {
                r.tx_rate.split_whitespace().next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(0)
            }),
    ];

    let props = vec![
        PropRow {
            name: "striped",
            r#type: "bool",
            default: "false",
            description: "Alternates even row background colors for improved readability",
        },
        PropRow {
            name: "bordered",
            r#type: "bool",
            default: "false",
            description: "Adds vertical and horizontal borders between all cells",
        },
        PropRow {
            name: "hoverable",
            r#type: "bool",
            default: "true",
            description: "Highlights rows on hover with a subtle accent micro-glow",
        },
        PropRow {
            name: "compact",
            r#type: "bool",
            default: "false",
            description: "Reduces cell padding for high-density data tables",
        },
        PropRow {
            name: "sticky_header",
            r#type: "bool",
            default: "false",
            description: "Keeps the table header pinned during vertical scrolling",
        },
        PropRow {
            name: "page",
            r#type: "Option<Signal<usize>>",
            default: "None",
            description: "Current page signal for active pagination",
        },
        PropRow {
            name: "sort_key",
            r#type: "Option<Signal<Option<String>>>",
            default: "None",
            description: "Signal holding the currently sorted column key",
        },
        PropRow {
            name: "sort_direction",
            r#type: "Option<Signal<SortDirection>>",
            default: "None",
            description: "Signal holding the active sort direction (None, Ascending, Descending)",
        },
        PropRow {
            name: "on_sort",
            r#type: "Option<EventHandler<(String, SortDirection)>>",
            default: "None",
            description: "Callback invoked when sort column or direction changes",
        },
        PropRow {
            name: "loading",
            r#type: "bool",
            default: "false",
            description: "Displays a blurred semi-transparent overlay with a loading spinner",
        },
    ];

    let code_snippet = r#"DataTable {
    data: peer_records,
    columns: columns,
    page: Some(page),
    page_size: 4,
    sort_key: Some(sort_key),
    sort_direction: Some(sort_direction),
    striped: true,
    hoverable: true,
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Table & DataTable" }
                Text { dimmed: true, size: TextSize::Sm, "High-performance responsive semantic tables with interactive sorting, pagination, loading overlays, and selectable rows." }
            }

            FeatureBanner { feature_name: "table" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-6",
                        // Live DataTable
                        DataTable {
                            data: all_records,
                            columns: columns,
                            page: Some(page),
                            page_size: 4,
                            sort_key: Some(sort_key),
                            sort_direction: Some(sort_direction),
                            striped: striped(),
                            bordered: bordered(),
                            hoverable: hoverable(),
                            compact: compact(),
                            loading: loading(),
                        }

                        // Controls
                        div { class: "p-5 rounded-xl bg-zinc-950/60 border border-white/[0.08] flex flex-wrap gap-6 items-center text-xs text-zinc-300",
                            Checkbox {
                                checked: striped,
                                label: "Striped Rows".to_string(),
                                size: CheckboxSize::Sm,
                            }
                            Checkbox {
                                checked: bordered,
                                label: "Cell Borders (Bordered)".to_string(),
                                size: CheckboxSize::Sm,
                            }
                            Checkbox {
                                checked: hoverable,
                                label: "Hover Rows".to_string(),
                                size: CheckboxSize::Sm,
                            }
                            Checkbox {
                                checked: compact,
                                label: "Compact".to_string(),
                                size: CheckboxSize::Sm,
                            }
                            Checkbox {
                                checked: loading,
                                label: "Loading State".to_string(),
                                size: CheckboxSize::Sm,
                            }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }

            // Simple Table Primitives Section
            div { class: "space-y-4 pt-4 border-t border-white/[0.06]",
                Heading { order: HeadingOrder::H3, "Building with Semantic Primitives" }
                Text { dimmed: true, size: TextSize::Sm, "Direct usage of Table, TableHeader, TableBody, TableRow, and TableCell for custom layouts." }

                Table {
                    striped: true,
                    hoverable: true,
                    TableHeader {
                        TableRow {
                            TableCell { is_header: true, "Algorithm Suite" }
                            TableCell { is_header: true, align: TableAlign::Center, "Post-Quantum Standard" }
                            TableCell { is_header: true, align: TableAlign::Right, "Key Size" }
                        }
                    }
                    TableBody {
                        TableRow {
                            TableCell { "Kyber-768" }
                            TableCell { align: TableAlign::Center,
                                Badge { variant: BadgeVariant::Success, label: "NIST Round 4".to_string() }
                            }
                            TableCell { align: TableAlign::Right, "1,184 bytes" }
                        }
                        TableRow {
                            TableCell { "Dilithium-3" }
                            TableCell { align: TableAlign::Center,
                                Badge { variant: BadgeVariant::Success, label: "NIST Round 4".to_string() }
                            }
                            TableCell { align: TableAlign::Right, "4,000 bytes" }
                        }
                        TableRow {
                            TableCell { "Falcon-512" }
                            TableCell { align: TableAlign::Center,
                                Badge { variant: BadgeVariant::Warning, label: "NIST FIPS".to_string() }
                            }
                            TableCell { align: TableAlign::Right, "897 bytes" }
                        }
                    }
                }
            }
        }
    }
}