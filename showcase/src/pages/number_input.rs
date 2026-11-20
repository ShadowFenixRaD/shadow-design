use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn NumberInputPage() -> Element {
    let quantity = use_signal(|| 1.0);
    let price = use_signal(|| 49.99);
    let percentage = use_signal(|| 75.0);

    let mut step_val = use_signal(|| 1.0);
    let mut precision_val = use_signal(|| 0usize);
    let is_disabled = use_signal(|| false);
    let has_error = use_signal(|| false);

    let props = vec![
        PropRow {
            name: "value",
            r#type: "Signal<f64>",
            default: "-",
            description: "Two-way reactive signal storing the current numeric value",
        },
        PropRow {
            name: "step",
            r#type: "f64",
            default: "1.0",
            description: "Increment and decrement step via stepper buttons and keyboard arrows",
        },
        PropRow {
            name: "min",
            r#type: "Option<f64>",
            default: "None",
            description: "Minimum allowed limit for value",
        },
        PropRow {
            name: "max",
            r#type: "Option<f64>",
            default: "None",
            description: "Maximum allowed limit for value",
        },
        PropRow {
            name: "precision",
            r#type: "usize",
            default: "0",
            description: "Number of decimal digits after point (e.g. 2 for monetary prices)",
        },
        PropRow {
            name: "prefix",
            r#type: "Option<String>",
            default: "None",
            description: "Visual prefix displayed before input (e.g. '$', '€', '#')",
        },
        PropRow {
            name: "suffix",
            r#type: "Option<String>",
            default: "None",
            description: "Visual suffix displayed after input (e.g. '%', 'px', 'ms')",
        },
        PropRow {
            name: "disabled",
            r#type: "bool",
            default: "false",
            description: "Disables input field and stepper buttons",
        },
        PropRow {
            name: "error",
            r#type: "Option<String>",
            default: "None",
            description: "Error message displayed below field with crimson border",
        },
    ];

    let code_snippet = r#"let mut quantity = use_signal(|| 1.0);
let mut price = use_signal(|| 49.99);

NumberInput {
    label: "Order quantity".to_string(),
    value: quantity,
    step: 1.0,
    min: Some(1.0),
    max: Some(100.0),
}

NumberInput {
    label: "Unit price".to_string(),
    value: price,
    prefix: Some("€".to_string()),
    suffix: Some("EUR".to_string()),
    precision: 2,
    step: 0.5,
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "NumberInput / SpinButton" }
                Text { dimmed: true, size: TextSize::Sm, "Numeric control with up/down steppers, decimal precision, min/max limits, prefix/suffix support, and keyboard navigation (ArrowUp / ArrowDown)." }
            }

            FeatureBanner { feature_name: "number_input" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-start",
                        // Live Preview
                        div { class: "p-6 rounded-xl sd-surface border border-white/[0.08] flex flex-col gap-6 shadow-inner",
                            NumberInput {
                                label: "Quantity (Standard Integer)".to_string(),
                                value: quantity,
                                step: step_val(),
                                min: Some(0.0),
                                max: Some(100.0),
                                precision: precision_val(),
                                disabled: is_disabled(),
                                error: if has_error() { Some("Invalid quantity".to_string()) } else { None },
                                help_text: Some(format!("Current value: {}", quantity())),
                            }

                            NumberInput {
                                label: "Price with Currency".to_string(),
                                value: price,
                                prefix: Some("€".to_string()),
                                suffix: Some("EUR".to_string()),
                                step: 0.50,
                                precision: 2,
                                min: Some(0.0),
                                disabled: is_disabled(),
                            }

                            NumberInput {
                                label: "CPU Percentage".to_string(),
                                value: percentage,
                                suffix: Some("%".to_string()),
                                step: 5.0,
                                min: Some(0.0),
                                max: Some(100.0),
                                disabled: is_disabled(),
                            }
                        }

                        // Configurator
                        div { class: "space-y-4 text-xs font-mono",
                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Increment Step:" }
                                div { class: "flex gap-2",
                                    for s in [1.0, 5.0, 10.0] {
                                        button {
                                            r#type: "button",
                                            class: if step_val() == s {
                                                "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                            } else {
                                                "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                            },
                                            onclick: move |_| step_val.set(s),
                                            "+/- {s}"
                                        }
                                    }
                                }
                            }

                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Decimal Precision:" }
                                div { class: "flex gap-2",
                                    for p in [0, 1, 2] {
                                        button {
                                            r#type: "button",
                                            class: if precision_val() == p {
                                                "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                            } else {
                                                "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                            },
                                            onclick: move |_| precision_val.set(p),
                                            "{p} dec"
                                        }
                                    }
                                }
                            }

                            div { class: "pt-2 flex flex-col gap-2 border-t border-white/[0.06]",
                                Checkbox {
                                    checked: is_disabled,
                                    label: "Disabled".to_string(),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: has_error,
                                    label: "Error State".to_string(),
                                    size: CheckboxSize::Sm,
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
