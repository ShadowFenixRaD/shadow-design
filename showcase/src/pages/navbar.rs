use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn NavbarDemoPage() -> Element {
    let props = vec![
        PropRow {
            name: "brand",
            r#type: "Option<Element>",
            default: "None",
            description: "Optional left slot for application logo, title, or brand identifier",
        },
        PropRow {
            name: "aria_label",
            r#type: "Option<String>",
            default: "None (locale.navbar_landmark)",
            description: "Accessible navigation landmark label for screen readers",
        },
        PropRow {
            name: "collapsible",
            r#type: "bool",
            default: "false",
            description: "Renders a responsive mobile disclosure menu toggle below 640px viewport width",
        },
        PropRow {
            name: "toggle_aria_label",
            r#type: "Option<String>",
            default: "None",
            description: "Custom accessible label for the mobile toggle button",
        },
        PropRow {
            name: "class",
            r#type: "String",
            default: "\"\"",
            description: "Custom CSS/SCSS classes to override or enrich the bar",
        },
        PropRow {
            name: "children",
            r#type: "Element",
            default: "Element::default()",
            description: "Right navigation slot (links, action buttons, theme switcher)",
        },
    ];

    let code_snippet = r#"Navbar {
    brand: rsx! {
        div { class: "flex items-center gap-2",
            RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Terminal), size: 18 }
            span { class: "font-bold text-white tracking-tight", "AppStudio" }
        }
    },
    div { class: "flex items-center gap-4 text-xs font-medium text-zinc-300",
        span { class: "hover:text-white cursor-pointer transition-colors", "Dashboard" }
        span { class: "hover:text-white cursor-pointer transition-colors", "Projects" }
        Button {
            size: ButtonSize::Sm,
            variant: ButtonVariant::Primary,
            "Sign In"
        }
    }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Navbar" }
                Text { dimmed: true, size: TextSize::Sm, "Transparent top navigation bar with optical blur (backdrop-blur-md), specular top highlight, and responsive container." }
            }

            FeatureBanner { feature_name: "navbar" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "rounded-xl border border-white/[0.08] overflow-hidden sd-content shadow-2xl",
                        Navbar {
                            brand: rsx! {
                                div { class: "flex items-center gap-2.5",
                                    div { class: "w-7 h-7 rounded-lg bg-white/[0.08] border sd-border-accent flex items-center justify-center sd-text-accent-bright",
                                        RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Layers), size: 16 }
                                    }
                                    div { class: "flex flex-col leading-none",
                                        span { class: "font-bold text-white text-sm tracking-tight", "ShadowOS" }
                                        span { class: "text-[9px] font-mono text-zinc-500 uppercase", "Cloud Suite" }
                                    }
                                }
                            },
                            div { class: "flex items-center gap-4 text-xs font-medium text-zinc-400",
                                span { class: "hover:text-white cursor-pointer transition-colors hidden sm:inline", "Overview" }
                                span { class: "hover:text-white cursor-pointer transition-colors hidden sm:inline", "Components" }
                                span { class: "hover:text-white cursor-pointer transition-colors hidden sm:inline", "Documentation" }
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Primary,
                                    left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Sparkles), size: 13 } },
                                    "Sign In"
                                }
                            }
                        }
                        div { class: "p-8 text-center text-zinc-500 text-xs font-mono",
                            "Underlying area with scroll and sticky top-0 transparency support."
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}