use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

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

    let props = vec![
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
            description: "Marker style: Disc, Circle, Square, Decimal, LowerAlpha, UpperAlpha, None, Custom",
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

    let code_snippet = r#"List {
    list_type: ListType::Unordered,
    marker: Some(ListMarker::Custom),
    spacing: ListSpacing::Sm,
    size: ListSize::Md,
    icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::CheckCircle), class: "w-4 h-4 sd-text-accent" } },
    ListItem { "Post-quantum end-to-end encryption" }
    ListItem { "Zero-trust P2P mesh routing protocol" }
    ListItem { "Decentralized node synchronization" }
}"#
    .to_string();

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
                                        RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::CheckCircle), class: "w-4 h-4 sd-text-accent" }
                                    })
                                } else {
                                    None
                                },
                                ListItem { "Distributed Zero-Trust architecture" }
                                ListItem { "Cryptographic verification of Ed25519 signatures" }
                                ListItem { "Low-latency dynamic mesh routing" }
                                ListItem { "Temporary P2P channels with zero-residual erasure" }
                            }
                        }

                        // Controls Panel
                        div { class: "p-6 rounded-xl bg-zinc-950/60 border border-white/[0.08] space-y-5 text-sm",
                            div { class: "font-semibold text-zinc-200 border-b border-white/[0.06] pb-2", "Live Configuration" }

                            // List Type
                            div { class: "space-y-1.5",
                                label { class: "text-xs font-mono text-zinc-400", "List Type" }
                                div { class: "flex gap-2",
                                    button {
                                        class: format!("px-3 py-1 rounded text-xs border transition-colors {}",
                                            if list_type() == ListType::Unordered { "bg-white/[0.08] sd-border-accent sd-text-accent-bright font-semibold" } else { "bg-zinc-900 border-zinc-800 text-zinc-400" }),
                                        onclick: move |_| {
                                            list_type.set(ListType::Unordered);
                                            marker.set(ListMarker::Disc);
                                        },
                                        "Unordered (ul)"
                                    }
                                    button {
                                        class: format!("px-3 py-1 rounded text-xs border transition-colors {}",
                                            if list_type() == ListType::Ordered { "bg-white/[0.08] sd-border-accent sd-text-accent-bright font-semibold" } else { "bg-zinc-900 border-zinc-800 text-zinc-400" }),
                                        onclick: move |_| {
                                            list_type.set(ListType::Ordered);
                                            marker.set(ListMarker::Decimal);
                                        },
                                        "Ordered (ol)"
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
                                            class: format!("px-2 py-1 rounded text-xs border transition-colors {}",
                                                if marker() == m { "bg-white/[0.08] sd-border-accent sd-text-accent-bright font-semibold" } else { "bg-zinc-900 border-zinc-800 text-zinc-400" }),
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
                                            class: format!("px-2.5 py-1 rounded text-xs border transition-colors {}",
                                                if spacing() == sp { "bg-white/[0.08] sd-border-accent sd-text-accent-bright font-semibold" } else { "bg-zinc-900 border-zinc-800 text-zinc-400" }),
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
                                            class: format!("px-2.5 py-1 rounded text-xs border transition-colors {}",
                                                if size() == sz { "bg-white/[0.08] sd-border-accent sd-text-accent-bright font-semibold" } else { "bg-zinc-900 border-zinc-800 text-zinc-400" }),
                                            onclick: move |_| size.set(sz),
                                            "{lbl}"
                                        }
                                    }
                                }
                            }

                            // Orientation & Center
                            div { class: "flex gap-4 pt-2 border-t border-white/[0.06]",
                                Checkbox {
                                    checked: is_horizontal,
                                    label: "Horizontal".to_string(),
                                    size: CheckboxSize::Sm,
                                }

                                Checkbox {
                                    checked: center,
                                    label: "Center Align".to_string(),
                                    size: CheckboxSize::Sm,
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
                code: code_snippet,
                props: props,
            }

            // Nested Sub-lists & Use Cases Section
            div { class: "space-y-4 pt-4 border-t border-white/[0.06]",
                Heading { order: HeadingOrder::H3, "Nested Sub-lists & Use Cases" }
                Text { dimmed: true, size: TextSize::Sm, "Lists support automatic nesting with native indentation." }

                div { class: "grid grid-cols-1 md:grid-cols-2 gap-6",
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
                                    ListItem { "Peer Alpha (Channel 12)" }
                                    ListItem { "Peer Beta (Channel 14)" }
                                    ListItem {
                                        "IoT Sub-cluster"
                                        List {
                                            list_type: ListType::Unordered,
                                            marker: Some(ListMarker::Square),
                                            ListItem { "Mesh Sensor #1" }
                                            ListItem { "Mesh Sensor #2" }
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
                            ListItem {
                                icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::CheckCircle), class: "w-4 h-4 text-emerald-400" } },
                                "Connection established successfully (TLS 1.3)"
                            }
                            ListItem {
                                icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::AlertTriangle), class: "w-4 h-4 text-amber-400" } },
                                "Detected latency exceeding 45ms"
                            }
                            ListItem {
                                icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Flame), class: "w-4 h-4 text-rose-400" } },
                                "Node flagged for thermal overload"
                            }
                            ListItem {
                                icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Shield), class: "w-4 h-4 text-cyan-400" } },
                                "Biometric signature validated by ShadowID"
                            }
                        }
                    }
                }
            }
        }
    }
}