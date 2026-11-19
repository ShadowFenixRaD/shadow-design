use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn AlertsPage() -> Element {
    let mut selected_variant = use_signal(|| AlertVariant::Info);
    let mut alert_visible = use_signal(|| true);

    let props = vec![
        PropRow {
            name: "title",
            r#type: "Option<String>",
            default: "None",
            description: "Bold heading highlighted with the variant color",
        },
        PropRow {
            name: "variant",
            r#type: "AlertVariant",
            default: "AlertVariant::Info",
            description: "Variante semantica (Info, Success, Warning, Danger)",
        },
        PropRow {
            name: "on_close",
            r#type: "Option<EventHandler<MouseEvent>>",
            default: "None",
            description: "When provided, renders an X button to dismiss or hide the alert",
        },
    ];

    let code_snippet = r#"Alert {
    title: "Aggiornamento Disponibile".to_string(),
    variant: AlertVariant::Info,
    on_close: move |_| println!("Alert chiuso!"),
    "Dioxus version 0.7.1 is now supported."
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Alert" }
                Text { dimmed: true, size: TextSize::Sm, "Alert and notification callouts with native vector SVG icons, an accent side border, and dismissible close support." }
            }

            FeatureBanner { feature_name: "alert" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-4",
                        if alert_visible() {
                            Alert {
                                title: "Notifica di Sistema".to_string(),
                                variant: selected_variant(),
                                on_close: move |_| alert_visible.set(false),
                                "All shadow-design ecosystem modules are configured and operational with independent feature flags."
                            }
                        } else {
                            div { class: "p-4 rounded-xl sd-surface border border-white/[0.08] flex items-center justify-between text-xs text-zinc-400 font-mono",
                                span { "The alert has been dismissed." }
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Secondary,
                                    onclick: move |_| alert_visible.set(true),
                                    "Ripristina Alert"
                                }
                            }
                        }

                        div { class: "flex flex-wrap gap-1.5 pt-2 border-t border-white/[0.06] text-xs font-mono items-center",
                            span { class: "text-zinc-400 mr-2 uppercase text-[10px]", "Cambia Variante:" }
                            for v in [AlertVariant::Info, AlertVariant::Success, AlertVariant::Warning, AlertVariant::Danger] {
                                button {
                                    r#type: "button",
                                    class: if selected_variant() == v {
                                        "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer shadow-sm"
                                    } else {
                                        "px-2.5 py-1 rounded bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors"
                                    },
                                    onclick: move |_| selected_variant.set(v),
                                    "{v:?}"
                                }
                            }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }

            // Visual Catalog
            div { class: "space-y-3",
                Alert {
                    title: "Informazione di Sistema (Info)".to_string(),
                    variant: AlertVariant::Info,
                    "The suite includes native components without heavy CSS dependencies or external icon packs."
                }
                Alert {
                    title: "Operazione Riuscita (Success)".to_string(),
                    variant: AlertVariant::Success,
                    "Compilazione workspace completata con zero errori in 0.84s."
                }
                Alert {
                    title: "Avviso Importante (Warning)".to_string(),
                    variant: AlertVariant::Warning,
                    "Assicurati di non trattenere lock generazionali attraverso chiamate .await asincrone."
                }
                Alert {
                    title: "Network Error (Danger)".to_string(),
                    variant: AlertVariant::Danger,
                    "Impossibile raggiungere l'endpoint specificato. Riprova tra alcuni secondi."
                }
            }
        }
    }
}