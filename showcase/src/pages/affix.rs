use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn AffixPage() -> Element {
    let mut selected_pos = use_signal(|| AffixPosition::BottomRight);

    let props = vec![
        PropRow {
            name: "position",
            r#type: "AffixPosition",
            default: "AffixPosition::BottomRight",
            description: "Fixed viewport anchor corner (BottomRight, BottomLeft, TopRight, TopLeft)",
        },
        PropRow {
            name: "scroll_threshold",
            r#type: "Option<u32>",
            default: "None",
            description: "Minimum page scroll threshold in pixels to reveal the element",
        },
        PropRow {
            name: "z_index",
            r#type: "u32",
            default: "60",
            description: "Livello di elevazione z-index per sovrapporsi ai contenuti di pagina",
        },
        PropRow {
            name: "BackToTop",
            r#type: "Component",
            default: "-",
            description: "Standalone button with smooth scroll to top of page (window.scrollTo)",
        },
    ];

    let code_snippet = r#"// Affix generico con soglia di scroll
Affix {
    position: AffixPosition::BottomRight,
    scroll_threshold: Some(250),
    Button {
        variant: ButtonVariant::Primary,
        left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Terminal), size: 14 } },
        "Terminale Rapido"
    }
}

// Or the dedicated BackToTop component
BackToTop {
    scroll_threshold: 200,
    label: Some("Torna su".to_string()),
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Affix & BackToTop" }
                Text { dimmed: true, size: TextSize::Sm, "Fixed overlay container anchored to absolute screen coordinates with scroll-triggered visibility and a quick BackToTop component." }
            }

            FeatureBanner { feature_name: "affix" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-12 rounded-xl sd-surface border border-white/[0.08] flex flex-col items-center justify-center gap-6 text-center shadow-inner",
                        p { class: "text-xs text-zinc-400 max-w-md",
                            "The Affix component pins any element to a viewport corner. The BackToTop button detects vertical page scroll and smoothly scrolls back to the top."
                        }

                        div { class: "flex items-center gap-2 flex-wrap justify-center",
                            span { class: "text-xs text-zinc-400 mr-2 font-mono", "Angolo:" }
                            button {
                                r#type: "button",
                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}", if *selected_pos.read() == AffixPosition::BottomRight { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                onclick: move |_| selected_pos.set(AffixPosition::BottomRight),
                                "Bottom-Right"
                            }
                            button {
                                r#type: "button",
                                class: format!("px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer {}", if *selected_pos.read() == AffixPosition::BottomLeft { "bg-white/[0.08] sd-text-accent-bright sd-border-accent" } else { "bg-white/[0.04] text-zinc-400 border-white/[0.06]" }),
                                onclick: move |_| selected_pos.set(AffixPosition::BottomLeft),
                                "Bottom-Left"
                            }
                        }

                        div { class: "p-6 rounded-xl bg-white/[0.02] border border-white/[0.06] flex items-center justify-center gap-4",
                            button {
                                r#type: "button",
                                class: "sd-back-to-top",
                                onclick: move |_| {
                                    let eval = document::eval("window.scrollTo({ top: 0, behavior: 'smooth' });");
                                    spawn(async move { let _ = eval.await; });
                                },
                                RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::ChevronUp), size: 16 }
                                span { "Anteprima BackToTop" }
                            }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }

            // Active BackToTop component on real page scroll
            BackToTop {
                scroll_threshold: 150,
                label: Some("Inizio pagina".to_string()),
            }
        }
    }
}