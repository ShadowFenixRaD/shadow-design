use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn MenubarPage() -> Element {
    let mut last_action = use_signal(|| "No action executed".to_string());
    let mut show_terminal = use_signal(|| true);
    let mut show_metrics = use_signal(|| true);
    let mut show_minimap = use_signal(|| false);

    let props = vec![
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
            description: "List of MenubarMenu components containing MenubarTrigger and MenubarContent",
        },
    ];

    let code_snippet = r##"Menubar {
    border: true,
    MenubarMenu {
        id: Some("file".to_string()),
        MenubarTrigger { "File" }
        MenubarContent {
            MenubarItem {
                label: Some("New File".to_string()),
                shortcut: Some("Ctrl+N".to_string()),
                icon: Some(crate::phosphor::phosphor(IconKind::Code)),
                on_click: move |_| println!("New file!"),
            }
            MenubarItem {
                label: Some("Save".to_string()),
                shortcut: Some("Ctrl+S".to_string()),
                on_click: move |_| println!("Save!"),
            }
            MenubarSeparator {}
            MenubarItem {
                label: Some("Exit".to_string()),
                shortcut: Some("Alt+F4".to_string()),
            }
        }
    }
    MenubarMenu {
        id: Some("view".to_string()),
        MenubarTrigger { "View" }
        MenubarContent {
            MenubarItem {
                label: Some("Terminal".to_string()),
                checked: Some(true),
                shortcut: Some("Ctrl+`".to_string()),
            }
        }
    }
}"##
    .to_string();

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
                                    span { class: "w-3 h-3 rounded-full inline-block", style: "background-color: rgba(239, 68, 68, 0.8);" }
                                    span { class: "w-3 h-3 rounded-full inline-block", style: "background-color: rgba(234, 179, 8, 0.8);" }
                                    span { class: "w-3 h-3 rounded-full inline-block", style: "background-color: rgba(34, 197, 94, 0.8);" }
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

                                // File Menu
                                MenubarMenu {
                                    id: Some("file".to_string()),
                                    MenubarTrigger { "File" }
                                    MenubarContent {
                                        MenubarItem {
                                            label: Some("New Mesh Node".to_string()),
                                            shortcut: Some("Ctrl+N".to_string()),
                                            icon: Some(crate::phosphor::phosphor(IconKind::Radio)),
                                            on_click: move |_| last_action.set("File -> New Mesh Node".to_string()),
                                        }
                                        MenubarItem {
                                            label: Some("Open Crypto Vault".to_string()),
                                            shortcut: Some("Ctrl+O".to_string()),
                                            icon: Some(crate::phosphor::phosphor(IconKind::Lock)),
                                            on_click: move |_| last_action.set("File -> Open Crypto Vault".to_string()),
                                        }
                                        MenubarItem {
                                            label: Some("Save Configuration".to_string()),
                                            shortcut: Some("Ctrl+S".to_string()),
                                            on_click: move |_| last_action.set("File -> Save Configuration (Ctrl+S)".to_string()),
                                        }
                                        MenubarSeparator {}
                                        MenubarItem {
                                            label: Some("Export X.509 Certificate".to_string()),
                                            on_click: move |_| last_action.set("File -> Export Certificate".to_string()),
                                        }
                                        MenubarSeparator {}
                                        MenubarItem {
                                            label: Some("Close Session".to_string()),
                                            shortcut: Some("Alt+F4".to_string()),
                                            on_click: move |_| last_action.set("File -> Close Session".to_string()),
                                        }
                                    }
                                }

                                // Edit Menu
                                MenubarMenu {
                                    id: Some("edit".to_string()),
                                    MenubarTrigger { "Edit" }
                                    MenubarContent {
                                        MenubarItem {
                                            label: Some("Undo".to_string()),
                                            shortcut: Some("Ctrl+Z".to_string()),
                                            on_click: move |_| last_action.set("Edit -> Undo".to_string()),
                                        }
                                        MenubarItem {
                                            label: Some("Redo".to_string()),
                                            shortcut: Some("Ctrl+Y".to_string()),
                                            on_click: move |_| last_action.set("Edit -> Redo".to_string()),
                                        }
                                        MenubarSeparator {}
                                        MenubarItem {
                                            label: Some("Cut Key".to_string()),
                                            shortcut: Some("Ctrl+X".to_string()),
                                            on_click: move |_| last_action.set("Edit -> Cut".to_string()),
                                        }
                                        MenubarItem {
                                            label: Some("Copy SHA-256 Fingerprint".to_string()),
                                            shortcut: Some("Ctrl+C".to_string()),
                                            on_click: move |_| last_action.set("Edit -> Copy Fingerprint".to_string()),
                                        }
                                        MenubarItem {
                                            label: Some("Paste".to_string()),
                                            shortcut: Some("Ctrl+V".to_string()),
                                            on_click: move |_| last_action.set("Edit -> Paste".to_string()),
                                        }
                                    }
                                }

                                // View Menu with Checkbox states
                                MenubarMenu {
                                    id: Some("view".to_string()),
                                    MenubarTrigger { "View" }
                                    MenubarContent {
                                        MenubarItem {
                                            label: Some("Debug Terminal".to_string()),
                                            checked: Some(show_terminal()),
                                            shortcut: Some("Ctrl+`".to_string()),
                                            on_click: move |_| {
                                                let next = !show_terminal();
                                                show_terminal.set(next);
                                                last_action.set(format!("View -> Toggle Terminal ({next})"));
                                            },
                                        }
                                        MenubarItem {
                                            label: Some("Network Latency Metrics".to_string()),
                                            checked: Some(show_metrics()),
                                            on_click: move |_| {
                                                let next = !show_metrics();
                                                show_metrics.set(next);
                                                last_action.set(format!("View -> Toggle Metrics ({next})"));
                                            },
                                        }
                                        MenubarItem {
                                            label: Some("Code Minimap".to_string()),
                                            checked: Some(show_minimap()),
                                            on_click: move |_| {
                                                let next = !show_minimap();
                                                show_minimap.set(next);
                                                last_action.set(format!("View -> Toggle Minimap ({next})"));
                                            },
                                        }
                                    }
                                }

                                // Security Menu
                                MenubarMenu {
                                    id: Some("security".to_string()),
                                    MenubarTrigger { "Security" }
                                    MenubarContent {
                                        MenubarItem {
                                            label: Some("Generate ML-KEM Keypair".to_string()),
                                            icon: Some(crate::phosphor::phosphor(IconKind::Key)),
                                            on_click: move |_| last_action.set("Security -> Generate ML-KEM Keys".to_string()),
                                        }
                                        MenubarItem {
                                            label: Some("Verify HSM Integrity".to_string()),
                                            icon: Some(crate::phosphor::phosphor(IconKind::ShieldCheck)),
                                            on_click: move |_| last_action.set("Security -> Verify HSM".to_string()),
                                        }
                                        MenubarSeparator {}
                                        MenubarItem {
                                            label: Some("Revoke Peer Authorization".to_string()),
                                            disabled: true,
                                            on_click: move |_| last_action.set("Security -> Revoke".to_string()),
                                        }
                                    }
                                }
                            }

                            // Command search bar positioned immediately below
                            div { class: "px-4 py-2 bg-black/60 border-b border-white/[0.06] flex items-center justify-between",
                                div { class: "px-2.5 py-1 rounded bg-white/[0.04] border border-white/[0.06] text-[11px] font-mono text-zinc-400 flex items-center space-x-2 cursor-pointer hover:bg-white/[0.06] transition-colors",
                                    RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Search), size: 12 }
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

                                div { class: "grid grid-cols-1 md:grid-cols-3 gap-3 text-[11px]",
                                    div { class: "p-3 rounded bg-white/[0.02] border border-white/[0.04] flex items-center justify-between",
                                        span { class: "text-zinc-400", "Terminal:" }
                                        span { class: if show_terminal() { "sd-text-accent font-bold" } else { "text-zinc-600" }, if show_terminal() { "ACTIVE" } else { "HIDDEN" } }
                                    }
                                    div { class: "p-3 rounded bg-white/[0.02] border border-white/[0.04] flex items-center justify-between",
                                        span { class: "text-zinc-400", "Mesh Metrics:" }
                                        span { class: if show_metrics() { "sd-text-accent font-bold" } else { "text-zinc-600" }, if show_metrics() { "ACTIVE" } else { "HIDDEN" } }
                                    }
                                    div { class: "p-3 rounded bg-white/[0.02] border border-white/[0.04] flex items-center justify-between",
                                        span { class: "text-zinc-400", "Minimap:" }
                                        span { class: if show_minimap() { "sd-text-accent font-bold" } else { "text-zinc-600" }, if show_minimap() { "ACTIVE" } else { "HIDDEN" } }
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