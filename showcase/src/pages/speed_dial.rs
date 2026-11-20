use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn SpeedDialPage() -> Element {
    let mut selected_direction = use_signal(|| SpeedDialDirection::Up);
    let mut last_action = use_signal(|| "No action selected".to_string());

    let props = vec![
        PropRow {
            name: "icon",
            r#type: "IconKind",
            default: "IconKind::Plus",
            description: "Primary icon displayed on the circular FAB trigger",
        },
        PropRow {
            name: "active_icon",
            r#type: "Option<IconKind>",
            default: "None",
            description: "Optional icon shown when open (otherwise rotates the primary icon)",
        },
        PropRow {
            name: "direction",
            r#type: "SpeedDialDirection",
            default: "SpeedDialDirection::Up",
            description: "Fan-out direction for secondary action buttons (Up, Down, Left, Right)",
        },
        PropRow {
            name: "opened",
            r#type: "Option<Signal<bool>>",
            default: "None",
            description: "Optional external signal controlling the open/closed state",
        },
        PropRow {
            name: "close_on_action",
            r#type: "bool",
            default: "true",
            description: "Closes the speed dial automatically when an action is clicked",
        },
        PropRow {
            name: "close_on_click_outside",
            r#type: "bool",
            default: "true",
            description: "Closes the speed dial when clicking outside the backdrop",
        },
        PropRow {
            name: "fixed",
            r#type: "bool",
            default: "false",
            description: "Pins the button to the bottom-right corner of the viewport",
        },
        PropRow {
            name: "SpeedDialAction",
            r#type: "Component",
            default: "-",
            description: "Secondary action button with icon, floating label, and onclick callback",
        },
        PropRow {
            name: "Fab",
            r#type: "Component",
            default: "-",
            description: "Standalone circular Floating Action Button",
        },
    ];

    let code_snippet = r#"SpeedDial {
    direction: SpeedDialDirection::Up,
    icon: IconKind::Plus,
    SpeedDialAction {
        icon: IconKind::Send,
        label: Some("Send message".to_string()),
        onclick: move |_| println!("Send"),
    }
    SpeedDialAction {
        icon: IconKind::Paperclip,
        label: Some("Attach file".to_string()),
        onclick: move |_| println!("Attach"),
    }
    SpeedDialAction {
        icon: IconKind::Share2,
        label: Some("Share link".to_string()),
        onclick: move |_| println!("Share"),
    }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "SpeedDial & FloatingActionButton (FAB)" }
                Text { dimmed: true, size: TextSize::Sm, "Primary circular action button with optical rotation and linear/radial expansion animation for related secondary actions." }
            }

            FeatureBanner { feature_name: "speed_dial" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-12 rounded-xl sd-surface border border-white/[0.08] flex flex-col items-center justify-center gap-8 shadow-inner min-h-[360px]",
                        div { class: "flex items-center gap-2 flex-wrap justify-center",
                            span { class: "text-xs text-zinc-400 mr-2 font-mono", "Direction:" }
                            button {
                                r#type: "button",
                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}", if *selected_direction.read() == SpeedDialDirection::Up { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                onclick: move |_| selected_direction.set(SpeedDialDirection::Up),
                                "Up"
                            }
                            button {
                                r#type: "button",
                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}", if *selected_direction.read() == SpeedDialDirection::Down { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                onclick: move |_| selected_direction.set(SpeedDialDirection::Down),
                                "Down"
                            }
                            button {
                                r#type: "button",
                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}", if *selected_direction.read() == SpeedDialDirection::Left { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                onclick: move |_| selected_direction.set(SpeedDialDirection::Left),
                                "Left"
                            }
                            button {
                                r#type: "button",
                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}", if *selected_direction.read() == SpeedDialDirection::Right { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                onclick: move |_| selected_direction.set(SpeedDialDirection::Right),
                                "Right"
                            }
                        }

                        div { class: "relative p-8 rounded-xl bg-white/[0.02] border border-white/[0.06] flex items-center justify-center min-w-[280px] min-h-[220px]",
                            SpeedDial {
                                direction: *selected_direction.read(),
                                icon: IconKind::Plus,
                                SpeedDialAction {
                                    icon: IconKind::Send,
                                    label: Some("New message".to_string()),
                                    onclick: move |_| last_action.set("Action: New message".to_string()),
                                }
                                SpeedDialAction {
                                    icon: IconKind::Paperclip,
                                    label: Some("Attach document".to_string()),
                                    onclick: move |_| last_action.set("Action: Attach document".to_string()),
                                }
                                SpeedDialAction {
                                    icon: IconKind::Share2,
                                    label: Some("Share resource".to_string()),
                                    onclick: move |_| last_action.set("Action: Share resource".to_string()),
                                }
                            }
                        }

                        div { class: "p-3 rounded-lg bg-white/[0.02] border border-white/[0.06] flex items-center gap-2 text-xs font-mono text-zinc-400",
                            RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Sparkles), size: 14 }
                            span { "Last action executed: " }
                            span { class: "sd-text-accent-bright font-semibold", "{last_action}" }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }

            // Fixed floating SpeedDial demo pinned to the bottom-right corner
            SpeedDial {
                fixed: true,
                direction: SpeedDialDirection::Up,
                icon: IconKind::Plus,
                SpeedDialAction {
                    icon: IconKind::Send,
                    label: Some("Send message".to_string()),
                    onclick: move |_| last_action.set("Floating FAB: Send message".to_string()),
                }
                SpeedDialAction {
                    icon: IconKind::Paperclip,
                    label: Some("Attach document".to_string()),
                    onclick: move |_| last_action.set("Floating FAB: Attach document".to_string()),
                }
                SpeedDialAction {
                    icon: IconKind::Share2,
                    label: Some("Share resource".to_string()),
                    onclick: move |_| last_action.set("Floating FAB: Share resource".to_string()),
                }
            }
        }
    }
}