use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, OptionChips, PropRow, RsxPreview, ShowcaseTabs};

#[component]
pub fn BadgesPage() -> Element {
    let selected_variant = use_signal(|| BadgeVariant::Primary);
    let is_pill = use_signal(|| true);
    let has_dot = use_signal(|| true);
    let enable_glow = use_signal(|| false);
    let badge_text = use_signal(|| "Online".to_string());

    let rsx_code = format!(
        "Badge {{\n    content: \"{}\",\n    variant: BadgeVariant::{:?},\n    pill: {},\n    dot: {},\n    glow: {},\n}}",
        badge_text(),
        selected_variant(),
        is_pill(),
        has_dot(),
        if enable_glow() { "Some(true)" } else { "None" }
    );

    let props: &'static [PropRow] = &[
        PropRow {
            name: "content",
            r#type: "String",
            default: "-",
            description: "Text displayed inside the badge",
        },
        PropRow {
            name: "variant",
            r#type: "BadgeVariant",
            default: "BadgeVariant::Default",
            description: "Variante semantica (Default, Primary, Success, Warning, Danger, Outline)",
        },
        PropRow {
            name: "pill",
            r#type: "bool",
            default: "false",
            description: "Rende i bordi completamente arrotondati (rounded-full)",
        },
        PropRow {
            name: "dot",
            r#type: "bool",
            default: "false",
            description: "Displays a circular dot indicator with a pulsing micro-animation",
        },
        PropRow {
            name: "glow",
            r#type: "Option<bool>",
            default: "None",
            description: "Semantic glow coordinated with the variant color",
        },
        PropRow {
            name: "class",
            r#type: "String",
            default: "\"\"",
            description: "Classi CSS aggiuntive applicate all'elemento <span>",
        },
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Badge" }
                Text { dimmed: true, size: TextSize::Sm, "Status labels and pill indicators supporting pulsing dots and rectangular or rounded shapes." }
            }

            FeatureBanner { feature_name: "badge" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-center",
                        // Live Preview
                        div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] flex items-center justify-center min-h-[140px] shadow-inner",
                            Badge {
                                content: badge_text(),
                                variant: selected_variant(),
                                pill: is_pill(),
                                dot: has_dot(),
                                glow: if enable_glow() { Some(true) } else { None },
                            }
                        }

                        // Configurator
                        div { class: "space-y-4 text-xs font-mono",
                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Label Text:" }
                                TextInput {
                                    value: badge_text,
                                    placeholder: "Badge text...".to_string(),
                                }
                            }

                            OptionChips {
                                label: "Variante Semantica",
                                options: &[
                                    BadgeVariant::Default,
                                    BadgeVariant::Primary,
                                    BadgeVariant::Success,
                                    BadgeVariant::Warning,
                                    BadgeVariant::Danger,
                                    BadgeVariant::Outline,
                                ],
                                selected: selected_variant,
                                inline: true,
                            }

                            div { class: "grid grid-cols-2 gap-3 pt-2 border-t border-white/[0.06]",
                                Checkbox {
                                    checked: is_pill,
                                    label: Some("Forma a Pillola".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: has_dot,
                                    label: Some("Pulsing Dot".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: enable_glow,
                                    label: Some("Micro-Glow Semantico".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                            }
                        }
                    }
                },
                snippet: "badges_1.rs",
                code: Some(rsx_code.clone()),
                props: props,
            }

            RsxPreview {
                title: "RSX generato dal playground",
                code: rsx_code,
            }

            // Visual Catalog
            Card {
                title: "Varianti Semantiche e Forme".to_string(),
                subtitle: "Comparative preview of all states and visual combinations".to_string(),
                div { class: "space-y-4",
                    div { class: "flex flex-wrap items-center gap-2.5",
                        Badge { content: "Default".to_string(), variant: BadgeVariant::Default }
                        Badge { content: "Primary".to_string(), variant: BadgeVariant::Primary }
                        Badge { content: "Success".to_string(), variant: BadgeVariant::Success }
                        Badge { content: "Warning".to_string(), variant: BadgeVariant::Warning }
                        Badge { content: "Danger".to_string(), variant: BadgeVariant::Danger }
                        Badge { content: "Outline".to_string(), variant: BadgeVariant::Outline }
                    }
                    div { class: "flex flex-wrap items-center gap-2.5 pt-3 border-t border-white/[0.06]",
                        Badge { content: "Offline".to_string(), variant: BadgeVariant::Default, pill: true, dot: true }
                        Badge { content: "Processing".to_string(), variant: BadgeVariant::Primary, pill: true, dot: true }
                        Badge { content: "Operational".to_string(), variant: BadgeVariant::Success, pill: true, dot: true }
                        Badge { content: "Degraded".to_string(), variant: BadgeVariant::Warning, pill: true, dot: true }
                        Badge { content: "Critical".to_string(), variant: BadgeVariant::Danger, pill: true, dot: true }
                    }
                }
            }
        }
    }
}
