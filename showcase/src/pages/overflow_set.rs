use shadow_icons::*;
use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn OverflowSetPage() -> Element {
    let mut last_action = use_signal(|| "None".to_string());
    let mut limit = use_signal(|| 4usize);

    let toolbar_actions = vec![
        ToolbarAction::new("new", "New File").with_icon(IconKind::Plus),
        ToolbarAction::new("edit", "Edit").with_icon(IconKind::Sparkles),
        ToolbarAction::new("copy", "Copy").with_icon(IconKind::Copy),
        ToolbarAction::new("share", "Share").with_icon(IconKind::Share2),
        ToolbarAction::new("download", "Download").with_icon(IconKind::Download),
        ToolbarAction::new("trash", "Delete").with_icon(IconKind::Trash2).with_danger(true),
    ];

    let props = vec![
        PropRow {
            name: "items",
            r#type: "Vec<ToolbarAction>",
            default: "-",
            description: "Complete list of available actions in the toolbar",
        },
        PropRow {
            name: "max_visible",
            r#type: "Option<usize>",
            default: "Some(4)",
            description: "Maximum number of visible buttons before collapsing into a dropdown menu",
        },
        PropRow {
            name: "overflow_button_label",
            r#type: "String",
            default: "\"More actions\"",
            description: "Tooltip and accessibility label for the ellipsis overflow button",
        },
        PropRow {
            name: "on_action",
            r#type: "Option<EventHandler<String>>",
            default: "None",
            description: "Callback invoked with the clicked action ID (visible or in menu)",
        },
    ];

    let code_snippet = r#"ResponsiveToolbar {
    items: toolbar_actions,
    max_visible: Some(4),
    on_action: move |id| println!("Action: {id}"),
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "OverflowSet / ResponsiveToolbar" }
                Text { dimmed: true, size: TextSize::Sm, "Intelligent toolbar ensuring zero visual overflow by automatically moving excess actions into an overflow dropdown menu (•••)." }
            }

            FeatureBanner { feature_name: "overflow_set" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "flex flex-col gap-6 w-full p-6 rounded-2xl bg-zinc-950/70 border border-white/[0.08]",
                        div { class: "flex items-center gap-3 text-xs font-mono text-zinc-400",
                            span { "Visible buttons:" }
                            for val in [2, 3, 4, 5] {
                                {
                                    let is_active = limit() == val;
                                    let btn_cls = if is_active {
                                        "sd-btn--primary-custom sd-border-accent font-bold"
                                    } else {
                                        "bg-white/[0.03] border-white/10 text-zinc-300 hover:bg-white/[0.08]"
                                    };
                                    rsx! {
                                        button {
                                            key: "{val}",
                                            r#type: "button",
                                            class: "px-2.5 py-1 rounded-md border {btn_cls} transition-colors cursor-pointer",
                                            onclick: move |_| limit.set(val),
                                            "{val}"
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "p-4 rounded-xl bg-black/50 border border-white/[0.06] flex items-center justify-between",
                            OverflowSet {
                                items: toolbar_actions,
                                max_visible: Some(limit()),
                                on_action: move |id: String| {
                                    last_action.set(id);
                                },
                            }
                        }

                        div { class: "p-3 rounded-xl bg-white/[0.02] border border-white/[0.06] text-xs font-mono text-zinc-400 flex items-center justify-between",
                            span { "Last executed action:" }
                            span { class: "sd-text-accent font-bold", "{last_action()}" }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}
