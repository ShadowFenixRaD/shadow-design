use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

const PROPS: &[PropRow] = &[
    PropRow {
        name: "Tabs",
        r#type: "Component",
        default: "-",
        description: "Root wrapper providing TabListCtx for coordinating TabList, Tab, and TabPanel",
    },
    PropRow {
        name: "TabList",
        r#type: "Component",
        default: "-",
        description: "Horizontal container for tab triggers adhering to the WAI-ARIA Tabs pattern",
    },
    PropRow {
        name: "Tab",
        r#type: "Component",
        default: "-",
        description: "Individual tab selection trigger supporting an optional icon, badge, and disabled state",
    },
    PropRow {
        name: "TabPanel",
        r#type: "Component",
        default: "-",
        description: "Content panel rendered when its value matches the active tab",
    },
    PropRow {
        name: "value",
        r#type: "String",
        default: "-",
        description: "Unique tab identifier (e.g. \"account\", \"security\") shared by Tab and TabPanel",
    },
    PropRow {
        name: "active",
        r#type: "Option<Signal<String>>",
        default: "None (TabListCtx)",
        description: "Optional reactive signal storing the active tab value; falls back to Tabs/TabList context when omitted",
    },
    PropRow {
        name: "default_value",
        r#type: "Option<String>",
        default: "None",
        description: "Initial active tab identifier when unmanaged inside Tabs or TabList",
    },
    PropRow {
        name: "keep_mounted",
        r#type: "bool",
        default: "false",
        description: "Keeps inactive TabPanel elements mounted with hidden: true instead of unmounting",
    },
];

#[component]
pub fn TabsPage() -> Element {
    let active_tab = use_signal(|| "account".to_string());

    let tabs = [
        (
            "account",
            IconKind::User,
            None,
            "Account",
            "User Profile Configuration",
            "Manage your credentials and interface preferences.",
        ),
        (
            "security",
            IconKind::ShieldCheck,
            Some("2FA"),
            "Security",
            "Security & Access Parameters",
            "Two-factor authentication with a hardware security key is recommended.",
        ),
        (
            "api",
            IconKind::Code,
            None,
            "API Keys",
            "Cluster Access Token",
            "Use this token in your CI/CD pipelines or from the command line.",
        ),
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Tabs" }
                Text { dimmed: true, size: TextSize::Sm, "Accessible horizontal tab navigation supporting native icons, notification badges, optional reactive binding via TabListCtx, and smooth conditional rendering." }
            }

            FeatureBanner { feature_name: "tabs" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-6 rounded-xl sd-surface border border-white/[0.08] shadow-xl space-y-6",
                        Tabs {
                            active: active_tab,
                            div { class: "space-y-6",
                                TabList {
                                    for (val, icon, badge, label, _, _) in tabs {
                                        Tab {
                                            key: "{val}",
                                            value: val.to_string(),
                                            icon: Some(icon),
                                            badge: badge.map(str::to_string),
                                            "{label}"
                                        }
                                    }
                                }

                                div { class: "p-5 rounded-xl sd-surface border border-white/[0.06] shadow-inner",
                                    for (val, _, _, _, heading, desc) in tabs {
                                        TabPanel { key: "{val}", value: val.to_string(),
                                            div { class: "space-y-3",
                                                h4 { class: "text-sm font-semibold text-white", "{heading}" }
                                                p { class: "text-xs text-zinc-400", "{desc}" }
                                                match val {
                                                    "account" => rsx! {
                                                        div { class: "flex items-center gap-2 pt-2",
                                                            Badge { content: "Role: Developer Pro".to_string(), variant: BadgeVariant::Primary, pill: true }
                                                            Badge { content: "Active".to_string(), variant: BadgeVariant::Success, dot: true }
                                                        }
                                                    },
                                                    "security" => rsx! {
                                                        Button {
                                                            size: ButtonSize::Sm,
                                                            variant: ButtonVariant::Primary,
                                                            left_icon: rsx! { CheckIcon { size: 14 } },
                                                            "Verify Active Sessions"
                                                        }
                                                    },
                                                    _ => rsx! {
                                                        Code { "sh_live_948fbc923a10488cd723" }
                                                    },
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                snippet: "tabs_1.rs",
                props: PROPS,
            }
        }
    }
}
