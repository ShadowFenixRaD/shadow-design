use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn ModalsPage() -> Element {
    let mut is_modal_open = use_signal(|| false);

    let props: &'static [PropRow] = &[
        PropRow {
            name: "is_open",
            r#type: "Signal<bool>",
            default: "-",
            description: "Reactive signal controlling dialog open and close state",
        },
        PropRow {
            name: "title",
            r#type: "Option<String>",
            default: "None",
            description: "Primary title displayed in the modal window header",
        },
        PropRow {
            name: "class",
            r#type: "String",
            default: "\"\"",
            description: "Custom CSS/SCSS classes for the dialog body",
        },
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Modal" }
                Text { dimmed: true, size: TextSize::Sm, "Overlay dialog windows with darkened and blurred backdrop (backdrop-blur), outside-click closing, and vector X icon." }
            }

            FeatureBanner { feature_name: "modal" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] flex flex-col items-center justify-center gap-4 text-center shadow-inner",
                        p { class: "text-xs text-zinc-400 max-w-sm",
                            "Click the button below to open the dialog window. You can close it by clicking the X, pressing 'Close', or clicking the external backdrop."
                        }
                        Button {
                            variant: ButtonVariant::Primary,
                            left_icon: rsx! { EyeIcon { size: 15 } },
                            onclick: move |_| is_modal_open.set(true),
                            "Open Modal Window"
                        }
                    }
                },
                snippet: "modals_1.rs",
                props: props,
            }

            Modal {
                is_open: is_modal_open,
                title: "Shadow Design Dialog Window".to_string(),
                div { class: "space-y-4 text-xs sm:text-sm text-zinc-300",
                    p { class: "leading-relaxed",
                        "This modal window uses 4-level architecture with "
                        strong { class: "sd-text-accent-bright font-mono", "Surface Elevated (Level 2)" }
                        " elevation, 1px top specular highlight refinement, and smart event propagation blocking."
                    }
                    div { class: "p-3 rounded-lg sd-surface border border-white/[0.06] flex items-center gap-2 text-xs font-mono text-zinc-400",
                        SparklesIcon { size: 14 }
                        span { "Color and radius adapt in real time to the active theme." }
                    }
                    div { class: "flex justify-end gap-2.5 pt-3 border-t border-white/[0.06]",
                        Button {
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            onclick: move |_| is_modal_open.set(false),
                            "Cancel"
                        }
                        Button {
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            onclick: move |_| is_modal_open.set(false),
                            "Confirm Action"
                        }
                    }
                }
            }
        }
    }
}
