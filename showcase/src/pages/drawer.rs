use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn DrawerPage() -> Element {
    let mut right_open = use_signal(|| false);
    let mut left_open = use_signal(|| false);
    let gzip_enabled = use_signal(|| true);
    let debug_tracing = use_signal(|| false);

    let props = vec![
        PropRow {
            name: "is_open",
            r#type: "Option<Signal<bool>>",
            default: "None",
            description: "Optional reactive signal controlling panel open and close state (uncontrolled if omitted)",
        },
        PropRow {
            name: "title",
            r#type: "Option<String>",
            default: "None",
            description: "Primary header title for the side drawer panel",
        },
        PropRow {
            name: "position",
            r#type: "DrawerPosition",
            default: "DrawerPosition::Right",
            description: "Side slide-in direction (Left, Right)",
        },
        PropRow {
            name: "size",
            r#type: "DrawerSize",
            default: "DrawerSize::Md",
            description: "Width of the sliding panel (Sm, Md, Lg)",
        },
    ];

    let code_snippet = r#"let mut is_open = use_signal(|| false);

Button {
    variant: ButtonVariant::Primary,
    onclick: move |_| is_open.set(true),
    "Open Settings"
}

Drawer {
    is_open: is_open,
    title: "Configuration Panel".to_string(),
    position: DrawerPosition::Right,
    size: DrawerSize::Md,
    div { class: "space-y-4",
        p { "Scrollable content supporting forms and controls." }
    }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Drawer Component" }
                Text { dimmed: true, size: TextSize::Sm, "Side slide-over panel with dimmed backdrop, click-outside dismissal, and scalable width." }
            }

            FeatureBanner { feature_name: "drawer" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] shadow-inner flex flex-wrap items-center justify-center gap-4",
                        Button {
                            variant: ButtonVariant::Primary,
                            left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Settings), size: 15 } },
                            onclick: move |_| right_open.set(true),
                            "Open Right Drawer"
                        }
                        Button {
                            variant: ButtonVariant::Secondary,
                            left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Menu), size: 15 } },
                            onclick: move |_| left_open.set(true),
                            "Open Left Drawer"
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }

            // Right Drawer Instance
            Drawer {
                is_open: right_open,
                title: "System Settings".to_string(),
                position: DrawerPosition::Right,
                size: DrawerSize::Md,
                div { class: "space-y-6 text-xs text-zinc-300",
                    p { "Configure runtime parameters and cluster connectivity." }
                    div { class: "space-y-4 pt-3 border-t border-white/[0.06]",
                        Switch {
                            checked: gzip_enabled,
                            label: "Automatic Gzip Compression".to_string(),
                            description: "Optimizes static asset payload size".to_string(),
                        }
                        Switch {
                            checked: debug_tracing,
                            label: "Debug Hot Reload Tracing".to_string(),
                            description: "Prints detailed logs to the console".to_string(),
                        }
                    }
                    div { class: "pt-4 border-t border-white/[0.06] flex justify-end gap-2",
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Primary,
                            onclick: move |_| right_open.set(false),
                            "Close Panel"
                        }
                    }
                }
            }

            // Left Drawer Instance
            Drawer {
                is_open: left_open,
                title: "Quick Navigation".to_string(),
                position: DrawerPosition::Left,
                size: DrawerSize::Sm,
                div { class: "space-y-4 text-xs text-zinc-300",
                    p { "Sliding side menu ideal for mobile viewports or secondary navigation." }
                    div { class: "flex flex-col gap-1.5 pt-2",
                        Button { variant: ButtonVariant::Ghost, "Main Dashboard" }
                        Button { variant: ButtonVariant::Ghost, "Cluster Metrics" }
                        Button { variant: ButtonVariant::Ghost, "API Documentation" }
                    }
                }
            }
        }
    }
}