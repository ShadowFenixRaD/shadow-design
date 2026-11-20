use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn NotificationsPage() -> Element {
    let mut notify = use_notification();

    let props = vec![
        PropRow {
            name: "NotificationProvider",
            r#type: "Component",
            default: "-",
            description: "Wraps the Dioxus tree and manages toast rendering and queue",
        },
        PropRow {
            name: "use_notification()",
            r#type: "Hook -> NotificationHandle",
            default: "-",
            description: "Provides handle to show, dismiss, or clear notifications from any component",
        },
        PropRow {
            name: "show(msg, variant)",
            r#type: "Method -> usize",
            default: "-",
            description: "Creates a toast notification with specified variant and returns its unique ID",
        },
        PropRow {
            name: "show_with_title(t, msg, variant)",
            r#type: "Method -> usize",
            default: "-",
            description: "Creates a toast notification with highlighted title",
        },
        PropRow {
            name: "dismiss(id)",
            r#type: "Method",
            default: "-",
            description: "Removes a specific notification from active queue",
        },
        PropRow {
            name: "clear()",
            r#type: "Method",
            default: "-",
            description: "Instantly clears all notifications displayed on screen",
        },
    ];

    let code_snippet = r#"// Initialize handle in component:
let mut notify = use_notification();

// Trigger reactive notifications:
Button {
    variant: ButtonVariant::Primary,
    onclick: move |_| {
        notify.success("Operation completed successfully!");
    },
    "Show Success Notification"
}

Button {
    variant: ButtonVariant::Primary,
    onclick: move |_| {
        notify.show_with_title(
            "Snapshot Created",
            "Database backup was saved on the cluster.",
            NotificationVariant::Info
        );
    },
    "With Title"
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Notification / Toast System" }
                Text { dimmed: true, size: TextSize::Sm, "Global floating notification system with entrance animations, contextual SVG icons, hairline accents, and manual or scheduled dismissal." }
            }

            FeatureBanner { feature_name: "notification" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-6",
                        div { class: "p-6 rounded-xl sd-surface border border-white/[0.08] shadow-inner space-y-4",
                            span { class: "text-xs font-mono font-semibold text-zinc-300 uppercase tracking-wider block",
                                "Test Toast Notifications in real time:"
                            }
                            div { class: "flex flex-wrap items-center gap-3",
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Primary,
                                    left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::CheckCircle), size: 14 } },
                                    onclick: move |_| {
                                        notify.success("Operation registered and executed correctly.");
                                    },
                                    "Toast Success"
                                }
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Primary,
                                    left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Info), size: 14 } },
                                    onclick: move |_| {
                                        notify.info("New design system update installed.");
                                    },
                                    "Toast Info"
                                }
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Secondary,
                                    left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::AlertTriangle), size: 14 } },
                                    onclick: move |_| {
                                        notify.warning("Warning: weak connection toward node.");
                                    },
                                    "Toast Warning"
                                }
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Destructive,
                                    left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::XCircle), size: 14 } },
                                    onclick: move |_| {
                                        notify.danger("Error 500: unable to complete request.");
                                    },
                                    "Toast Danger"
                                }
                            }
                            div { class: "pt-3 border-t border-white/[0.06] flex flex-wrap items-center gap-3",
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Secondary,
                                    left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Sparkles), size: 14 } },
                                    onclick: move |_| {
                                        notify.show_with_title(
                                            "Rust Compilation OK",
                                            "0 errors and 0 warnings in 0.31s with release profile.",
                                            NotificationVariant::Success
                                        );
                                    },
                                    "Structured Title Toast"
                                }
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Ghost,
                                    onclick: move |_| notify.clear(),
                                    "Clear All Notifications"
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