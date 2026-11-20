use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn SpoilerPage() -> Element {
    let mut selected_height = use_signal(|| 100u32);
    let mut controlled_expanded = use_signal(|| false);

    let props = vec![
        PropRow {
            name: "max_height",
            r#type: "u32",
            default: "120",
            description: "Maximum visible height in pixels when content is collapsed",
        },
        PropRow {
            name: "show_label",
            r#type: "Option<String>",
            default: "None (locale.show_more)",
            description: "Toggle button label displayed when content is collapsed",
        },
        PropRow {
            name: "hide_label",
            r#type: "Option<String>",
            default: "None (locale.show_less)",
            description: "Toggle button label displayed when content is fully expanded",
        },
        PropRow {
            name: "expanded",
            r#type: "Option<Signal<bool>>",
            default: "None",
            description: "Optional external signal for bidirectional reactive expansion state",
        },
        PropRow {
            name: "default_expanded",
            r#type: "bool",
            default: "false",
            description: "Initial expanded state when not externally controlled",
        },
        PropRow {
            name: "on_toggle",
            r#type: "Option<EventHandler<bool>>",
            default: "None",
            description: "Callback invoked whenever the content expands or collapses",
        },
        PropRow {
            name: "class",
            r#type: "String",
            default: "\"\"",
            description: "Additional CSS classes or BEM modifiers applied to the root container",
        },
    ];

    let code_snippet = r#"let mut is_expanded = use_signal(|| false);

Spoiler {
    max_height: 120,
    show_label: "Expand documentation".to_string(),
    hide_label: "Collapse documentation".to_string(),
    expanded: Some(is_expanded),

    div { class: "space-y-3 text-sm text-zinc-300 leading-relaxed",
        p { "Shadow Design integrates an optical containment system with a progressive surface fade gradient." }
        p { "The mesh network topology spans distributed layers using Kademlia DHT routing..." }
        p { "All nodes exchange encrypted heartbeats and dynamically update routing tables." }
        p { "Automatic Reed-Solomon error correction guarantees decentralized quorum persistence." }
    }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Spoiler" }
                Text { dimmed: true, size: TextSize::Sm, "Expandable container with a bottom fade gradient computed from dark surface tokens and a smooth toggle control." }
            }

            FeatureBanner { feature_name: "spoiler" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-6 rounded-xl sd-surface border border-white/[0.08] shadow-xl space-y-6",
                        // Interactive toolbar
                        div { class: "flex flex-wrap items-center justify-between gap-4 pb-4 border-b border-white/[0.06]",
                            div { class: "flex items-center gap-3",
                                span { class: "text-xs font-mono text-zinc-400 uppercase", "Max Height:" }
                                div { class: "flex items-center gap-1.5",
                                    button {
                                        r#type: "button",
                                        class: format!(
                                            "px-2.5 py-1 text-xs rounded-md border transition-all {}",
                                            if selected_height() == 60 { "bg-white/[0.08] sd-text-accent-bright sd-border-accent shadow-sm" } else { "bg-white/[0.03] text-zinc-400 border-white/[0.06] hover:text-white" }
                                        ),
                                        onclick: move |_| selected_height.set(60),
                                        "60px"
                                    }
                                    button {
                                        r#type: "button",
                                        class: format!(
                                            "px-2.5 py-1 text-xs rounded-md border transition-all {}",
                                            if selected_height() == 100 { "bg-white/[0.08] sd-text-accent-bright sd-border-accent shadow-sm" } else { "bg-white/[0.03] text-zinc-400 border-white/[0.06] hover:text-white" }
                                        ),
                                        onclick: move |_| selected_height.set(100),
                                        "100px"
                                    }
                                    button {
                                        r#type: "button",
                                        class: format!(
                                            "px-2.5 py-1 text-xs rounded-md border transition-all {}",
                                            if selected_height() == 160 { "bg-white/[0.08] sd-text-accent-bright sd-border-accent shadow-sm" } else { "bg-white/[0.03] text-zinc-400 border-white/[0.06] hover:text-white" }
                                        ),
                                        onclick: move |_| selected_height.set(160),
                                        "160px"
                                    }
                                }
                            }

                            div { class: "flex items-center gap-2",
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Secondary,
                                    onclick: move |_| controlled_expanded.toggle(),
                                    if controlled_expanded() { "Control: Collapse" } else { "Control: Expand" }
                                }
                            }
                        }

                        // Demo Spoiler
                        div { class: "p-4 rounded-lg bg-black/40 border border-white/[0.06]",
                            Spoiler {
                                max_height: selected_height(),
                                show_label: "Show full documentation".to_string(),
                                hide_label: "Hide details".to_string(),
                                expanded: Some(controlled_expanded),

                                div { class: "space-y-3 text-sm text-zinc-300 leading-relaxed font-sans",
                                    p {
                                        strong { class: "text-white font-semibold", "Gossip Protocol & Mesh Synchronization" }
                                    }
                                    p {
                                        "Every node in the Shadowfenix network maintains a logical version vector and state-based CRDT cryptographic diffs. When a new peer enters Bluetooth LE or Wi-Fi Direct range, a TLS 1.3 handshake is initiated with self-signed certificates generated on Ed25519 elliptic curves."
                                    }
                                    p {
                                        "Data packets are split into deterministic 64 KB chunks and encoded with Reed-Solomon erasure coding (8+4 parity shards) to withstand the sudden loss of up to four simultaneous nodes without read throughput degradation."
                                    }
                                    p {
                                        "Local hardware telemetry records clock frequency, core temperatures, bus latency, and backup battery charge state, emitting zstd-compressed heartbeats every 5,000 milliseconds."
                                    }
                                    p {
                                        "In the event of a network partition (split-brain), subgroups continue operating in degraded-local mode, queuing transactions into ChaCha20-Poly1305 encrypted SQLite ring buffers ready for automatic reconciliation upon link recovery."
                                    }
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