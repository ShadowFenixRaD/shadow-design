use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn BottomNavigationPage() -> Element {
    let mut active_tab = use_signal(|| "home".to_string());
    let mut tab_count = use_signal(|| 4usize);
    let with_safe_area = use_signal(|| true);
    let with_badges = use_signal(|| true);
    let with_border = use_signal(|| true);
    let with_blur = use_signal(|| true);
    let is_vault_disabled = use_signal(|| false);

    let props = vec![
        PropRow {
            name: "position",
            r#type: "Option<BottomNavPosition>",
            default: "BottomNavPosition::Fixed",
            description: "Bar positioning: Fixed (mobile viewport), Absolute (relative container/mockup), or Relative",
        },
        PropRow {
            name: "safe_area",
            r#type: "bool",
            default: "true",
            description: "Automatically applies bottom padding for iOS home indicator and mobile safe area",
        },
        PropRow {
            name: "border",
            r#type: "bool",
            default: "true",
            description: "Includes top border with semi-transparent top specular hairline (1px white/10)",
        },
        PropRow {
            name: "blur",
            r#type: "bool",
            default: "true",
            description: "Enables glassmorphism effect with 16px backdrop-filter blur",
        },
        PropRow {
            name: "children",
            r#type: "Element",
            default: "-",
            description: "Navigation destinations (3 to 5 BottomNavItem elements)",
        },
    ];

    let code_snippet = r##"BottomNavigation {
    position: Some(BottomNavPosition::Fixed),
    safe_area: true,
    border: true,
    blur: true,
    BottomNavItem {
        label: "Home".to_string(),
        icon: crate::phosphor::phosphor(IconKind::Box),
        active: active_tab() == "home",
        on_click: move |_| active_tab.set("home".to_string()),
    }
    BottomNavItem {
        label: "Radio".to_string(),
        icon: crate::phosphor::phosphor(IconKind::Radio),
        active: active_tab() == "radio",
        on_click: move |_| active_tab.set("radio".to_string()),
    }
    BottomNavItem {
        label: "Chat".to_string(),
        icon: crate::phosphor::phosphor(IconKind::MessageSquare),
        active: active_tab() == "chat",
        badge: Some("3".to_string()),
        badge_variant: Some(BadgeVariant::Danger),
        on_click: move |_| active_tab.set("chat".to_string()),
    }
    BottomNavItem {
        label: "Vault".to_string(),
        icon: crate::phosphor::phosphor(IconKind::Lock),
        active: active_tab() == "vault",
        on_click: move |_| active_tab.set("vault".to_string()),
    }
}"##
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "BottomNavigation & BottomNavItem" }
                Text { dimmed: true, size: TextSize::Sm, "Fixed bottom navigation bar optimized for mobile interfaces with 3 to 5 destinations, active micro-glow, tactile transitions, safe area handling, and built-in notification badges." }
            }

            FeatureBanner { feature_name: "bottom_navigation" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-6",
                        // Controls Toolbar
                        div { class: "p-4 rounded-xl sd-surface border border-white/[0.08] grid grid-cols-1 md:grid-cols-3 gap-4 text-xs font-mono",
                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Active Destination:" }
                                div { class: "grid grid-cols-2 gap-1.5",
                                    button {
                                        r#type: "button",
                                        class: if active_tab() == "home" {
                                            "px-2 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| active_tab.set("home".to_string()),
                                        "Home"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if active_tab() == "radio" {
                                            "px-2 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| active_tab.set("radio".to_string()),
                                        "Radio"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if active_tab() == "chat" {
                                            "px-2 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| active_tab.set("chat".to_string()),
                                        "Chat"
                                    }
                                    if tab_count() >= 4 {
                                        button {
                                            r#type: "button",
                                            class: if active_tab() == "vault" {
                                                "px-2 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                            } else {
                                                "px-2 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                            },
                                            onclick: move |_| active_tab.set("vault".to_string()),
                                            "Vault"
                                        }
                                    }
                                    if tab_count() >= 5 {
                                        button {
                                            r#type: "button",
                                            class: if active_tab() == "setup" {
                                                "px-2 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                            } else {
                                                "px-2 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                            },
                                            onclick: move |_| active_tab.set("setup".to_string()),
                                            "Setup"
                                        }
                                    }
                                }
                            }

                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Destinations Count (3-5):" }
                                div { class: "flex space-x-2",
                                    button {
                                        r#type: "button",
                                        class: if tab_count() == 3 {
                                            "flex-1 px-2 py-1.5 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "flex-1 px-2 py-1.5 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| tab_count.set(3),
                                        "3 Tabs"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if tab_count() == 4 {
                                            "flex-1 px-2 py-1.5 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "flex-1 px-2 py-1.5 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| tab_count.set(4),
                                        "4 Tabs"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if tab_count() == 5 {
                                            "flex-1 px-2 py-1.5 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "flex-1 px-2 py-1.5 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| tab_count.set(5),
                                        "5 Tabs"
                                    }
                                }
                            }

                            div { class: "flex flex-col justify-center space-y-2 pt-2 md:pt-0 border-t md:border-l border-white/[0.06] md:pl-4",
                                Checkbox {
                                    checked: with_safe_area,
                                    label: Some("Bottom Safe Area (Home Bar)".to_string()),
                                }
                                Checkbox {
                                    checked: with_badges,
                                    label: Some("Show Notification Badges".to_string()),
                                }
                                Checkbox {
                                    checked: with_border,
                                    label: Some("Top Specular Hairline".to_string()),
                                }
                                Checkbox {
                                    checked: with_blur,
                                    label: Some("Backdrop Blur Glassmorphism".to_string()),
                                }
                                Checkbox {
                                    checked: is_vault_disabled,
                                    label: Some("Disable Vault Destination".to_string()),
                                }
                            }
                        }

                        // Preview Box: Shadow Mobile Phone Mockup
                        div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-center",
                            div { class: "flex justify-center",
                                div {
                                    class: "relative bg-black border border-white/10 shadow-2xl overflow-hidden flex flex-col justify-between select-none",
                                    style: "width: 100%; max-width: 360px; height: 600px; border-radius: 40px; box-shadow: 0 0 0 2px rgba(255,255,255,0.08), 0 25px 60px -15px rgba(0,0,0,0.9), 0 0 35px rgba(168,85,247,0.12); --sd-safe-area-bottom: 22px;",
                                    // Top Bar with Dynamic Island
                                    div { class: "relative z-10 pt-3 px-6 flex items-center justify-between text-[11px] font-mono text-zinc-400",
                                        span { "09:41" }
                                        div { class: "w-16 h-3.5 bg-zinc-900 rounded-full" }
                                        div { class: "flex items-center space-x-2",
                                            RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Wifi), size: 11 }
                                            RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::SignalHigh), size: 11 }
                                        }
                                    }

                                    // Reactive Center Screen Content
                                    div {
                                        class: "p-4 space-y-3 flex-1 overflow-y-auto font-mono text-xs",
                                        style: "padding-bottom: 7rem;",
                                        div { class: "p-3 rounded-lg bg-white/[0.04] border border-white/[0.06]",
                                            div { class: "text-[10px] sd-text-accent uppercase tracking-widest", "Mesh Node Connected" }
                                            div { class: "text-zinc-100 font-bold mt-0.5", "Shadowfenix Node #01" }
                                            div { class: "text-[11px] text-zinc-500 mt-1", "Latency: 14ms • P2P Active" }
                                        }

                                        div { class: "p-3 rounded-lg bg-white/[0.02] border border-white/[0.04]",
                                            div { class: "text-[10px] text-zinc-400 uppercase", "Selected Destination:" }
                                            div { class: "sd-text-accent-bright font-bold text-sm uppercase mt-0.5", "{active_tab()}" }
                                        }

                                        div { class: "p-2.5 rounded border sd-border-accent bg-white/[0.03] text-[11px] sd-text-accent-bright",
                                            "The bottom bar stays pinned at the bottom with native safe-area support."
                                        }
                                    }

                                    // Anchored Mobile Bottom Navigation Bar
                                    BottomNavigation {
                                        position: Some(BottomNavPosition::Absolute),
                                        safe_area: with_safe_area(),
                                        border: with_border(),
                                        blur: with_blur(),
                                        BottomNavItem {
                                            label: "Home".to_string(),
                                            icon: crate::phosphor::phosphor(IconKind::Box),
                                            active: active_tab() == "home",
                                            on_click: move |_| active_tab.set("home".to_string()),
                                        }
                                        BottomNavItem {
                                            label: "Radio".to_string(),
                                            icon: crate::phosphor::phosphor(IconKind::Radio),
                                            active: active_tab() == "radio",
                                            on_click: move |_| active_tab.set("radio".to_string()),
                                        }
                                        BottomNavItem {
                                            label: "Chat".to_string(),
                                            icon: crate::phosphor::phosphor(IconKind::MessageSquare),
                                            active: active_tab() == "chat",
                                            badge: if with_badges() { Some("3".to_string()) } else { None },
                                            badge_variant: Some(BadgeVariant::Danger),
                                            on_click: move |_| active_tab.set("chat".to_string()),
                                        }
                                        if tab_count() >= 4 {
                                            BottomNavItem {
                                                label: "Vault".to_string(),
                                                icon: crate::phosphor::phosphor(IconKind::Lock),
                                                active: active_tab() == "vault",
                                                disabled: is_vault_disabled(),
                                                badge: if with_badges() { Some("•".to_string()) } else { None },
                                                badge_variant: Some(BadgeVariant::Success),
                                                on_click: move |_| active_tab.set("vault".to_string()),
                                            }
                                        }
                                        if tab_count() >= 5 {
                                            BottomNavItem {
                                                label: "Setup".to_string(),
                                                icon: crate::phosphor::phosphor(IconKind::Settings),
                                                active: active_tab() == "setup",
                                                on_click: move |_| active_tab.set("setup".to_string()),
                                            }
                                        }
                                    }

                                    // iOS / Mobile Home Indicator Bar (visible when safe_area is enabled)
                                    if with_safe_area() {
                                        div {
                                            class: "absolute pointer-events-none z-40",
                                            style: "bottom: 6px; left: 50%; transform: translateX(-50%); width: 120px; height: 4px; background: rgba(255, 255, 255, 0.35); border-radius: 9999px;",
                                        }
                                    }
                                }
                            }

                            // Technical Specifications Panel
                            div { class: "p-6 rounded-xl sd-surface border border-white/[0.06] space-y-4 text-xs font-mono",
                                div { class: "sd-text-accent font-bold uppercase tracking-wider text-[11px]", "Mobile UX Features" }
                                ul { class: "space-y-2 text-zinc-300",
                                    li { "• Flexible evenly spaced layout for 3, 4, or 5 destinations." }
                                    li { "• Theme-coordinated micro-glow and luminous pill under the active icon." }
                                    li { "• Smooth tactile feedback on click and press (:active scale 0.94)." }
                                    li { "• Native safe area support: padding-bottom: env(safe-area-inset-bottom, 0px)." }
                                    li { "• Top specular hairline (border-t border-white/10) and glassmorphism." }
                                }
                                div { class: "p-3 rounded bg-white/[0.02] border border-white/[0.04]",
                                    div { class: "text-zinc-500 text-[10px]", "Reactive State:" }
                                    div { class: "text-zinc-200 mt-1", "Active Tab: \"{active_tab()}\" • Total Tabs: {tab_count()}" }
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