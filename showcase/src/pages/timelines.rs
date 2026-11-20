use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn TimelinesPage() -> Element {
    let mut align = use_signal(|| TimelineAlign::Left);
    let mut line_variant = use_signal(|| TimelineLineVariant::Solid);
    let mut bullet_size = use_signal(|| 24u32);

    let props = vec![
        PropRow {
            name: "active",
            r#type: "usize",
            default: "0",
            description: "Index of the currently active milestone in the timeline",
        },
        PropRow {
            name: "align",
            r#type: "TimelineAlign",
            default: "TimelineAlign::Left",
            description: "Line and content alignment: Left or Right",
        },
        PropRow {
            name: "bullet_size",
            r#type: "u32",
            default: "24",
            description: "Diameter in pixels of the circular marker bullet",
        },
        PropRow {
            name: "line_width",
            r#type: "u32",
            default: "2",
            description: "Stroke width in pixels of the connecting line",
        },
        PropRow {
            name: "line_variant",
            r#type: "TimelineLineVariant",
            default: "TimelineLineVariant::Solid",
            description: "Connector line style: Solid or Dashed",
        },
        PropRow {
            name: "state",
            r#type: "Option<TimelineBulletState>",
            default: "None (Default)",
            description: "State of an individual item: Default, Active, Completed, Pending, or Error",
        },
        PropRow {
            name: "bullet",
            r#type: "Option<Element>",
            default: "None",
            description: "Custom icon rendered at the center of the bullet",
        },
        PropRow {
            name: "title",
            r#type: "Option<String>",
            default: "None",
            description: "Primary title or heading for the timeline event",
        },
        PropRow {
            name: "time",
            r#type: "Option<String>",
            default: "None",
            description: "Date, timestamp, or badge positioned to the right",
        },
    ];

    let code_snippet = r#"Timeline {
    align: TimelineAlign::Left,
    line_variant: TimelineLineVariant::Solid,
    TimelineItem {
        title: Some("Mesh Node Initialization".to_string()),
        time: Some("14:32:01".to_string()),
        state: Some(TimelineBulletState::Completed),
        bullet: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::CheckCircle), class: "w-3.5 h-3.5" } },
        "TLS 1.3 handshake completed with the gateway peer."
    }
    TimelineItem {
        title: Some("Snapshot Synchronization".to_string()),
        time: Some("In progress".to_string()),
        state: Some(TimelineBulletState::Active),
        bullet: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Radio), class: "w-3.5 h-3.5 sd-text-accent animate-pulse" } },
        "Cryptographic verification of blocks in volatile memory."
    }
    TimelineItem {
        title: Some("Secret Channel Activation".to_string()),
        time: Some("Pending".to_string()),
        state: Some(TimelineBulletState::Pending),
        "Waiting for decentralized quorum consensus."
    }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Timeline & Event History" }
                Text { dimmed: true, size: TextSize::Sm, "Chronological tracking of states and events with solid or dashed connectors, progress states, and contextual icons." }
            }

            FeatureBanner { feature_name: "timeline" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-start",
                        // Live Preview
                        div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] min-h-[380px] shadow-inner flex flex-col justify-center",
                            Timeline {
                                align: align(),
                                line_variant: line_variant(),
                                bullet_size: bullet_size(),
                                TimelineItem {
                                    title: Some("Master Node Connected".to_string()),
                                    time: Some("10:45:00".to_string()),
                                    state: Some(TimelineBulletState::Completed),
                                    bullet: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::CheckCircle), class: "w-3.5 h-3.5" } },
                                    "Cryptographic cluster initialized and session keys generated."
                                }
                                TimelineItem {
                                    title: Some("P2P Peer Handshake".to_string()),
                                    time: Some("10:45:12".to_string()),
                                    state: Some(TimelineBulletState::Completed),
                                    bullet: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Lock), class: "w-3.5 h-3.5" } },
                                    "Mutual authentication with 8 neighboring nodes via Ed25519."
                                }
                                TimelineItem {
                                    title: Some("Ledger Synchronization".to_string()),
                                    time: Some("In progress".to_string()),
                                    state: Some(TimelineBulletState::Active),
                                    bullet: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Radio), class: "w-3.5 h-3.5 animate-pulse" } },
                                    "Downloading missing blocks from the decentralized network quorum."
                                }
                                TimelineItem {
                                    title: Some("Snapshot Integrity Check".to_string()),
                                    time: Some("Queued".to_string()),
                                    state: Some(TimelineBulletState::Pending),
                                    "SHA-256 checksum computation and consistency verification."
                                }
                                TimelineItem {
                                    title: Some("Anonymous Channel Compromised".to_string()),
                                    time: Some("Flagged".to_string()),
                                    state: Some(TimelineBulletState::Error),
                                    bullet: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::AlertTriangle), class: "w-3.5 h-3.5 text-rose-400" } },
                                    "Signature mismatch detected on relay #07: immediate isolation triggered."
                                }
                            }
                        }

                        // Controls
                        div { class: "p-6 rounded-xl bg-zinc-950/60 border border-white/[0.08] space-y-5 text-sm",
                            div { class: "font-semibold text-zinc-200 border-b border-white/[0.06] pb-2", "Live Configuration" }

                            // Align
                            div { class: "space-y-1.5",
                                label { class: "text-xs font-mono text-zinc-400", "Alignment" }
                                div { class: "flex gap-2",
                                    button {
                                        class: format!("px-3 py-1 rounded text-xs border transition-colors {}",
                                            if align() == TimelineAlign::Left { "bg-white/[0.08] sd-border-accent sd-text-accent-bright font-semibold" } else { "bg-zinc-900 border-zinc-800 text-zinc-400" }),
                                        onclick: move |_| align.set(TimelineAlign::Left),
                                        "Left (Default)"
                                    }
                                    button {
                                        class: format!("px-3 py-1 rounded text-xs border transition-colors {}",
                                            if align() == TimelineAlign::Right { "bg-white/[0.08] sd-border-accent sd-text-accent-bright font-semibold" } else { "bg-zinc-900 border-zinc-800 text-zinc-400" }),
                                        onclick: move |_| align.set(TimelineAlign::Right),
                                        "Right"
                                    }
                                }
                            }

                            // Line Variant
                            div { class: "space-y-1.5",
                                label { class: "text-xs font-mono text-zinc-400", "Line Style" }
                                div { class: "flex gap-2",
                                    button {
                                        class: format!("px-3 py-1 rounded text-xs border transition-colors {}",
                                            if line_variant() == TimelineLineVariant::Solid { "bg-white/[0.08] sd-border-accent sd-text-accent-bright font-semibold" } else { "bg-zinc-900 border-zinc-800 text-zinc-400" }),
                                        onclick: move |_| line_variant.set(TimelineLineVariant::Solid),
                                        "Solid"
                                    }
                                    button {
                                        class: format!("px-3 py-1 rounded text-xs border transition-colors {}",
                                            if line_variant() == TimelineLineVariant::Dashed { "bg-white/[0.08] sd-border-accent sd-text-accent-bright font-semibold" } else { "bg-zinc-900 border-zinc-800 text-zinc-400" }),
                                        onclick: move |_| line_variant.set(TimelineLineVariant::Dashed),
                                        "Dashed"
                                    }
                                }
                            }

                            // Bullet Size
                            div { class: "space-y-1.5",
                                label { class: "text-xs font-mono text-zinc-400", "Bullet Size: {bullet_size}px" }
                                div { class: "flex gap-2",
                                    for sz in [20u32, 24u32, 28u32, 32u32] {
                                        button {
                                            class: format!("px-3 py-1 rounded text-xs border transition-colors {}",
                                                if bullet_size() == sz { "bg-white/[0.08] sd-border-accent sd-text-accent-bright font-semibold" } else { "bg-zinc-900 border-zinc-800 text-zinc-400" }),
                                            onclick: move |_| bullet_size.set(sz),
                                            "{sz}px"
                                        }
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