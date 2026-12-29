use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};
use dioxus::prelude::*;
use shadow_design::prelude::*;

#[component]
pub fn TypographyPage() -> Element {
    let props: &'static [PropRow] = &[
        PropRow {
            name: "order",
            r#type: "HeadingOrder (H1..H6)",
            default: "HeadingOrder::H1",
            description: "Livello semantico del titolo con tracking ottico calibrato",
        },
        PropRow {
            name: "size",
            r#type: "TextSize (Xs..Xl)",
            default: "TextSize::Md",
            description: "Body text size scale",
        },
        PropRow {
            name: "dimmed",
            r#type: "bool",
            default: "false",
            description: "Applies dimmed text-zinc-400 color for metadata and explanations",
        },
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Typography" }
                Text { dimmed: true, size: TextSize::Sm, "Typography hierarchy, keyboard shortcut, and inline code components powered by Geist and Geist Mono." }
            }

            FeatureBanner { feature_name: "typography" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-6",
                        div { class: "space-y-2",
                            Heading { order: HeadingOrder::H1, "Titolo H1 Display" }
                            Heading { order: HeadingOrder::H2, "Titolo H2 Section" }
                            Heading { order: HeadingOrder::H3, "Titolo H3 Card" }
                            Heading { order: HeadingOrder::H4, "Titolo H4 Subsection" }
                        }
                        div { class: "pt-4 border-t border-white/[0.06] space-y-3",
                            Text { size: TextSize::Lg, "Large paragraph: crisp readability on high-density Retina displays." }
                            Text { size: TextSize::Md, "Paragrafo Standard: progettato con il font Geist Sans per un'esperienza di lettura pulita ed essenziale." }
                            Text { size: TextSize::Sm, dimmed: true, "Dimmed text: ideal for footnotes and timestamps." }
                        }
                        div { class: "pt-4 border-t border-white/[0.06] flex flex-wrap items-center gap-4",
                            div { class: "flex items-center gap-1.5",
                                span { class: "text-xs text-zinc-400", "Scorciatoia:" }
                                Kbd { "⌘" }
                                Kbd { "K" }
                            }
                            div { class: "flex items-center gap-1.5",
                                span { class: "text-xs text-zinc-400", "Salva:" }
                                Kbd { "Ctrl" }
                                Kbd { "S" }
                            }
                            div { class: "flex items-center gap-1.5",
                                span { class: "text-xs text-zinc-400", "Comando:" }
                                Code { "dx serve --hot-reload" }
                            }
                        }
                    }
                },
                snippet: "typography_1.rs",
                props: props,
            }
        }
    }
}
