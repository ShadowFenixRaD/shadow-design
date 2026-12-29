use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

const PROPS: &[PropRow] = &[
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

#[component]
pub fn DrawerPage() -> Element {
    let mut right_open = use_signal(|| false);
    let left_open = use_signal(|| false);
    let gzip_enabled = use_signal(|| true);
    let debug_tracing = use_signal(|| false);

    let triggers = [
        (
            right_open,
            ButtonVariant::Primary,
            IconKind::Settings,
            "Open Right Drawer",
        ),
        (
            left_open,
            ButtonVariant::Secondary,
            IconKind::Menu,
            "Open Left Drawer",
        ),
    ];

    let switches = [
        (
            gzip_enabled,
            "Automatic Gzip Compression",
            "Optimizes static asset payload size",
        ),
        (
            debug_tracing,
            "Debug Hot Reload Tracing",
            "Prints detailed logs to the console",
        ),
    ];

    let nav_links = ["Main Dashboard", "Cluster Metrics", "API Documentation"];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Drawer" }
                Text { dimmed: true, size: TextSize::Sm, "Side slide-over panel with dimmed backdrop, click-outside dismissal, and scalable width." }
            }

            FeatureBanner { feature_name: "drawer" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] shadow-inner flex flex-wrap items-center justify-center gap-4",
                        for (mut sig, variant, icon, label) in triggers {
                            Button {
                                key: "{label}",
                                variant: variant,
                                left_icon: rsx! { Icon { kind: icon, size: 15 } },
                                onclick: move |_| sig.set(true),
                                "{label}"
                            }
                        }
                    }
                },
                snippet: "drawer_1.rs",
                props: PROPS,
            }

            Drawer {
                is_open: right_open,
                title: "System Settings".to_string(),
                position: DrawerPosition::Right,
                size: DrawerSize::Md,
                div { class: "space-y-6 text-xs text-zinc-300",
                    p { "Configure runtime parameters and cluster connectivity." }
                    div { class: "space-y-4 pt-3 border-t border-white/[0.06]",
                        for (checked, label, desc) in switches {
                            Switch {
                                key: "{label}",
                                checked: checked,
                                label: label.to_string(),
                                description: desc.to_string(),
                            }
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

            Drawer {
                is_open: left_open,
                title: "Quick Navigation".to_string(),
                position: DrawerPosition::Left,
                size: DrawerSize::Sm,
                div { class: "space-y-4 text-xs text-zinc-300",
                    p { "Sliding side menu ideal for mobile viewports or secondary navigation." }
                    div { class: "flex flex-col gap-1.5 pt-2",
                        for item in nav_links {
                            Button { key: "{item}", variant: ButtonVariant::Ghost, "{item}" }
                        }
                    }
                }
            }
        }
    }
}
