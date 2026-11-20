use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn RichTextPage() -> Element {
    let editor_value = use_signal(|| {
        "# Document Title\n\nThis is a formatted paragraph with **Shadow Design**.\n\n- List item 1\n- List item 2\n\n> Featured quote\n\n```rust\nfn hello() {\n    println!(\"Hello World\");\n}\n```".to_string()
    });

    let props = vec![
        PropRow {
            name: "value",
            r#type: "Option<Signal<String>>",
            default: "None",
            description: "Optional two-way reactive signal synced bidirectionally with Markdown and WYSIWYG views",
        },
        PropRow {
            name: "placeholder",
            r#type: "Option<String>",
            default: "None (locale.rte_placeholder)",
            description: "Placeholder text displayed when the editor is empty",
        },
        PropRow {
            name: "editable",
            r#type: "bool",
            default: "true",
            description: "Enables or disables direct text editing",
        },
        PropRow {
            name: "sticky_toolbar",
            r#type: "bool",
            default: "true",
            description: "Keeps the toolbar anchored at the top during scrolling",
        },
        PropRow {
            name: "show_toolbar",
            r#type: "bool",
            default: "true",
            description: "Controls visibility of the formatting toolbar",
        },
        PropRow {
            name: "toolbar",
            r#type: "Option<Element>",
            default: "None",
            description: "Optional custom toolbar Element replacing the default RichTextToolbar",
        },
        PropRow {
            name: "mode",
            r#type: "Option<RichTextMode>",
            default: "None (Wysiwyg)",
            description: "Initial view mode: Wysiwyg, Markdown, or Split",
        },
        PropRow {
            name: "min_height",
            r#type: "Option<String>",
            default: "None (\"240px\")",
            description: "Minimum CSS height for the editing surface",
        },
        PropRow {
            name: "on_change",
            r#type: "Option<EventHandler<String>>",
            default: "None",
            description: "Callback invoked whenever Markdown content changes",
        },
    ];

    let code_snippet = r##"let editor_value = use_signal(|| "# Title".to_string());

// Default toolbar includes Bold, Italic, Underline, Strikethrough, Highlight,
// ClearFormat, H1-H3, Blockquote, Bullet/Ordered Lists, CodeBlock, Table, Link, Image
// plus WYSIWYG / Markdown / Split mode switcher with bidirectional Markdown sync.
RichTextEditor {
    value: editor_value,
    placeholder: "Write documentation...".to_string(),
    sticky_toolbar: true,
    mode: RichTextMode::Split,
}"##
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "RichTextEditor" }
                Text { dimmed: true, size: TextSize::Sm, "Rich text editor with bidirectional WYSIWYG and Markdown sync (Visual, Markdown, Split), full formatting toolbar (including Underline, Strikethrough, Highlight, Clear Formatting, Tables, Links, and Images), and composable custom toolbar support." }
            }

            FeatureBanner { feature_name: "rich_text" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-4",
                        div { class: "w-full p-4 rounded-2xl bg-zinc-950/70 border border-white/[0.08] shadow-inner",
                            RichTextEditor {
                                value: editor_value,
                                placeholder: "Type something or use the toolbar...".to_string(),
                                min_height: Some("260px".to_string()),
                            }
                        }
                        div { class: "p-4 rounded-xl sd-surface border border-white/[0.08] space-y-2",
                            span { class: "text-xs font-mono text-zinc-400 uppercase", "Live Markdown Sync Output:" }
                            pre { class: "text-xs font-mono text-zinc-300 overflow-x-auto",
                                code { "{editor_value}" }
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
