use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

use crate::components::demo::VariantGrid;
use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[derive(Clone, PartialEq)]
enum MenuEntry {
    Item {
        label: &'static str,
        shortcut: Option<&'static str>,
        icon: Option<IconKind>,
        action: &'static str,
        disabled: bool,
    },
    Separator,
}

const fn menu_item(
    label: &'static str,
    shortcut: Option<&'static str>,
    icon: Option<IconKind>,
    action: &'static str,
) -> MenuEntry {
    MenuEntry::Item {
        label,
        shortcut,
        icon,
        action,
        disabled: false,
    }
}

#[component]
fn ActionMenu(
    id: &'static str,
    trigger: &'static str,
    entries: &'static [MenuEntry],
    mut last_action: Signal<String>,
) -> Element {
    rsx! {
        MenubarMenu {
            id: Some(id.to_string()),
            MenubarTrigger { "{trigger}" }
            MenubarContent {
                for entry in entries {
                    match entry {
                        MenuEntry::Separator => rsx! { MenubarSeparator {} },
                        MenuEntry::Item { label, shortcut, icon, action, disabled } => rsx! {
                            MenubarItem {
                                label: Some((*label).to_string()),
                                shortcut: shortcut.map(str::to_string),
                                icon: icon.map(SvgIcon::from),
                                disabled: *disabled,
                                on_click: move |_| last_action.set((*action).to_string()),
                            }
                        },
                    }
                }
            }
        }
    }
}

#[component]
pub fn MenubarPage() -> Element {
    let mut last_action = use_signal(|| "No action executed".to_string());
    let show_terminal = use_signal(|| true);
    let show_metrics = use_signal(|| true);
    let show_minimap = use_signal(|| false);

    let props: &'static [PropRow] = &[
        PropRow {
            name: "border",
            r#type: "bool",
            default: "true",
            description: "Shows bottom specular hairline border (border-b border-white/8)",
        },
        PropRow {
            name: "children",
            r#type: "Element",
            default: "-",
            description:
                "List of MenubarMenu components containing MenubarTrigger and MenubarContent",
        },
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Menubar & CommandBar" }
                Text { dimmed: true, size: TextSize::Sm, "Desktop application & IDE style horizontal menu bar. Supports rapid hover transitions once opened, right-aligned keyboard shortcuts, checkable items, separators, and elevated z-index." }
            }

            FeatureBanner { feature_name: "menubar" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-6",
                        // Desktop Window Mockup Box
                        div { class: "rounded-xl sd-surface border border-white/[0.08] shadow-2xl overflow-hidden",
                            // Simulated desktop app title bar
                            div { class: "px-4 py-2.5 bg-black/60 border-b border-white/[0.06] flex items-center justify-between text-xs font-mono select-none",
                                div { class: "flex items-center space-x-2",
                                    for color in [
                                        "rgba(239, 68, 68, 0.8)",
                                        "rgba(234, 179, 8, 0.8)",
                                        "rgba(34, 197, 94, 0.8)",
                                    ] {
                                        span { class: "w-3 h-3 rounded-full inline-block", style: "background-color: {color};" }
                                    }
                                    span { class: "text-zinc-400 pl-2 font-bold", "Shadow IDE — Mesh Station v0.3" }
                                }
                                div { class: "flex items-center space-x-2 text-[11px] text-zinc-500",
                                    span { class: "w-2 h-2 rounded-full sd-btn--primary-custom inline-block", style: "box-shadow: 0 0 6px var(--sd-accent);" }
                                    span { "ML-KEM ACTIVE" }
                                }
                            }

                            // Main menubar below title bar and above command search bar
                            Menubar {
                                border: true,

                                ActionMenu {
                                    id: "file",
                                    trigger: "File",
                                    last_action,
                                    entries: const { &[
                                        menu_item("New Mesh Node", Some("Ctrl+N"), Some(IconKind::Radio), "File -> New Mesh Node"),
                                        menu_item("Open Crypto Vault", Some("Ctrl+O"), Some(IconKind::Lock), "File -> Open Crypto Vault"),
                                        menu_item("Save Configuration", Some("Ctrl+S"), None, "File -> Save Configuration (Ctrl+S)"),
                                        MenuEntry::Separator,
                                        menu_item("Export X.509 Certificate", None, None, "File -> Export Certificate"),
                                        MenuEntry::Separator,
                                        menu_item("Close Session", Some("Alt+F4"), None, "File -> Close Session"),
                                    ] },
                                }

                                ActionMenu {
                                    id: "edit",
                                    trigger: "Edit",
                                    last_action,
                                    entries: const { &[
                                        menu_item("Undo", Some("Ctrl+Z"), None, "Edit -> Undo"),
                                        menu_item("Redo", Some("Ctrl+Y"), None, "Edit -> Redo"),
                                        MenuEntry::Separator,
                                        menu_item("Cut Key", Some("Ctrl+X"), None, "Edit -> Cut"),
                                        menu_item("Copy SHA-256 Fingerprint", Some("Ctrl+C"), None, "Edit -> Copy Fingerprint"),
                                        menu_item("Paste", Some("Ctrl+V"), None, "Edit -> Paste"),
                                    ] },
                                }

                                // View Menu with Checkbox states
                                MenubarMenu {
                                    id: Some("view".to_string()),
                                    MenubarTrigger { "View" }
                                    MenubarContent {
                                        for (label, shortcut, mut sig, action_name) in [
                                            ("Debug Terminal", Some("Ctrl+`"), show_terminal, "Terminal"),
                                            ("Network Latency Metrics", None, show_metrics, "Metrics"),
                                            ("Code Minimap", None, show_minimap, "Minimap"),
                                        ] {
                                            MenubarItem {
                                                label: Some(label.to_string()),
                                                checked: Some(sig()),
                                                shortcut: shortcut.map(str::to_string),
                                                on_click: move |_| {
                                                    let next = !sig();
                                                    sig.set(next);
                                                    last_action.set(format!("View -> Toggle {action_name} ({next})"));
                                                },
                                            }
                                        }
                                    }
                                }

                                ActionMenu {
                                    id: "security",
                                    trigger: "Security",
                                    last_action,
                                    entries: const { &[
                                        menu_item("Generate ML-KEM Keypair", None, Some(IconKind::Key), "Security -> Generate ML-KEM Keys"),
                                        menu_item("Verify HSM Integrity", None, Some(IconKind::ShieldCheck), "Security -> Verify HSM"),
                                        MenuEntry::Separator,
                                        MenuEntry::Item {
                                            label: "Revoke Peer Authorization",
                                            shortcut: None,
                                            icon: None,
                                            action: "Security -> Revoke",
                                            disabled: true,
                                        },
                                    ] },
                                }
                            }

                            // Command search bar positioned immediately below
                            div { class: "px-4 py-2 bg-black/60 border-b border-white/[0.06] flex items-center justify-between",
                                div { class: "px-2.5 py-1 rounded bg-white/[0.04] border border-white/[0.06] text-[11px] font-mono text-zinc-400 flex items-center space-x-2 cursor-pointer hover:bg-white/[0.06] transition-colors",
                                    SearchIcon { size: 12 }
                                    span { "Search Commands..." }
                                    span { class: "px-1.5 py-0.5 rounded bg-white/[0.06] text-[10px] text-zinc-300", "Ctrl+K" }
                                }
                                div { class: "flex items-center space-x-3 text-[11px] font-mono text-zinc-500",
                                    span { "Station ID: mesh-0492" }
                                    span { class: "text-zinc-600", "•" }
                                    span { class: "text-emerald-400 flex items-center space-x-1",
                                        span { class: "w-1.5 h-1.5 rounded-full bg-emerald-400 inline-block" }
                                        span { "ONLINE" }
                                    }
                                }
                            }

                            // IDE Mockup workspace area
                            div { class: "p-6 min-h-[160px] bg-black space-y-4 font-mono text-xs",
                                div { class: "p-4 rounded-lg bg-white/[0.02] border border-white/[0.06] space-y-2",
                                    div { class: "text-zinc-500 uppercase tracking-wider text-[10px]", "Interactive Feedback Console:" }
                                    div { class: "sd-text-accent-bright font-bold", "Received Action: \"{last_action()}\"" }
                                }

                                VariantGrid { class: "grid grid-cols-1 md:grid-cols-3 gap-3 text-[11px]",
                                    for (label, sig) in [
                                        ("Terminal:", show_terminal),
                                        ("Mesh Metrics:", show_metrics),
                                        ("Minimap:", show_minimap),
                                    ] {
                                        div { class: "p-3 rounded bg-white/[0.02] border border-white/[0.04] flex items-center justify-between",
                                            span { class: "text-zinc-400", "{label}" }
                                            span {
                                                class: if sig() { "sd-text-accent font-bold" } else { "text-zinc-600" },
                                                if sig() { "ACTIVE" } else { "HIDDEN" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                snippet: "menubar_1.rs",
                props: props,
            }
        }
    }
}
