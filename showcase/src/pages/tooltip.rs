use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, OptionChips, PropRow, RsxPreview, ShowcaseTabs};

#[component]
pub fn TooltipPage() -> Element {
    let position = use_signal(|| TooltipPosition::Top);
    let content = use_signal(|| "Tooltip ancorato in alto (Top)".to_string());

    let props: &'static [PropRow] = &[
        PropRow {
            name: "children",
            r#type: "Element",
            default: "-",
            description: "Elemento trigger che attiva il tooltip al passaggio del cursore",
        },
        PropRow {
            name: "position",
            r#type: "TooltipPosition",
            default: "TooltipPosition::Top",
            description:
                "Posizione di ancoraggio rispetto all'elemento figlio (Top, Bottom, Left, Right)",
        },
        PropRow {
            name: "content",
            r#type: "Option<String>",
            default: "None",
            description:
                "Testo semplice visualizzato nel bubble (children resta il trigger)",
        },
    ];

rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Tooltip" }
                Text { dimmed: true, size: TextSize::Sm, "Micro-etichette fluttuanti con animazione di dissolvenza, posizionamento a 4 direzioni e rifinitura specular-top." }
            }

            FeatureBanner { feature_name: "tooltip" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-start",
                        div { class: "p-12 rounded-xl sd-surface border border-white/[0.08] shadow-inner flex flex-wrap items-center justify-center gap-6",
                            Tooltip {
                                content: content(),
                                position: position(),
                                Button {
                                    variant: ButtonVariant::Secondary,
                                    "Hover me ({position:?})"
                                }
                            }
                        }

                        div { class: "space-y-4 text-xs font-mono",
                            OptionChips {
                                label: "Posizione",
                                options: &[
                                    TooltipPosition::Top,
                                    TooltipPosition::Bottom,
                                    TooltipPosition::Left,
                                    TooltipPosition::Right,
                                ],
                                selected: position,
                                inline: true,
                            }

                            div { class: "space-y-1.5",
                                span { class: "text-zinc-400 block uppercase tracking-wider text-[10px]", "Contenuto" }
                                TextInput {
                                    value: content,
                                    placeholder: "Testo del tooltip...".to_string(),
                                }
                            }
                        }
                    }
                },
                code: Some(format!(
                    "Tooltip {{\n    content: \"{content}\".to_string(),\n    position: TooltipPosition::{:?},\n    Button {{ ... }}\n}}",
                    position()
                )),
                props: props,
            }

            RsxPreview {
                title: "RSX generato dal playground",
                code: format!(
                    "Tooltip {{\n    content: \"{content}\".to_string(),\n    position: TooltipPosition::{:?},\n    Button {{ ... }}\n}}",
                    position()
                ),
            }
        }
    }
}