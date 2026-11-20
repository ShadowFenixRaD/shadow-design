use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn DropdownPage() -> Element {
    let mut is_open = use_signal(|| false);
    let mut is_top_open = use_signal(|| false);
    let mut selected_action = use_signal(|| "No action executed".to_string());

    let props = vec![
        PropRow {
            name: "is_open",
            r#type: "Option<Signal<bool>>",
            default: "None",
            description: "Optional reactive signal governing dropdown visibility (uncontrolled if omitted)",
        },
        PropRow {
            name: "trigger",
            r#type: "Option<Element>",
            default: "None",
            description: "Optional clickable trigger element anchoring the menu (renders a default Menu button if omitted)",
        },
        PropRow {
            name: "placement",
            r#type: "DropdownPlacement",
            default: "DropdownPlacement::BottomRight",
            description: "Anchor direction: BottomRight, BottomLeft, TopRight, TopLeft (ideal near card edges)",
        },
        PropRow {
            name: "glow",
            r#type: "Option<bool>",
            default: "None",
            description: "Perimeter optical glow coordinated with the active theme",
        },
        PropRow {
            name: "DropdownItem",
            r#type: "Component",
            default: "-",
            description: "Single menu item supporting an icon, danger color, and onclick handler",
        },
        PropRow {
            name: "DropdownDivider",
            r#type: "Component",
            default: "-",
            description: "Subtle horizontal divider between menu item groups",
        },
    ];

    let code_snippet = r#"let mut is_open = use_signal(|| false);
let mut is_top_open = use_signal(|| false);

// Standard downward opening
Dropdown {
    is_open: is_open,
    placement: DropdownPlacement::BottomRight,
    trigger: rsx! {
        Button {
            variant: ButtonVariant::Primary,
            right_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::ChevronDown), size: 14 } },
            "Actions Menu"
        }
    },
    DropdownItem {
        icon: Some(IconKind::Terminal),
        onclick: move |_| { is_open.set(false); },
        "Terminal Console"
    }
}

// Open upward (when near bottom of card)
Dropdown {
    is_open: is_top_open,
    placement: DropdownPlacement::TopRight,
    trigger: rsx! {
        Button {
            variant: ButtonVariant::Secondary,
            right_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::ChevronUp), size: 14 } },
            "Top Menu"
        }
    },
    DropdownItem {
        onclick: move |_| { is_top_open.set(false); },
        "Action..."
    }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Dropdown / Popover Component" }
                Text { dimmed: true, size: TextSize::Sm, "Trigger-anchored contextual menus with elevated z-index (z-[1000]), bidirectional opening (Top / Bottom) to stay visible near card bottoms, and automatic click-outside dismiss." }
            }

            FeatureBanner { feature_name: "dropdown" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-6",
                        div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] shadow-inner flex flex-wrap items-center justify-around gap-8 min-h-[300px] overflow-visible relative",
                            // 1. Downward dropdown (Bottom)
                            div { class: "flex flex-col items-center gap-2",
                                span { class: "text-xs text-zinc-400 font-medium", "Downward Opening:" }
                                Dropdown {
                                    is_open: is_open,
                                    placement: DropdownPlacement::BottomRight,
                                    trigger: rsx! {
                                        Button {
                                            variant: ButtonVariant::Primary,
                                            right_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::ChevronDown), size: 14 } },
                                            "Quick Actions (Down)"
                                        }
                                    },
                                    DropdownItem {
                                        icon: Some(IconKind::Terminal),
                                        onclick: move |_| {
                                            selected_action.set("Opened command console".to_string());
                                            is_open.set(false);
                                        },
                                        "Terminal Console"
                                    }
                                    DropdownItem {
                                        icon: Some(IconKind::Sparkles),
                                        onclick: move |_| {
                                            selected_action.set("Started memory optimization".to_string());
                                            is_open.set(false);
                                        },
                                        "Optimize Runtime"
                                    }
                                    DropdownDivider {}
                                    DropdownItem {
                                        icon: Some(IconKind::Settings),
                                        onclick: move |_| {
                                            selected_action.set("Opened account settings".to_string());
                                            is_open.set(false);
                                        },
                                        "Settings"
                                    }
                                    DropdownItem {
                                        icon: Some(IconKind::XCircle),
                                        danger: true,
                                        onclick: move |_| {
                                            selected_action.set("Requested session disconnect".to_string());
                                            is_open.set(false);
                                        },
                                        "Disconnect Account"
                                    }
                                }
                            }

                            // 2. Upward dropdown (Top - anti bottom clipping)
                            div { class: "flex flex-col items-center gap-2",
                                span { class: "text-xs text-zinc-400 font-medium", "Upward Opening (Card Bottom):" }
                                Dropdown {
                                    is_open: is_top_open,
                                    placement: DropdownPlacement::TopRight,
                                    trigger: rsx! {
                                        Button {
                                            variant: ButtonVariant::Secondary,
                                            right_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::ChevronUp), size: 14 } },
                                            "Bottom Options (Up)"
                                        }
                                    },
                                    DropdownItem {
                                        icon: Some(IconKind::Layers),
                                        onclick: move |_| {
                                            selected_action.set("Enabled advanced layer stacking".to_string());
                                            is_top_open.set(false);
                                        },
                                        "Enable Layer Stacking"
                                    }
                                    DropdownItem {
                                        icon: Some(IconKind::Eye),
                                        onclick: move |_| {
                                            selected_action.set("Inspected card overflow".to_string());
                                            is_top_open.set(false);
                                        },
                                        "Inspect Card Edges"
                                    }
                                    DropdownDivider {}
                                    DropdownItem {
                                        icon: Some(IconKind::CheckCircle),
                                        onclick: move |_| {
                                            selected_action.set("Verified clip-free rendering".to_string());
                                            is_top_open.set(false);
                                        },
                                        "Verify Z-Index 1000"
                                    }
                                }
                            }
                        }

                        div { class: "p-3 rounded-lg sd-panel border border-white/[0.06] flex items-center justify-between text-xs font-mono",
                            span { class: "text-zinc-500", "Last executed action:" }
                            strong { class: "sd-text-accent-bright", "{selected_action}" }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}