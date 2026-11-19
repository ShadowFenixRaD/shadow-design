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
            r#type: "Signal<String>",
            default: "-",
            description: "Reactive signal containing Markdown or HTML text",
        },
        PropRow {
            name: "placeholder",
            r#type: "String",
            default: "\"Write content here...\"",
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
            name: "mode",
            r#type: "Option<RichTextMode>",
            default: "Some(RichTextMode::Wysiwyg)",
            description: "Initial display mode (Wysiwyg, Markdown, Split)",
        },
    ];

    let code_snippet = r##"let editor_value = use_signal(|| "# Title".to_string());

RichTextEditor {
    value: editor_value,
    placeholder: "Write documentation...".to_string(),
    sticky_toolbar: true,
}"##
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "RichTextEditor" }
                Text { dimmed: true, size: TextSize::Sm, "Rich text editor with dual WYSIWYG + Markdown engine, modular composable toolbar, and zero external JavaScript dependencies." }
            }

            FeatureBanner { feature_name: "rich_text" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "w-full p-4 rounded-2xl bg-zinc-950/70 border border-white/[0.08] shadow-inner",
                        RichTextEditor {
                            value: editor_value,
                            placeholder: "Type something or use the toolbar...".to_string(),
                            min_height: Some("260px".to_string()),
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}
