use shadow_icons::*;
use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn AccordionPage() -> Element {
    let mut variant = use_signal(|| AccordionVariant::Separated);
    let is_multiple = use_signal(|| false);
    let mut collapsible_open = use_signal(|| true);

    let props = vec![
        PropRow {
            name: "multiple",
            r#type: "bool",
            default: "false",
            description: "Allows expanding multiple panels simultaneously",
        },
        PropRow {
            name: "variant",
            r#type: "AccordionVariant",
            default: "Default",
            description: "Visual style: Default (divider lines), Contained (unified panel), Separated (detached cards)",
        },
        PropRow {
            name: "value",
            r#type: "Option<Signal<Vec<String>>>",
            default: "None",
            description: "External signal for bidirectional reactive control of open items",
        },
        PropRow {
            name: "default_value",
            r#type: "Option<Vec<String>>",
            default: "None",
            description: "Initially open item values in uncontrolled mode",
        },
        PropRow {
            name: "AccordionItem.value",
            r#type: "String",
            default: "-",
            description: "Unique panel identifier used to associate state and events",
        },
        PropRow {
            name: "AccordionItem.disabled",
            r#type: "bool",
            default: "false",
            description: "Disables interaction on the panel while keeping it visible",
        },
        PropRow {
            name: "AccordionControl.icon",
            r#type: "Option<IconKind>",
            default: "None",
            description: "Native SVG icon rendered before the header text",
        },
        PropRow {
            name: "Collapsible.open",
            r#type: "Option<Signal<bool>>",
            default: "None",
            description: "Optional signal to smoothly collapse and expand any arbitrary element (uncontrolled if omitted)",
        },
    ];

    let code_snippet = r#"// Accordion supporting multiple expansion and separated styles
Accordion {
    multiple: true,
    variant: AccordionVariant::Separated,
    default_value: vec!["mesh-routing".into()],

    AccordionItem { value: "mesh-routing".into(),
        AccordionControl { icon: Some(IconKind::Radio), "Mesh & P2P Routing" }
        AccordionPanel {
            p { "Encrypted peer-to-peer topology management with Noise key exchange." }
        }
    }

    AccordionItem { value: "security".into(),
        AccordionControl { icon: Some(IconKind::Eye), "Cryptographic Security" }
        AccordionPanel {
            p { "Tamper-proof Ed25519 and ChaCha20-Poly1305 algorithms." }
        }
    }

    AccordionItem { value: "backup".into(), disabled: true,
        AccordionControl { icon: Some(IconKind::Terminal), "Cluster Snapshot (Disabled)" }
        AccordionPanel {
            p { "Module not active on the current node." }
        }
    }
}

// Standalone Collapsible primitive
Collapsible { open: is_open,
    p { "Fluid independent collapsible content..." }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Accordion & Collapsible" }
                Text { dimmed: true, size: TextSize::Sm, "WAI-ARIA compliant expandable accordion panels with smooth optical animations, chevron rotation, and three surface variants." }
            }

            FeatureBanner { feature_name: "accordion" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-6 rounded-xl sd-surface border border-white/[0.08] shadow-xl space-y-6",
                        // Interactive playground toolbar
                        div { class: "flex flex-wrap items-center justify-between gap-4 pb-4 border-b border-white/[0.06]",
                            div { class: "flex items-center gap-3",
                                span { class: "text-xs font-mono text-zinc-400 uppercase", "Variant:" }
                                div { class: "flex items-center gap-1.5",
                                    button {
                                        r#type: "button",
                                        class: format!(
                                            "px-2.5 py-1 text-xs rounded-md border transition-all {}",
                                            if variant() == AccordionVariant::Separated { "bg-white/[0.08] sd-text-accent-bright sd-border-accent shadow-sm" } else { "bg-white/[0.03] text-zinc-400 border-white/[0.06] hover:text-white" }
                                        ),
                                        onclick: move |_| variant.set(AccordionVariant::Separated),
                                        "Separated"
                                    }
                                    button {
                                        r#type: "button",
                                        class: format!(
                                            "px-2.5 py-1 text-xs rounded-md border transition-all {}",
                                            if variant() == AccordionVariant::Contained { "bg-white/[0.08] sd-text-accent-bright sd-border-accent shadow-sm" } else { "bg-white/[0.03] text-zinc-400 border-white/[0.06] hover:text-white" }
                                        ),
                                        onclick: move |_| variant.set(AccordionVariant::Contained),
                                        "Contained"
                                    }
                                    button {
                                        r#type: "button",
                                        class: format!(
                                            "px-2.5 py-1 text-xs rounded-md border transition-all {}",
                                            if variant() == AccordionVariant::Default { "bg-white/[0.08] sd-text-accent-bright sd-border-accent shadow-sm" } else { "bg-white/[0.03] text-zinc-400 border-white/[0.06] hover:text-white" }
                                        ),
                                        onclick: move |_| variant.set(AccordionVariant::Default),
                                        "Default"
                                    }
                                }
                            }

                            div { class: "flex items-center gap-2",
                                Switch {
                                    checked: is_multiple,
                                    label: "Multiple Expansion".to_string(),
                                }
                            }
                        }

                        // Demo accordion
                        Accordion {
                            multiple: is_multiple(),
                            variant: variant(),
                            default_value: vec!["mesh-routing".to_string()],

                            AccordionItem { value: "mesh-routing".to_string(),
                                AccordionControl { icon: Some(IconKind::Radio), "Network Architecture & Mesh Routing" }
                                AccordionPanel {
                                    p { class: "text-zinc-300", "The Shadowfenix network uses a mesh peer-to-peer protocol with distributed Kademlia ring routing and hop-by-hop encryption." }
                                    p { class: "text-xs text-zinc-500 mt-2 font-mono", "Typical latency: < 12ms • Algorithm: Kademlia DHT" }
                                }
                            }

                            AccordionItem { value: "security-keys".to_string(),
                                AccordionControl { icon: Some(IconKind::Eye), "Cryptography & Ed25519 Signatures" }
                                AccordionPanel {
                                    p { class: "text-zinc-300", "Every transaction and message exchanged in the cluster is asymmetrically signed using high-speed Curve25519 keys." }
                                }
                            }

                            AccordionItem { value: "storage-cluster".to_string(),
                                AccordionControl { icon: Some(IconKind::Box), "Distributed Replicated Storage" }
                                AccordionPanel {
                                    p { class: "text-zinc-300", "Decentralized object storage with deterministic sharding and automatic Reed-Solomon error correction." }
                                }
                            }

                            AccordionItem { value: "disabled-node".to_string(), disabled: true,
                                AccordionControl { icon: Some(IconKind::Terminal), "Cluster Telemetry (Offline Node)" }
                                AccordionPanel {
                                    p { class: "text-zinc-400", "This option is unavailable when the node is in isolated mode." }
                                }
                            }
                        }

                        // Standalone Collapsible Section
                        div { class: "pt-6 border-t border-white/[0.06] space-y-3",
                            div { class: "flex items-center justify-between",
                                span { class: "text-sm font-semibold text-white", "Standalone Primitive: Collapsible" }
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Secondary,
                                    onclick: move |_| collapsible_open.toggle(),
                                    if collapsible_open() { "Collapse Panel" } else { "Expand Panel" }
                                }
                            }

                            Collapsible { open: collapsible_open,
                                div { class: "p-4 rounded-lg bg-white/[0.02] border border-white/[0.08] text-sm text-zinc-400 space-y-2",
                                    p { class: "text-zinc-200 font-medium", "Isolated content enclosed in Collapsible" }
                                    p { "This component can be used individually in complex forms, expandable cards, or advanced filters without depending on a parent Accordion." }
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