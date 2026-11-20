use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn TabsPage() -> Element {
    let active_tab = use_signal(|| "account".to_string());

    let props = vec![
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

    let code_snippet = r#"let mut active_tab = use_signal(|| "account".to_string());

// Using Tabs wrapper (shares TabListCtx automatically)
Tabs {
    active: active_tab, // optional: omit and pass default_value for uncontrolled mode
    TabList {
        Tab {
            value: "account".to_string(),
            icon: Some(IconKind::Terminal),
            "Profile"
        }
        Tab {
            value: "security".to_string(),
            icon: Some(IconKind::Eye),
            badge: Some("2FA".to_string()),
            "Security"
        }
    }

    TabPanel { value: "account".to_string(),
        p { "User account details." }
    }
    TabPanel { value: "security".to_string(),
        p { "Two-factor authentication settings." }
    }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Tabs Component" }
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
                                    Tab {
                                        value: "account".to_string(),
                                        icon: Some(IconKind::Terminal),
                                        "Account"
                                    }
                                    Tab {
                                        value: "security".to_string(),
                                        icon: Some(IconKind::Eye),
                                        badge: Some("2FA".to_string()),
                                        "Security"
                                    }
                                    Tab {
                                        value: "api".to_string(),
                                        icon: Some(IconKind::Code),
                                        "API Keys"
                                    }
                                }

                                div { class: "p-5 rounded-xl sd-surface border border-white/[0.06] shadow-inner",
                                    TabPanel { value: "account".to_string(),
                                        div { class: "space-y-3",
                                            h4 { class: "text-sm font-semibold text-white", "User Profile Configuration" }
                                            p { class: "text-xs text-zinc-400", "Manage your credentials and interface preferences." }
                                            div { class: "flex items-center gap-2 pt-2",
                                                Badge { label: "Role: Developer Pro".to_string(), variant: BadgeVariant::Primary, pill: true }
                                                Badge { label: "Active".to_string(), variant: BadgeVariant::Success, dot: true }
                                            }
                                        }
                                    }

                                    TabPanel { value: "security".to_string(),
                                        div { class: "space-y-3",
                                            h4 { class: "text-sm font-semibold text-white", "Security & Access Parameters" }
                                            p { class: "text-xs text-zinc-400", "Two-factor authentication with a hardware security key is recommended." }
                                            Button {
                                                size: ButtonSize::Sm,
                                                variant: ButtonVariant::Primary,
                                                left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Check), size: 14 } },
                                                "Verify Active Sessions"
                                            }
                                        }
                                    }

                                    TabPanel { value: "api".to_string(),
                                        div { class: "space-y-3",
                                            h4 { class: "text-sm font-semibold text-white", "Cluster Access Token" }
                                            p { class: "text-xs text-zinc-400", "Use this token in your CI/CD pipelines or from the command line." }
                                            Code { "sh_live_948fbc923a10488cd723" }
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