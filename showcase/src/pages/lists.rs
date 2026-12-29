use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

use crate::components::demo::VariantGrid;
use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

fn option_btn_class(active: bool, pad_x: &'static str) -> String {
    let state = if active {
        "bg-white/[0.08] sd-border-accent sd-text-accent-bright font-semibold"
    } else {
        "bg-zinc-900 border-zinc-800 text-zinc-400"
    };
    format!("{pad_x} py-1 rounded text-xs border transition-colors {state}")
}

#[component]
pub fn ListsPage() -> Element {
    let mut list_type = use_signal(|| ListType::Unordered);
    let mut marker = use_signal(|| ListMarker::Disc);
    let mut spacing = use_signal(|| ListSpacing::Sm);
    let mut size = use_signal(|| ListSize::Md);
    let mut orientation = use_signal(|| ListOrientation::Vertical);
    let is_horizontal = use_signal(|| false);
    let center = use_signal(|| false);
    let use_custom_icons = use_signal(|| false);

    use_effect(move || {
        if is_horizontal() {
            orientation.set(ListOrientation::Horizontal);
        } else {
            orientation.set(ListOrientation::Vertical);
        }
    });

    let props: &'static [PropRow] = &[
        PropRow {
            name: "list_type",
            r#type: "ListType",
            default: "ListType::Unordered",
            description: "List type: Unordered (<ul>) or Ordered (<ol>)",
        },
        PropRow {
            name: "marker",
            r#type: "Option<ListMarker>",
            default: "None (Disc for <ul>, Decimal for <ol>)",
            description:
                "Marker style: Disc, Circle, Square, Decimal, LowerAlpha, UpperAlpha, None, Custom",
        },
        PropRow {
            name: "spacing",
            r#type: "ListSpacing",
            default: "ListSpacing::Sm",
            description: "Vertical/horizontal item spacing: Xs, Sm, Md, Lg, Xl",
        },
        PropRow {
            name: "size",
            r#type: "ListSize",
            default: "ListSize::Md",
            description: "Typography and icon scale: Xs, Sm, Md, Lg, Xl",
        },
        PropRow {
            name: "orientation",
            r#type: "ListOrientation",
            default: "ListOrientation::Vertical",
            description: "Item orientation: Vertical or Horizontal",
        },
        PropRow {
            name: "center",
            r#type: "bool",
            default: "false",
            description: "Vertically center icons and markers relative to text",
        },
        PropRow {
            name: "icon",
            r#type: "Option<Element>",
            default: "None",
            description: "Global icon inherited by all ListItems (when marker = Custom)",
        },
        PropRow {
            name: "with_padding",
            r#type: "Option<bool>",
            default: "None (true by default, false for Custom/Horizontal)",
            description: "Controls standard left indentation of the list",
        },
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "List & ListItem" }
                Text { dimmed: true, size: TextSize::Sm, "Ordered, unordered, and custom icon lists with flexible spacing and nested sub-list support." }
            }

            FeatureBanner { feature_name: "list" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-start",
                        // Live Preview Panel
                        div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] min-h-[300px] shadow-inner flex flex-col justify-center",
                            List {
                                list_type: list_type(),
                                marker: Some(marker()),
                                spacing: spacing(),
                                size: size(),
                                orientation: orientation(),
                                center: center(),
                                icon: if use_custom_icons() {
                                    Some(rsx! {
                                        CheckCircleIcon { class: "w-4 h-4 sd-text-accent" }
                                    })
                                } else {
                                    None
                                },
                                for item in [
                                    "Distributed Zero-Trust architecture",
                                    "Cryptographic verification of Ed25519 signatures",
                                    "Low-latency dynamic mesh routing",
                                    "Temporary P2P channels with zero-residual erasure",
                                ] {
                                    ListItem { "{item}" }
                                }
                            }
                        }

                        // Controls Panel
                        div { class: "p-6 rounded-xl bg-zinc-950/60 border border-white/[0.08] space-y-5 text-sm",
                            div { class: "font-semibold text-zinc-200 border-b border-white/[0.06] pb-2", "Live Configuration" }

                            // List Type
                            div { class: "space-y-1.5",
                                label { class: "text-xs font-mono text-zinc-400", "List Type" }
                                div { class: "flex gap-2",
                                    for (lt, default_marker, lbl) in [
                                        (ListType::Unordered, ListMarker::Disc, "Unordered (ul)"),
                                        (ListType::Ordered, ListMarker::Decimal, "Ordered (ol)"),
                                    ] {
                                        button {
                                            class: option_btn_class(list_type() == lt, "px-3"),
                                            onclick: move |_| {
                                                list_type.set(lt);
                                                marker.set(default_marker);
                                            },
                                            "{lbl}"
                                        }
                                    }
                                }
                            }

                            // Marker Type
                            div { class: "space-y-1.5",
                                label { class: "text-xs font-mono text-zinc-400", "Marker Style" }
                                div { class: "grid grid-cols-3 gap-1.5",
                                    for (m, lbl) in [
                                        (ListMarker::Disc, "Disc"),
                                        (ListMarker::Circle, "Circle"),
                                        (ListMarker::Square, "Square"),
                                        (ListMarker::Decimal, "Decimal"),
                                        (ListMarker::LowerAlpha, "Lower Alpha"),
                                        (ListMarker::LowerRoman, "Lower Roman"),
                                        (ListMarker::None, "None"),
                                        (ListMarker::Custom, "Custom"),
                                    ] {
                                        button {
                                            class: option_btn_class(marker() == m, "px-2"),
                                            onclick: move |_| marker.set(m),
                                            "{lbl}"
                                        }
                                    }
                                }
                            }

                            // Spacing
                            div { class: "space-y-1.5",
                                label { class: "text-xs font-mono text-zinc-400", "Spacing" }
                                div { class: "flex gap-2",
                                    for (sp, lbl) in [(ListSpacing::Xs, "Xs"), (ListSpacing::Sm, "Sm"), (ListSpacing::Md, "Md"), (ListSpacing::Lg, "Lg"), (ListSpacing::Xl, "Xl")] {
                                        button {
                                            class: option_btn_class(spacing() == sp, "px-2.5"),
                                            onclick: move |_| spacing.set(sp),
                                            "{lbl}"
                                        }
                                    }
                                }
                            }

                            // Size
                            div { class: "space-y-1.5",
                                label { class: "text-xs font-mono text-zinc-400", "Text Size" }
                                div { class: "flex gap-2",
                                    for (sz, lbl) in [(ListSize::Xs, "Xs"), (ListSize::Sm, "Sm"), (ListSize::Md, "Md"), (ListSize::Lg, "Lg"), (ListSize::Xl, "Xl")] {
                                        button {
                                            class: option_btn_class(size() == sz, "px-2.5"),
                                            onclick: move |_| size.set(sz),
                                            "{lbl}"
                                        }
                                    }
                                }
                            }

                            // Orientation & Center
                            div { class: "flex gap-4 pt-2 border-t border-white/[0.06]",
                                for (sig, lbl) in [(is_horizontal, "Horizontal"), (center, "Center Align")] {
                                    Checkbox {
                                        checked: sig,
                                        label: lbl.to_string(),
                                        size: CheckboxSize::Sm,
                                    }
                                }

                                Checkbox {
                                    checked: use_custom_icons,
                                    label: "Custom SVG Icons".to_string(),
                                    size: CheckboxSize::Sm,
                                    on_change: move |c| {
                                        if c {
                                            marker.set(ListMarker::Custom);
                                        }
                                    },
                                }
                            }
                        }
                    }
                },
                snippet: "lists_1.rs",
                props: props,
            }

            // Nested Sub-lists & Use Cases Section
            div { class: "space-y-4 pt-4 border-t border-white/[0.06]",
                Heading { order: HeadingOrder::H3, "Nested Sub-lists & Use Cases" }
                Text { dimmed: true, size: TextSize::Sm, "Lists support automatic nesting with native indentation." }

                VariantGrid { class: "grid grid-cols-1 md:grid-cols-2 gap-6",
                    // Sub-list example
                    div { class: "p-6 rounded-xl sd-surface border border-white/[0.08] space-y-3",
                        div { class: "text-xs font-semibold sd-text-accent font-mono uppercase tracking-wider", "Tree Hierarchy" }
                        List {
                            list_type: ListType::Unordered,
                            marker: Some(ListMarker::Disc),
                            ListItem { "Network Coordinator Node" }
                            ListItem {
                                "Peripheral Mesh Nodes"
                                List {
                                    list_type: ListType::Unordered,
                                    marker: Some(ListMarker::Circle),
                                    for peer in ["Peer Alpha (Channel 12)", "Peer Beta (Channel 14)"] {
                                        ListItem { "{peer}" }
                                    }
                                    ListItem {
                                        "IoT Sub-cluster"
                                        List {
                                            list_type: ListType::Unordered,
                                            marker: Some(ListMarker::Square),
                                            for sensor in ["Mesh Sensor #1", "Mesh Sensor #2"] {
                                                ListItem { "{sensor}" }
                                            }
                                        }
                                    }
                                }
                            }
                            ListItem { "Encrypted Relay Gateway" }
                        }
                    }

                    // Individual Custom Item Icons
                    div { class: "p-6 rounded-xl sd-surface border border-white/[0.08] space-y-3",
                        div { class: "text-xs font-semibold sd-text-accent font-mono uppercase tracking-wider", "Individual Item Icons" }
                        List {
                            spacing: ListSpacing::Md,
                            for (kind, color_cls, text) in [
                                (IconKind::CheckCircle, "text-emerald-400", "Connection established successfully (TLS 1.3)"),
                                (IconKind::AlertTriangle, "text-amber-400", "Detected latency exceeding 45ms"),
                                (IconKind::Flame, "text-rose-400", "Node flagged for thermal overload"),
                                (IconKind::Shield, "text-cyan-400", "Biometric signature validated by ShadowID"),
                            ] {
                                ListItem {
                                    icon: rsx! { Icon { kind, class: "w-4 h-4 {color_cls}" } },
                                    "{text}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
