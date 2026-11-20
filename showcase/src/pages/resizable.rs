use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_design::resizable::ResizableDirection;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn ResizablePage() -> Element {
    let mut current_direction = use_signal(|| ResizableDirection::Horizontal);
    let mut panel_1_size = use_signal(|| 35.0);
    let mut panel_2_size = use_signal(|| 65.0);

    let props = vec![
        PropRow {
            name: "ResizablePanelGroup",
            r#type: "Component",
            default: "-",
            description: "Flex container managing split direction (Horizontal or Vertical)",
        },
        PropRow {
            name: "direction",
            r#type: "ResizableDirection",
            default: "Horizontal",
            description: "Split orientation (Horizontal or Vertical)",
        },
        PropRow {
            name: "on_resize",
            r#type: "Option<EventHandler<f64>>",
            default: "None",
            description: "Callback invoked in real-time during dragging with percentage",
        },
        PropRow {
            name: "ResizablePanel",
            r#type: "Component",
            default: "-",
            description: "Panel with percentage default_size, min_size, and max_size",
        },
        PropRow {
            name: "ResizableHandle",
            r#type: "Component",
            default: "-",
            description: "Draggable divider handle with optional grip icon",
        },
    ];

    let code_snippet = r#"ResizablePanelGroup {
    direction: ResizableDirection::Horizontal,
    on_resize: move |pct| println!("Panel 1 size: {pct:.1}%"),
    ResizablePanel { default_size: 35.0, min_size: 20.0, max_size: 70.0,
        div { "Navigation sidebar" }
    }
    ResizableHandle { with_handle: true }
    ResizablePanel { default_size: 65.0, min_size: 30.0,
        div { "Main workspace area" }
    }
}"#
    .to_string();

    let is_horiz = *current_direction.read() == ResizableDirection::Horizontal;

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Resizable (SplitPane)" }
                Text { dimmed: true, size: TextSize::Sm, "Resizable split panels with tactile grip handle for horizontal or vertical split layouts." }
            }

            FeatureBanner { feature_name: "resizable" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] flex flex-col gap-6 shadow-inner",
                        div { class: "flex items-center gap-3",
                            span { class: "text-xs font-mono text-zinc-400 font-semibold", "Split Direction:" }
                            button {
                                r#type: "button",
                                class: format!("px-3 py-1.5 text-xs font-mono rounded-lg border transition-all cursor-pointer font-semibold {}", if is_horiz { "bg-white/[0.08] sd-text-accent-bright sd-border-accent shadow-sm" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.08]" }),
                                onclick: move |_| {
                                    current_direction.set(ResizableDirection::Horizontal);
                                    panel_1_size.set(35.0);
                                    panel_2_size.set(65.0);
                                },
                                "Horizontal"
                            }
                            button {
                                r#type: "button",
                                class: format!("px-3 py-1.5 text-xs font-mono rounded-lg border transition-all cursor-pointer font-semibold {}", if !is_horiz { "bg-white/[0.08] sd-text-accent-bright sd-border-accent shadow-sm" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.08]" }),
                                onclick: move |_| {
                                    current_direction.set(ResizableDirection::Vertical);
                                    panel_1_size.set(35.0);
                                    panel_2_size.set(65.0);
                                },
                                "Vertical"
                            }
                        }

                        div { class: "h-[320px] rounded-xl border border-white/[0.1] bg-black/60 overflow-hidden",
                            ResizablePanelGroup {
                                direction: *current_direction.read(),
                                on_resize: move |pct: f64| {
                                    panel_1_size.set(pct);
                                    panel_2_size.set(100.0 - pct);
                                },
                                ResizablePanel {
                                    default_size: 35.0,
                                    min_size: 20.0,
                                    max_size: 70.0,
                                    div { class: "p-6 h-full flex flex-col justify-between bg-zinc-950/80 border-r border-white/[0.06]",
                                        div { class: "space-y-3",
                                            h4 { class: "text-xs font-mono font-semibold text-zinc-300 uppercase tracking-wider", "Panel One" }
                                            p { class: "text-xs text-zinc-400", "Navigation sidebar or directory tree with adjustable width." }
                                        }
                                        div { class: "text-[11px] font-mono sd-text-accent font-bold",
                                            "Size: {panel_1_size():.1}%"
                                        }
                                    }
                                }
                                ResizableHandle {
                                    with_handle: true,
                                }
                                ResizablePanel {
                                    default_size: 65.0,
                                    min_size: 30.0,
                                    div { class: "p-6 h-full flex flex-col justify-between bg-black/40",
                                        div { class: "space-y-3",
                                            h4 { class: "text-xs font-mono font-semibold text-zinc-300 uppercase tracking-wider", "Panel Two (Workspace)" }
                                            p { class: "text-xs text-zinc-400", "Main editor or preview content canvas reacting to split adjustments." }
                                        }
                                        div { class: "text-[11px] font-mono text-cyan-300 font-bold",
                                            "Size: {panel_2_size():.1}%"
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
