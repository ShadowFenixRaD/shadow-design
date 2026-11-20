use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn AlertDialogPage() -> Element {
    let mut is_danger_open = use_signal(|| false);
    let mut is_info_open = use_signal(|| false);
    let mut feedback = use_signal(|| "Waiting for user action...".to_string());

    let props = vec![
        PropRow {
            name: "opened",
            r#type: "Option<Signal<bool>>",
            default: "None",
            description: "Optional reactive signal controlling confirmation dialog visibility (uncontrolled if omitted)",
        },
        PropRow {
            name: "title",
            r#type: "String",
            default: "\"\"",
            description: "Alert title describing the operation",
        },
        PropRow {
            name: "description",
            r#type: "String",
            default: "\"\"",
            description: "Clear explanation of the action and its consequences",
        },
        PropRow {
            name: "confirm_label",
            r#type: "Option<String>",
            default: "None",
            description: "Optional label for the primary confirm button (defaults to locale \"Confirm\")",
        },
        PropRow {
            name: "cancel_label",
            r#type: "Option<String>",
            default: "None",
            description: "Optional label for the secondary cancel button (defaults to locale \"Cancel\")",
        },
        PropRow {
            name: "is_destructive",
            r#type: "bool",
            default: "true",
            description: "If true, applies the crimson danger palette and alert icon",
        },
        PropRow {
            name: "on_confirm",
            r#type: "Option<EventHandler<()>>",
            default: "None",
            description: "Callback triggered when the confirm button is pressed",
        },
    ];

    let code_snippet = r#"let mut opened = use_signal(|| false);

Button {
    variant: ButtonVariant::Destructive,
    onclick: move |_| opened.set(true),
    "Delete Repository"
}

AlertDialog {
    opened: opened,
    title: "Are you absolutely sure?".to_string(),
    description: "This action cannot be undone. The repository and all associated branches will be permanently removed from the servers.".to_string(),
    confirm_label: "Delete permanently".to_string(),
    cancel_label: "Cancel operation".to_string(),
    is_destructive: true,
    on_confirm: move |_| println!("Repository deleted!"),
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "AlertDialog / ConfirmDialog" }
                Text { dimmed: true, size: TextSize::Sm, "Blocking dialog window with backdrop and focus trapping for critical, destructive confirmations or irreversible decision prompts." }
            }

            FeatureBanner { feature_name: "alert_dialog" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-12 rounded-xl sd-surface border border-white/[0.08] flex flex-col items-center justify-center gap-6 text-center shadow-inner",
                        p { class: "text-xs text-zinc-400 max-w-sm",
                            "Choose one of the actions below to test AlertDialog behavior in destructive or confirmation mode."
                        }

                        div { class: "flex items-center gap-4 flex-wrap justify-center",
                            Button {
                                variant: ButtonVariant::Destructive,
                                left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Trash2), size: 15 } },
                                onclick: move |_| is_danger_open.set(true),
                                "Destructive Action (Danger)"
                            }
                            Button {
                                variant: ButtonVariant::Primary,
                                left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::CheckCircle), size: 15 } },
                                onclick: move |_| is_info_open.set(true),
                                "Standard Action (Confirm)"
                            }
                        }

                        div { class: "p-3 rounded-lg bg-white/[0.02] border border-white/[0.06] flex items-center gap-2 text-xs font-mono text-zinc-400",
                            RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Info), size: 14 }
                            span { "Feedback: " }
                            span { class: "text-zinc-200 font-semibold", "{feedback}" }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }

            // Destructive Dialog
            AlertDialog {
                opened: is_danger_open,
                title: "Permanently delete resource?".to_string(),
                description: "This action is irreversible. All associated data, including backups and cryptographic credentials, will be permanently erased from the cluster nodes.".to_string(),
                confirm_label: "Delete Forever".to_string(),
                cancel_label: "Cancel".to_string(),
                is_destructive: true,
                on_confirm: move |_| feedback.set("Resource deletion confirmed!".to_string()),
                on_cancel: move |_| feedback.set("Deletion operation cancelled.".to_string()),
            }

            // Standard Confirmation Dialog
            ConfirmDialog {
                opened: is_info_open,
                title: "Publish new release v0.5.0?".to_string(),
                description: "The new shadow-design package version will be pushed to crates.io and docs.rs documentation will be generated automatically.".to_string(),
                confirm_label: "Publish Release".to_string(),
                cancel_label: "Keep Editing".to_string(),
                is_destructive: false,
                icon: Some(IconKind::CheckCircle),
                on_confirm: move |_| feedback.set("Release v0.5.0 published successfully!".to_string()),
                on_cancel: move |_| feedback.set("Publication postponed.".to_string()),
            }
        }
    }
}