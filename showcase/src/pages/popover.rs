use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn PopoverPage() -> Element {
    let mut opened = use_signal(|| false);
    let mut selected_pos = use_signal(|| PopoverPosition::Bottom);
    let with_arrow = use_signal(|| true);

    let props = vec![
        PropRow {
            name: "opened",
            r#type: "Signal<bool>",
            default: "-",
            description: "Reactive signal controlling the opening and closing of the floating panel",
        },
        PropRow {
            name: "position",
            r#type: "PopoverPosition",
            default: "PopoverPosition::Bottom",
            description: "12 supported positions (Top/Bottom/Left/Right with Start/Center/End)",
        },
        PropRow {
            name: "with_arrow",
            r#type: "bool",
            default: "true",
            description: "Shows or hides the indicator arrow coordinated with the specular border",
        },
        PropRow {
            name: "close_on_escape",
            r#type: "bool",
            default: "true",
            description: "Automatically closes the popover upon pressing the Escape key",
        },
        PropRow {
            name: "close_on_click_outside",
            r#type: "bool",
            default: "true",
            description: "Closes the popover upon clicking outside the panel",
        },
    ];

    let code_snippet = r#"let mut opened = use_signal(|| false);

Popover {
    opened: opened,
    position: PopoverPosition::Bottom,
    with_arrow: true,
    PopoverTrigger {
        Button {
            variant: ButtonVariant::Primary,
            "Open Popover"
        }
    }
    PopoverDropdown {
        div { class: "space-y-3",
            h4 { class: "font-semibold text-sm text-white", "Quick Configuration" }
            p { class: "text-xs text-zinc-400", "Anchored floating panel with arrow and click-outside dismiss." }
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Sm,
                onclick: move |_| opened.set(false),
                "Save and Close"
            }
        }
    }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Popover" }
                Text { dimmed: true, size: TextSize::Sm, "Contextual floating panel anchored to trigger elements with 12 alignments, optical arrow, elevated z-index, and WAI-ARIA dismiss." }
            }

            FeatureBanner { feature_name: "popover" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-8 py-24 rounded-xl sd-surface border border-white/[0.08] flex flex-col items-center justify-center gap-6 shadow-inner min-h-[460px]",
                        div { class: "flex items-center gap-2 flex-wrap justify-center",
                            span { class: "text-xs text-zinc-400 mr-2 font-mono", "Position:" }
                            button {
                                r#type: "button",
                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}", if *selected_pos.read() == PopoverPosition::Top { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                onclick: move |_| selected_pos.set(PopoverPosition::Top),
                                "Top"
                            }
                            button {
                                r#type: "button",
                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}", if *selected_pos.read() == PopoverPosition::Bottom { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                onclick: move |_| selected_pos.set(PopoverPosition::Bottom),
                                "Bottom"
                            }
                            button {
                                r#type: "button",
                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}", if *selected_pos.read() == PopoverPosition::Left { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                onclick: move |_| selected_pos.set(PopoverPosition::Left),
                                "Left"
                            }
                            button {
                                r#type: "button",
                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}", if *selected_pos.read() == PopoverPosition::Right { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                onclick: move |_| selected_pos.set(PopoverPosition::Right),
                                "Right"
                            }
                        }

                        div { class: "py-12 flex justify-center w-full",
                            Popover {
                                opened: opened,
                                position: *selected_pos.read(),
                                with_arrow: with_arrow(),
                                PopoverTrigger {
                                    Button {
                                        variant: ButtonVariant::Primary,
                                        "Open Popover"
                                    }
                                }
                                PopoverDropdown {
                                    div { class: "space-y-3 p-1 min-w-[200px]",
                                        div { class: "flex items-center justify-between pb-2 border-b border-white/[0.06]",
                                            h4 { class: "font-semibold text-xs text-white uppercase tracking-wider", "Popover Panel" }
                                            Badge { label: "Active".to_string(), variant: BadgeVariant::Success }
                                        }
                                        p { class: "text-xs text-zinc-400 leading-relaxed", "This floating panel is anchored precisely to the trigger element with automatic positioning and arrow alignment." }
                                        div { class: "pt-2 flex justify-end gap-2",
                                            Button {
                                                variant: ButtonVariant::Secondary,
                                                size: ButtonSize::Sm,
                                                onclick: move |_| opened.set(false),
                                                "Close"
                                            }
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
