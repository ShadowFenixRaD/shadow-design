use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn NavLinkPage() -> Element {
    let mut active_id = use_signal(|| "dashboard".to_string());
    let with_desc = use_signal(|| true);
    let with_badge = use_signal(|| true);
    let is_disabled = use_signal(|| false);

    let props = vec![
        PropRow {
            name: "label",
            r#type: "String",
            default: "-",
            description: "Main navigation link label",
        },
        PropRow {
            name: "description",
            r#type: "Option<String>",
            default: "None",
            description: "Secondary sub-description displayed with dimmed opacity",
        },
        PropRow {
            name: "icon",
            r#type: "Option<SvgIcon>",
            default: "None",
            description: "Vector icon displayed on the left with highlight if active",
        },
        PropRow {
            name: "active",
            r#type: "bool",
            default: "false",
            description: "Active state: applies left neon indicator, glow, and contrast",
        },
        PropRow {
            name: "href",
            r#type: "Option<String>",
            default: "None",
            description: "Optional destination URL (renders a semantic <a> tag)",
        },
        PropRow {
            name: "badge",
            r#type: "Option<String>",
            default: "None",
            description: "Right-aligned counter badge or status pill",
        },
        PropRow {
            name: "badge_variant",
            r#type: "Option<BadgeVariant>",
            default: "BadgeVariant::Default",
            description: "Badge color variant (Default, Primary, Success, Warning, Danger)",
        },
        PropRow {
            name: "default_opened",
            r#type: "bool",
            default: "false",
            description: "Initial opening state for child submenus",
        },
        PropRow {
            name: "disabled",
            r#type: "bool",
            default: "false",
            description: "Disables interactions and applies visual dimming",
        },
        PropRow {
            name: "children",
            r#type: "Option<Element>",
            default: "None",
            description: "Collapsible nested submenus with rotating chevron and connective indentation",
        },
    ];

    let code_snippet = r##"SidebarMenu {
    title: Some("Mesh Infrastructure".to_string()),
    collapsible: true,
    default_opened: true,
    NavLink {
        label: "P2P Mesh Nodes".to_string(),
        description: Some("12 router topology".to_string()),
        icon: crate::phosphor::phosphor(IconKind::Server),
        active: true,
        badge: Some("12".to_string()),
        badge_variant: Some(BadgeVariant::Default),
        default_opened: true,
        // Child submenus
        NavLink {
            label: "Cluster EU-North #01".to_string(),
            badge: Some("ONLINE".to_string()),
            badge_variant: Some(BadgeVariant::Success),
        }
        NavLink {
            label: "Cluster US-East #02".to_string(),
            badge: Some("SYNC".to_string()),
            badge_variant: Some(BadgeVariant::Warning),
        }
    }
}"##
    .to_string();

    rsx! {
        div { class: "max-w-5xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "NavLink & SidebarMenu" }
                Text { dimmed: true, size: TextSize::Sm, "Sidebar navigation items with active state neon indicator, context icons, counter badges, and hierarchical collapsible submenus." }
            }

            FeatureBanner { feature_name: "nav_link" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-6",
                        // Interactive toolbar with flexbox and generous spacing
                        div { class: "p-4 rounded-xl sd-surface border border-white/[0.08] flex flex-wrap items-center justify-between gap-4 text-xs font-mono",
                            div { class: "flex items-center gap-3 flex-wrap",
                                span { class: "text-zinc-400 uppercase tracking-wider text-[10px]", "Active Item:" }
                                div { class: "flex flex-wrap gap-1.5",
                                    button {
                                        r#type: "button",
                                        class: if active_id() == "dashboard" {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer transition-colors"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] hover:bg-white/[0.08] cursor-pointer transition-colors"
                                        },
                                        onclick: move |_| active_id.set("dashboard".to_string()),
                                        "Dashboard"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if active_id() == "analytics" {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer transition-colors"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] hover:bg-white/[0.08] cursor-pointer transition-colors"
                                        },
                                        onclick: move |_| active_id.set("analytics".to_string()),
                                        "Analytics"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if active_id() == "mesh" {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer transition-colors"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] hover:bg-white/[0.08] cursor-pointer transition-colors"
                                        },
                                        onclick: move |_| active_id.set("mesh".to_string()),
                                        "Mesh Nodes"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if active_id() == "security" {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer transition-colors"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] hover:bg-white/[0.08] cursor-pointer transition-colors"
                                        },
                                        onclick: move |_| active_id.set("security".to_string()),
                                        "Security"
                                    }
                                }
                            }

                            div { class: "flex items-center gap-4 flex-wrap",
                                Checkbox {
                                    checked: with_desc,
                                    label: Some("Show Descriptions".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: with_badge,
                                    label: Some("Show Counter Badges".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: is_disabled,
                                    label: Some("Disable Security".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                            }
                        }

                        // Preview box: Full Shadow UI sidebar mockup beside the info panel
                        div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-start",
                            div { class: "p-5 rounded-2xl sd-surface border border-white/[0.08] shadow-2xl flex flex-col gap-4 w-full",
                                div { class: "text-[11px] font-mono text-zinc-400 pb-2.5 border-b border-white/[0.06] flex items-center justify-between",
                                    span { class: "font-semibold tracking-wider", "SIDEBAR NAVIGATION PANEL" }
                                    span { class: "sd-text-accent font-bold", "NEON ACTIVE" }
                                }

                                div { class: "flex flex-col gap-3 w-full",
                                    SidebarMenu {
                                        title: Some("General".to_string()),
                                        collapsible: true,
                                        default_opened: true,
                                        NavLink {
                                            label: "Dashboard".to_string(),
                                            description: if with_desc() { Some("Node & cluster overview".to_string()) } else { None },
                                            icon: crate::phosphor::phosphor(IconKind::Box),
                                            active: active_id() == "dashboard",
                                            on_click: move |_| active_id.set("dashboard".to_string()),
                                        }
                                        NavLink {
                                            label: "Network Analytics".to_string(),
                                            description: if with_desc() { Some("Live latency & throughput".to_string()) } else { None },
                                            icon: crate::phosphor::phosphor(IconKind::SignalHigh),
                                            active: active_id() == "analytics",
                                            badge: if with_badge() { Some("LIVE".to_string()) } else { None },
                                            badge_variant: Some(BadgeVariant::Success),
                                            on_click: move |_| active_id.set("analytics".to_string()),
                                        }
                                    }

                                    SidebarMenu {
                                        title: Some("Mesh Infrastructure".to_string()),
                                        collapsible: true,
                                        default_opened: true,
                                        NavLink {
                                            label: "P2P Mesh Nodes".to_string(),
                                            description: if with_desc() { Some("12 router topology".to_string()) } else { None },
                                            icon: crate::phosphor::phosphor(IconKind::Server),
                                            active: active_id() == "mesh",
                                            badge: if with_badge() { Some("12".to_string()) } else { None },
                                            badge_variant: Some(BadgeVariant::Default),
                                            default_opened: true,
                                            on_click: move |_| active_id.set("mesh".to_string()),
                                            // Nested submenus
                                            NavLink {
                                                label: "Cluster EU-North #01".to_string(),
                                                badge: Some("ONLINE".to_string()),
                                                badge_variant: Some(BadgeVariant::Success),
                                            }
                                            NavLink {
                                                label: "Cluster US-East #02".to_string(),
                                                badge: Some("SYNC".to_string()),
                                                badge_variant: Some(BadgeVariant::Warning),
                                            }
                                            NavLink {
                                                label: "HSM Edge Gateway".to_string(),
                                            }
                                        }
                                        NavLink {
                                            label: "P2P Radio Channels".to_string(),
                                            icon: crate::phosphor::phosphor(IconKind::Radio),
                                            badge: if with_badge() { Some("NEW".to_string()) } else { None },
                                            badge_variant: Some(BadgeVariant::Warning),
                                        }
                                    }

                                    SidebarMenu {
                                        title: Some("Security & Access".to_string()),
                                        collapsible: true,
                                        default_opened: true,
                                        NavLink {
                                            label: "HSM Encryption".to_string(),
                                            description: if with_desc() { Some("Post-Quantum ML-KEM".to_string()) } else { None },
                                            icon: crate::phosphor::phosphor(IconKind::Lock),
                                            active: active_id() == "security",
                                            disabled: is_disabled(),
                                            on_click: move |_| active_id.set("security".to_string()),
                                        }
                                        NavLink {
                                            label: "Audit Log & Events".to_string(),
                                            icon: crate::phosphor::phosphor(IconKind::Terminal),
                                        }
                                    }
                                }
                            }

                            // Info panel beside
                            div { class: "p-6 rounded-2xl sd-surface border border-white/[0.08] space-y-4 text-xs font-mono w-full",
                                div { class: "sd-text-accent font-bold uppercase tracking-wider text-[11px]", "Visual Features & Interaction" }
                                ul { class: "space-y-2.5 text-zinc-300",
                                    li { "• Left neon indicator with coordinated specular glow." }
                                    li { "• Collapsible submenus with connective left junction line." }
                                    li { "• Horizontally aligned trailing actions (counter badge and rotating chevron)." }
                                    li { "• Fluid 180° transition for header and 90° for submenu on click." }
                                    li { "• Semantic accessibility with native `aria-current=\"page\"` support." }
                                }
                                div { class: "p-3.5 rounded-xl bg-white/[0.02] border border-white/[0.04] space-y-1.5",
                                    div { class: "text-zinc-500 text-[10px] uppercase tracking-wider", "Current Reactive State:" }
                                    div { class: "text-zinc-200 font-semibold", "Selected Item: \"{active_id()}\"" }
                                    div { class: "text-zinc-400 text-[11px]", "Descriptions: {with_desc()} | Badges: {with_badge()} | Disabled: {is_disabled()}" }
                                }
                            }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }

            // Visual Catalog
            Card {
                title: "Variants & Graphic Combinations".to_string(),
                subtitle: "Comparative gallery of all NavLink component configurations".to_string(),
                div { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                    div { class: "p-3 rounded-xl bg-white/[0.02] border border-white/[0.06] space-y-2",
                        span { class: "text-[10px] font-mono text-zinc-500 uppercase tracking-wider block", "Simple & Standard" }
                        NavLink {
                            label: "General Overview".to_string(),
                        }
                        NavLink {
                            label: "Active Dashboard".to_string(),
                            active: true,
                        }
                    }

                    div { class: "p-3 rounded-xl bg-white/[0.02] border border-white/[0.06] space-y-2",
                        span { class: "text-[10px] font-mono text-zinc-500 uppercase tracking-wider block", "With Icon & Description" }
                        NavLink {
                            label: "Hardware Encryption".to_string(),
                            description: Some("FIPS 140-3 HSM Module".to_string()),
                            icon: crate::phosphor::phosphor(IconKind::Lock),
                        }
                    }

                    div { class: "p-3 rounded-xl bg-white/[0.02] border border-white/[0.06] space-y-2",
                        span { class: "text-[10px] font-mono text-zinc-500 uppercase tracking-wider block", "With Counter Badge" }
                        NavLink {
                            label: "System Notifications".to_string(),
                            icon: crate::phosphor::phosphor(IconKind::AlertCircle),
                            badge: Some("8 NEW".to_string()),
                            badge_variant: Some(BadgeVariant::Danger),
                        }
                    }

                    div { class: "p-3 rounded-xl bg-white/[0.02] border border-white/[0.06] space-y-2",
                        span { class: "text-[10px] font-mono text-zinc-500 uppercase tracking-wider block", "Disabled State" }
                        NavLink {
                            label: "Limited Root Access".to_string(),
                            description: Some("Administrative privileges required".to_string()),
                            icon: crate::phosphor::phosphor(IconKind::Shield),
                            disabled: true,
                        }
                    }
                }
            }
        }
    }
}