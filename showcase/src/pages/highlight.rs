use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn HighlightPage() -> Element {
    let query = use_signal(|| "shadow".to_string());
    let mut case_sensitive = use_signal(|| false);
    let sample_text = "Shadow Design is a modular component suite for Dioxus 0.7. The Shadow architecture delivers tactile micro-interactions, zero bloat, and cyberpunk styling.";

    let props = vec![
        PropRow {
            name: "text",
            r#type: "String",
            default: "-",
            description: "Source input text to search for matching fragments",
        },
        PropRow {
            name: "query",
            r#type: "String",
            default: "-",
            description: "Term or token to highlight inside the string",
        },
        PropRow {
            name: "case_sensitive",
            r#type: "bool",
            default: "false",
            description: "Se true, distingue tra caratteri maiuscoli e minuscoli nel matching",
        },
        PropRow {
            name: "highlight_color",
            r#type: "Option<String>",
            default: "None",
            description: "Custom background color for the <mark> marker",
        },
        PropRow {
            name: "highlight_class",
            r#type: "String",
            default: "\"\"",
            description: "Classi CSS applicate all'elemento <mark>",
        },
    ];

    let code_snippet = r#"Highlight {
    text: "Shadow Design per Dioxus 0.7".to_string(),
    query: "Shadow".to_string(),
    case_sensitive: false,
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Highlight" }
                Text { dimmed: true, size: TextSize::Sm, "Visually highlights text occurrences or search queries via built-in <mark> tags with case-insensitive matching and high-contrast styling." }
            }

            FeatureBanner { feature_name: "highlight" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] flex flex-col gap-6 shadow-inner",
                        div { class: "flex items-center gap-4 flex-wrap",
                            div { class: "flex-1 min-w-[200px]",
                                TextInput {
                                    value: query,
                                    placeholder: "Search in text...",
                                }
                            }
                            button {
                                r#type: "button",
                                class: format!("px-3 py-1.5 text-xs font-mono rounded-lg border transition-all cursor-pointer {}", if case_sensitive() { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                onclick: move |_| case_sensitive.toggle(),
                                "Case Sensitive"
                            }
                        }

                        div { class: "p-5 rounded-lg bg-white/[0.02] border border-white/[0.06]",
                            p { class: "text-sm text-zinc-300 leading-relaxed font-sans",
                                Highlight {
                                    text: sample_text.to_string(),
                                    query: query(),
                                    case_sensitive: case_sensitive(),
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