use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

use crate::components::demo::{DemoSection, VariantGrid};
use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

struct NavVariantSpec {
    label: &'static str,
    desc: Option<&'static str>,
    icon: Option<IconKind>,
    active: bool,
    badge: Option<(&'static str, BadgeVariant)>,
    disabled: bool,
}

#[component]
pub fn NavLinkPage() -> Element {
    let mut active_id = use_signal(|| "dashboard".to_string());
    let with_desc = use_signal(|| true);
    let with_badge = use_signal(|| true);
    let is_disabled = use_signal(|| false);

    let props: &'static [PropRow] = &[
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
            description:
                "Collapsible nested submenus with rotating chevron and connective indentation",
        },
    ];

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
                                    for (id, label) in [
                                        ("dashboard", "Dashboard"),
                                        ("analytics", "Analytics"),
                                        ("mesh", "Mesh Nodes"),
                                        ("security", "Security"),
                                    ] {
                                        button {
                                            r#type: "button",
                                            class: if active_id() == id {
                                                "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer transition-colors"
                                            } else {
                                                "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] hover:bg-white/[0.08] cursor-pointer transition-colors"
                                            },
                                            onclick: move |_| active_id.set(id.to_string()),
                                            "{label}"
                                        }
                                    }
                                }
                            }

                            div { class: "flex items-center gap-4 flex-wrap",
                                for (sig, label) in [
                                    (with_desc, "Show Descriptions"),
                                    (with_badge, "Show Counter Badges"),
                                    (is_disabled, "Disable Security"),
                                ] {
                                    Checkbox {
                                        checked: sig,
                                        label: Some(label.to_string()),
                                        size: CheckboxSize::Sm,
                                    }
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
                                            icon: SvgIcon::from(IconKind::Box),
                                            active: active_id() == "dashboard",
                                            on_click: move |_| active_id.set("dashboard".to_string()),
                                        }
                                        NavLink {
                                            label: "Network Analytics".to_string(),
                                            description: if with_desc() { Some("Live latency & throughput".to_string()) } else { None },
                                            icon: SvgIcon::from(IconKind::SignalHigh),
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
                                            icon: SvgIcon::from(IconKind::Server),
                                            active: active_id() == "mesh",
                                            badge: if with_badge() { Some("12".to_string()) } else { None },
                                            badge_variant: Some(BadgeVariant::Default),
                                            default_opened: true,
                                            on_click: move |_| active_id.set("mesh".to_string()),
                                            // Nested submenus
                                            for (label, badge, variant) in [
                                                ("Cluster EU-North #01", Some("ONLINE"), Some(BadgeVariant::Success)),
                                                ("Cluster US-East #02", Some("SYNC"), Some(BadgeVariant::Warning)),
                                                ("HSM Edge Gateway", None, None),
                                            ] {
                                                NavLink {
                                                    label: label.to_string(),
                                                    badge: badge.map(str::to_string),
                                                    badge_variant: variant,
                                                }
                                            }
                                        }
                                        NavLink {
                                            label: "P2P Radio Channels".to_string(),
                                            icon: SvgIcon::from(IconKind::Radio),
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
                                            icon: SvgIcon::from(IconKind::Lock),
                                            active: active_id() == "security",
                                            disabled: is_disabled(),
                                            on_click: move |_| active_id.set("security".to_string()),
                                        }
                                        NavLink {
                                            label: "Audit Log & Events".to_string(),
                                            icon: SvgIcon::from(IconKind::Terminal),
                                        }
                                    }
                                }
                            }

                            // Info panel beside
                            div { class: "p-6 rounded-2xl sd-surface border border-white/[0.08] space-y-4 text-xs font-mono w-full",
                                div { class: "sd-text-accent font-bold uppercase tracking-wider text-[11px]", "Visual Features & Interaction" }
                                ul { class: "space-y-2.5 text-zinc-300",
                                    for feat in [
                                        "• Left neon indicator with coordinated specular glow.",
                                        "• Collapsible submenus with connective left junction line.",
                                        "• Horizontally aligned trailing actions (counter badge and rotating chevron).",
                                        "• Fluid 180° transition for header and 90° for submenu on click.",
                                        "• Semantic accessibility with native `aria-current=\"page\"` support.",
                                    ] {
                                        li { "{feat}" }
                                    }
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
                snippet: "nav_link_1.rs",
                props: props,
            }

            // Visual Catalog
            DemoSection {
                title: "Variants & Graphic Combinations",
                subtitle: "Comparative gallery of all NavLink component configurations",
                VariantGrid { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                    for (heading, items) in [
                        ("Simple & Standard", &[
                            NavVariantSpec { label: "General Overview", desc: None, icon: None, active: false, badge: None, disabled: false },
                            NavVariantSpec { label: "Active Dashboard", desc: None, icon: None, active: true, badge: None, disabled: false },
                        ][..]),
                        ("With Icon & Description", &[
                            NavVariantSpec { label: "Hardware Encryption", desc: Some("FIPS 140-3 HSM Module"), icon: Some(IconKind::Lock), active: false, badge: None, disabled: false },
                        ][..]),
                        ("With Counter Badge", &[
                            NavVariantSpec { label: "System Notifications", desc: None, icon: Some(IconKind::AlertCircle), active: false, badge: Some(("8 NEW", BadgeVariant::Danger)), disabled: false },
                        ][..]),
                        ("Disabled State", &[
                            NavVariantSpec { label: "Limited Root Access", desc: Some("Administrative privileges required"), icon: Some(IconKind::Shield), active: false, badge: None, disabled: true },
                        ][..]),
                    ] {
                        div { class: "p-3 rounded-xl bg-white/[0.02] border border-white/[0.06] space-y-2",
                            span { class: "text-[10px] font-mono text-zinc-500 uppercase tracking-wider block", "{heading}" }
                            for item in items {
                                NavLink {
                                    label: item.label.to_string(),
                                    description: item.desc.map(str::to_string),
                                    icon: item.icon.map(SvgIcon::from),
                                    active: item.active,
                                    badge: item.badge.map(|(b, _)| b.to_string()),
                                    badge_variant: item.badge.map(|(_, v)| v),
                                    disabled: item.disabled,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
