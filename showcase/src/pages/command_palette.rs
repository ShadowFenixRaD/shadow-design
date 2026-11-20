use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn CommandPalettePage() -> Element {
    let mut opened = use_signal(|| false);
    let mut last_selected = use_signal(|| "No action selected".to_string());


    let actions = vec![
        CommandAction::new("home", "Go to Home")
            .with_description("Return to the Shadow Design main overview")
            .with_category("Navigation")
            .with_shortcut("Ctrl+H")
            .with_icon(IconKind::Terminal)
            .with_keywords(["dashboard", "home"]),
        CommandAction::new("buttons", "Button Showcase")
            .with_description("Explore button variants, glow, and sizes")
            .with_category("Navigation")
            .with_shortcut("Ctrl+B")
            .with_icon(IconKind::Box)
            .with_keywords(["button", "cta"]),
        CommandAction::new("theme_dark", "Ultraviolet Shadow Preset")
            .with_description("Activate the default fluorescent violet theme")
            .with_category("Themes & Appearance")
            .with_icon(IconKind::Palette)
            .with_keywords(["violet", "dark", "neon"]),
        CommandAction::new("theme_crimson", "Crimson Phoenix Preset")
            .with_description("Activate the crimson phoenix palette")
            .with_category("Themes & Appearance")
            .with_icon(IconKind::Flame)
            .with_keywords(["red", "crimson"]),
        CommandAction::new("copy_link", "Copy Share Link")
            .with_description("Copy the documentation URL to the clipboard")
            .with_category("Actions")
            .with_shortcut("Ctrl+C")
            .with_icon(IconKind::Share2)
            .with_keywords(["clipboard", "share"]),
        CommandAction::new("settings", "Studio Settings")
            .with_description("Configure layout, Geist font, and radius scale")
            .with_category("System")
            .with_shortcut("Ctrl+,")
            .with_icon(IconKind::Settings)
            .with_keywords(["preferences", "config"]),
    ];

    let props = vec![
        PropRow {
            name: "opened",
            r#type: "Option<Signal<bool>>",
            default: "None",
            description: "Optional reactive signal controlling modal visibility (uncontrolled if omitted)",
        },
        PropRow {
            name: "actions",
            r#type: "Vec<CommandAction>",
            default: "vec![]",
            description: "List of available actions with titles, descriptions, categories, and icons",
        },
        PropRow {
            name: "placeholder",
            r#type: "Option<String>",
            default: "None",
            description: "Optional placeholder text for the quick search input (defaults to locale)",
        },
        PropRow {
            name: "on_select",
            r#type: "Option<EventHandler<CommandAction>>",
            default: "None",
            description: "Callback triggered when confirming an action via click or Enter",
        },
        PropRow {
            name: "close_on_select",
            r#type: "bool",
            default: "true",
            description: "Whether to automatically close the modal after selecting an item",
        },
    ];

    let code_snippet = r#"let mut opened = use_signal(|| false);

CommandPalette {
    opened: opened,
    actions: vec![
        CommandAction::new("home", "Go to Home")
            .with_category("Navigation")
            .with_shortcut("Ctrl+H")
            .with_icon(IconKind::Terminal),
        CommandAction::new("theme", "Switch Theme")
            .with_category("Appearance")
            .with_icon(IconKind::Palette),
    ],
    on_select: move |action: CommandAction| {
        println!("Executing action: {}", action.title);
    },
}"#
    .to_string();

    let actions_for_palette = actions.clone();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "CommandPalette (Spotlight)" }
                Text { dimmed: true, size: TextSize::Sm, "High-efficiency keyboard-driven universal search and navigation modal with category grouping and fuzzy matching." }
            }

            FeatureBanner { feature_name: "command_palette" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] flex flex-col items-center justify-center gap-6 shadow-inner",
                        p { class: "text-xs text-zinc-400 font-mono text-center max-w-md",
                            "Press Ctrl+K on your keyboard or click the button below. Navigate with ↑/↓ arrows, press Enter to confirm, and Esc to close."
                        }

                        div { class: "flex items-center gap-3",
                            button {
                                id: "sd-command-palette-demo-trigger",
                                r#type: "button",
                                class: "sd-btn sd-btn--primary sd-btn--md flex items-center gap-2",
                                onclick: move |_| {
                                    let cur = *opened.read();
                                    opened.set(!cur);
                                },
                                RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Search), size: 16 }
                                "Open Command Palette"
                            }
                            div { class: "flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-white/[0.08] bg-zinc-950/80 text-xs font-mono",
                                Kbd { "Ctrl" }
                                span { class: "text-zinc-500", "+" }
                                Kbd { "K" }
                            }
                        }

                        div { class: "p-3 rounded-lg border border-white/[0.06] bg-zinc-950/60 text-xs font-mono flex items-center gap-3",
                            span { class: "text-zinc-500", "Last executed action:" }
                            span { class: "sd-text-accent-bright font-bold", "{last_selected()}" }
                        }

                        CommandPalette {
                            opened: opened,
                            actions: actions_for_palette,
                            on_select: move |action: CommandAction| {
                                last_selected.set(format!("{} (ID: {})", action.title, action.id));
                            },
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}