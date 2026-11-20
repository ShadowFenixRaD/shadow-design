use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::banner::FeatureBanner;
use crate::components::props_table::PropRow;
use crate::components::showcase_tabs::ShowcaseTabs;

#[component]
pub fn CenterPage() -> Element {
    let mut inline = use_signal(|| false);

    let props = vec![
        PropRow {
            name: "inline",
            r#type: "bool",
            default: "false",
            description: "When true, uses display: inline-flex instead of display: flex.",
        },
        PropRow {
            name: "class",
            r#type: "String",
            default: "\"\"",
            description: "Classi CSS aggiuntive applicate al contenitore Center.",
        },
        PropRow {
            name: "children",
            r#type: "Element",
            default: "-",
            description: "Elementi figli posizionati ed allineati esattamente al centro.",
        },
    ];

    let code_snippet = r#"Center {
    class: "h-48 w-full rounded-xl bg-white/[0.03] border sd-border-accent",
    div { class: "flex flex-col items-center gap-2",
        RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Check), size: 28 }
        span { class: "font-mono text-sm sd-text-accent-bright font-bold", "Allineato al centro" }
    }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Center" }
                Text { dimmed: true, size: TextSize::Sm, "Utility container to instantly center content horizontally and vertically without CSS boilerplate, supporting block or inline layouts." }
            }

            FeatureBanner { feature_name: "center" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-6 w-full",
                        // Live Center Preview
                        div { class: "w-full",
                            if inline() {
                                div { class: "p-6 rounded-2xl border border-white/10 bg-zinc-950 text-center space-x-2",
                                    span { class: "text-zinc-400 text-sm align-middle", "Text before element" }
                                    Center {
                                        inline: true,
                                        class: "px-4 py-2 rounded-lg bg-white/[0.04] border sd-border-accent sd-text-accent-bright gap-2 align-middle",
                                        RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Layers), size: 16 }
                                        span { class: "text-xs font-mono font-bold", "Inline Centered" }
                                    }
                                    span { class: "text-zinc-400 text-sm align-middle", "Text after element" }
                                }
                            } else {
                                Center {
                                    class: "h-56 w-full rounded-2xl border border-white/10 bg-zinc-950 shadow-inner",
                                    div { class: "p-6 rounded-xl bg-white/[0.04] border sd-border-accent flex flex-col items-center justify-center text-center max-w-xs",
                                        span { class: "p-3 rounded-full bg-white/[0.06] border sd-border-accent sd-text-accent-bright mb-2 flex items-center justify-center",
                                            RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Check), size: 28 }
                                        }
                                        span { class: "text-sm font-bold text-white font-mono", "Perfettamente Centrato" }
                                        span { class: "text-xs sd-text-accent-bright font-mono mt-1", "display: flex; justify-center; items-center;" }
                                        div { class: "mt-3 flex items-center gap-2",
                                            Badge { label: "H-Center".to_string(), variant: BadgeVariant::Primary }
                                            Badge { label: "V-Center".to_string(), variant: BadgeVariant::Success }
                                        }
                                    }
                                }
                            }
                        }

                        // Configurator Controls
                        div { class: "p-4 rounded-xl bg-white/[0.02] border border-white/[0.08] space-y-4",
                            span { class: "text-xs font-mono uppercase tracking-wider text-zinc-400 font-semibold block", "Display Mode" }
                            div { class: "flex flex-wrap gap-2",
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: if !inline() { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                    onclick: move |_| inline.set(false),
                                    "Block (display: flex)"
                                }
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: if inline() { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                    onclick: move |_| inline.set(true),
                                    "Inline (display: inline-flex)"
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