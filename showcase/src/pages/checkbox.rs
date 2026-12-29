use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, OptionChips, PropRow, RsxPreview, ShowcaseTabs};

#[component]
pub fn CheckboxPage() -> Element {
    let accept_terms = use_signal(|| true);
    let newsletter = use_signal(|| false);
    let diagnostics = use_signal(|| true);
    let indeterminate_state = use_signal(|| false);
    let error_state = use_signal(|| false);
    let disabled_active = use_signal(|| true);
    let mut custom_glow = use_signal(|| true);
    let demo_size = use_signal(|| CheckboxSize::Md);
    let demo_indeterminate = use_signal(|| false);
    let demo_checked = use_signal(|| false);

    let demo_rsx = format!(
        "Checkbox {{\n    checked: {},\n    size: CheckboxSize::{:?},\n    indeterminate: {},\n    label: \"{}\",\n}}",
        demo_checked(),
        demo_size(),
        demo_indeterminate(),
        if demo_indeterminate() { "Partial selection" } else { "Playground demo" }
    );

    let props: &'static [PropRow] = &[
        PropRow {
            name: "checked",
            r#type: "Option<Signal<bool>>",
            default: "None",
            description: "Optional reactive signal governing and reflecting the checkbox boolean state (uncontrolled if omitted)",
        },
        PropRow {
            name: "size",
            r#type: "CheckboxSize",
            default: "CheckboxSize::Md",
            description: "Visual size of the box: Sm (16px), Md (20px), Lg (24px)",
        },
        PropRow {
            name: "label",
            r#type: "Option<String>",
            default: "None",
            description: "Text label placed to the right of the checkbox",
        },
        PropRow {
            name: "description",
            r#type: "Option<String>",
            default: "None",
            description: "Secondary descriptive caption placed beneath the label",
        },
        PropRow {
            name: "indeterminate",
            r#type: "bool",
            default: "false",
            description: "Displays a partial selection state with a horizontal bar instead of a checkmark",
        },
        PropRow {
            name: "error",
            r#type: "Option<String>",
            default: "None",
            description: "Error message that highlights the box in red and shows an alert caption",
        },
        PropRow {
            name: "disabled",
            r#type: "bool",
            default: "false",
            description: "Disables interaction and dims component opacity",
        },
        PropRow {
            name: "glow",
            r#type: "Option<bool>",
            default: "None",
            description: "Optional override for the theme-coordinated perimeter glow",
        },
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Checkbox" }
                Text { dimmed: true, size: TextSize::Sm, "Tactile checkboxes with animated feedback, three size options (Sm/Md/Lg), indeterminate state, error handling, and customizable perimeter glow." }
            }

            FeatureBanner { feature_name: "checkbox" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 md:grid-cols-2 gap-8 items-start",
                        div { class: "space-y-6",
                            div { class: "space-y-4",
                                h4 { class: "text-xs font-semibold text-zinc-400 uppercase tracking-wider", "Sizes & Glow" }
                                Checkbox {
                                    checked: accept_terms,
                                    size: CheckboxSize::Sm,
                                    label: "Size Sm (16px) — License Terms".to_string(),
                                    glow: *custom_glow.read(),
                                }

                                Checkbox {
                                    checked: newsletter,
                                    size: CheckboxSize::Md,
                                    label: "Size Md (20px) — Newsletter Subscription".to_string(),
                                    description: "Receive updates about releases and security patches".to_string(),
                                    glow: *custom_glow.read(),
                                }

                                Checkbox {
                                    checked: diagnostics,
                                    size: CheckboxSize::Lg,
                                    label: "Size Lg (24px) — Advanced Telemetry".to_string(),
                                    description: "Runtime monitoring of network latency metrics".to_string(),
                                    glow: *custom_glow.read(),
                                }
                            }

                            div { class: "pt-4 border-t border-white/[0.06] space-y-4",
                                h4 { class: "text-xs font-semibold text-zinc-400 uppercase tracking-wider", "Special States" }

                                Checkbox {
                                    checked: indeterminate_state,
                                    indeterminate: true,
                                    label: "Indeterminate State (Partial)".to_string(),
                                    description: "Displays a partial selection bar for nodes with mixed children".to_string(),
                                }

                                Checkbox {
                                    checked: error_state,
                                    error: "Required field not satisfied".to_string(),
                                    label: "Error State".to_string(),
                                    description: "Border highlighted in danger red for missing required fields".to_string(),
                                }

                                Checkbox {
                                    checked: disabled_active,
                                    disabled: true,
                                    label: "Disabled Checkbox (Checked)".to_string(),
                                    description: "Option cannot be modified with your current permissions".to_string(),
                                }
                            }
                        }

                        div { class: "space-y-4",
                            div { class: "p-4 rounded-xl sd-panel border border-white/[0.08] space-y-3",
                                h4 { class: "text-xs font-bold text-white uppercase tracking-wider", "Live Controls" }
                                div { class: "flex items-center justify-between",
                                    span { class: "text-xs text-zinc-400", "Perimeter Glow:" }
                                    button {
                                        r#type: "button",
                                        class: "px-3 py-1 rounded text-xs font-medium border border-white/10 bg-white/[0.04] hover:bg-white/[0.08] text-white cursor-pointer transition-colors",
                                        onclick: move |_| {
                                            let cur = *custom_glow.read();
                                            *custom_glow.write() = !cur;
                                        },
                                        if *custom_glow.read() { "Disable Glow" } else { "Enable Glow" }
                                    }
                                }
                            }

                            div { class: "p-4 rounded-xl sd-panel border border-white/[0.08] space-y-3",
                                h4 { class: "text-xs font-bold text-white uppercase tracking-wider", "Per-Prop Playground" }
                                OptionChips {
                                    label: "Size",
                                    options: &[CheckboxSize::Sm, CheckboxSize::Md, CheckboxSize::Lg],
                                    selected: demo_size,
                                    inline: true,
                                }
                                Checkbox {
                                    checked: demo_indeterminate,
                                    label: Some("Indeterminate".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: demo_checked,
                                    label: Some("Checked".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                                div { class: "pt-1",
                                    Checkbox {
                                        checked: demo_checked,
                                        size: demo_size(),
                                        indeterminate: demo_indeterminate(),
                                        label: if demo_indeterminate() {
                                            "Partial selection".to_string()
                                        } else {
                                            "Playground demo".to_string()
                                        },
                                        glow: *custom_glow.read(),
                                    }
                                }
                            }

                            div { class: "p-5 rounded-xl sd-surface border border-white/[0.08] space-y-3 font-mono text-xs shadow-inner",
                                p { class: "text-zinc-400 font-semibold uppercase text-[10px] tracking-wider", "Reactive Checkbox State:" }
                                div { class: "p-3 rounded-lg bg-black/60 border border-white/[0.04] space-y-1.5",
                                    div { class: "sd-text-accent-bright",
                                        span { class: "text-zinc-500", "accept_terms = " }
                                        "{accept_terms}"
                                    }
                                    div { class: "text-cyan-300",
                                        span { class: "text-zinc-500", "newsletter = " }
                                        "{newsletter}"
                                    }
                                    div { class: "text-emerald-300",
                                        span { class: "text-zinc-500", "diagnostics = " }
                                        "{diagnostics}"
                                    }
                                    div { class: "text-amber-300",
                                        span { class: "text-zinc-500", "indeterminate_state = " }
                                        "{indeterminate_state}"
                                    }
                                }
                            }
                        }
                    }
                },
                snippet: "checkbox_1.rs",
                props: props
            }

            RsxPreview {
                title: "RSX generato dal playground",
                code: demo_rsx,
            }
        }
    }
}
