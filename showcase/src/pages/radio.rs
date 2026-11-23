use shadow_icons::*;
use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn RadioPage() -> Element {
    let plan = use_signal(|| "pro".to_string());
    let storage_type = use_signal(|| "nvme".to_string());
    let mut orientation = use_signal(|| RadioOrientation::Vertical);
    let is_disabled = use_signal(|| false);
    let has_error = use_signal(|| false);

    let props = vec![
        PropRow {
            name: "value",
            r#type: "Signal<String>",
            default: "-",
            description: "Bidirectional reactive signal bound to the selected radio option value",
        },
        PropRow {
            name: "orientation",
            r#type: "RadioOrientation",
            default: "RadioOrientation::Vertical",
            description: "Layout arrangement of radio items in the group: Vertical or Horizontal",
        },
        PropRow {
            name: "name",
            r#type: "Option<String>",
            default: "None",
            description: "Unique group name for native HTML accessibility of radio fields",
        },
        PropRow {
            name: "label",
            r#type: "Option<String>",
            default: "None",
            description: "Descriptive label for the group or individual radio button",
        },
        PropRow {
            name: "description",
            r#type: "Option<String>",
            default: "None",
            description: "Secondary supporting text clarifying option function",
        },
        PropRow {
            name: "disabled",
            r#type: "bool",
            default: "false",
            description: "Disables interaction on the group or individual radio item",
        },
    ];

    let code_snippet = r#"let mut selected = use_signal(|| "pro".to_string());

// Standard RadioGroup
RadioGroup {
    value: selected,
    label: Some("Select plan".to_string()),
    orientation: RadioOrientation::Vertical,
    Radio {
        value: "free".to_string(),
        label: Some("Community Free".to_string()),
        description: Some("For open source projects".to_string()),
    }
    Radio {
        value: "pro".to_string(),
        label: Some("Pro Developer".to_string()),
        description: Some("Unlimited advanced features".to_string()),
    }
}

// Rich RadioCard Group
RadioGroup {
    value: selected,
    orientation: RadioOrientation::Horizontal,
    RadioCard {
        value: "cloud".to_string(),
        title: Some("Cloud Managed".to_string()),
        description: Some("Distributed serverless cluster".to_string()),
        icon: Some(IconKind::Server),
        badge: Some("Popular".to_string()),
    }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Radio, RadioGroup & RadioCard" }
                Text { dimmed: true, size: TextSize::Sm, "Mutually exclusive single-choice selection with horizontal or vertical layout support and rich RadioCard variant with icons and active theme micro-glow." }
            }

            FeatureBanner { feature_name: "radio" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-start",
                        div { class: "p-6 rounded-xl sd-surface border border-white/[0.08] flex flex-col gap-6 shadow-inner",
                            RadioGroup {
                                value: plan,
                                label: Some("License Level".to_string()),
                                orientation: orientation(),
                                disabled: is_disabled(),
                                error: if has_error() { Some("Select a valid plan".to_string()) } else { None },
                                help_text: Some(format!("Active plan: [{}]", plan())),

                                Radio {
                                    value: "community".to_string(),
                                    label: Some("Community Edition".to_string()),
                                    description: Some("Access to base tools and forum support".to_string()),
                                }
                                Radio {
                                    value: "pro".to_string(),
                                    label: Some("Pro Enterprise".to_string()),
                                    description: Some("High-availability cluster and PQ encryption".to_string()),
                                }
                                Radio {
                                    value: "unlimited".to_string(),
                                    label: Some("Shadowfenix Core".to_string()),
                                    description: Some("Complete distributed mesh infrastructure".to_string()),
                                }
                            }

                            div { class: "pt-4 border-t border-white/[0.06] flex flex-col gap-3",
                                span { class: "text-xs font-semibold text-zinc-300 uppercase tracking-wider font-mono",
                                    "Storage Architecture (RadioCard)"
                                }
                                RadioGroup {
                                    value: storage_type,
                                    orientation: orientation(),
                                    disabled: is_disabled(),

                                    RadioCard {
                                        value: "nvme".to_string(),
                                        title: Some("Ultra NVMe Tier 1".to_string()),
                                        description: Some("1.2M IOPS, sub-millisecond latency".to_string()),
                                        icon: Some(IconKind::Server),
                                        badge: Some("Recommended".to_string()),
                                    }
                                    RadioCard {
                                        value: "distributed".to_string(),
                                        title: Some("Mesh Distributed P2P".to_string()),
                                        description: Some("Decentralized redundant sharding".to_string()),
                                        icon: Some(IconKind::Layers),
                                        badge: Some("Zero-Knowledge".to_string()),
                                    }
                                }
                            }
                        }

                        div { class: "space-y-4 text-xs font-mono",
                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Group Orientation:" }
                                div { class: "flex gap-2",
                                    button {
                                        r#type: "button",
                                        class: if orientation() == RadioOrientation::Vertical {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| orientation.set(RadioOrientation::Vertical),
                                        "Vertical"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if orientation() == RadioOrientation::Horizontal {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| orientation.set(RadioOrientation::Horizontal),
                                        "Horizontal"
                                    }
                                }
                            }

                            div { class: "pt-2 flex flex-col gap-2 border-t border-white/[0.06]",
                                Checkbox {
                                    checked: is_disabled,
                                    label: "Disabled".to_string(),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: has_error,
                                    label: "Error State".to_string(),
                                    size: CheckboxSize::Sm,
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
