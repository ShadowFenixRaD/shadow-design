use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn ProgressPage() -> Element {
    let mut progress_val = use_signal(|| 68.0f32);
    let mut selected_size = use_signal(|| ProgressSize::Md);
    let mut selected_variant = use_signal(|| ProgressVariant::Primary);
    let is_indeterminate = use_signal(|| false);
    let show_label = use_signal(|| true);

    let props = vec![
        PropRow {
            name: "value",
            r#type: "f32",
            default: "0.0",
            description: "Progress percentage from 0.0 to 100.0",
        },
        PropRow {
            name: "size",
            r#type: "ProgressSize",
            default: "ProgressSize::Md",
            description: "Bar thickness: Sm (4px), Md (8px), Lg (12px)",
        },
        PropRow {
            name: "variant",
            r#type: "ProgressVariant",
            default: "ProgressVariant::Primary",
            description: "Color variant: Primary (neon accent), Success, Warning, Danger",
        },
        PropRow {
            name: "indeterminate",
            r#type: "bool",
            default: "false",
            description: "Activates continuous shimmer animation for infinite loading or beacon scans",
        },
        PropRow {
            name: "show_label",
            r#type: "bool",
            default: "false",
            description: "Automatically displays percentage label (e.g. '68%')",
        },
    ];

    let code_snippet = r#"ProgressBar {
    value: 68.0,
    size: ProgressSize::Md,
    variant: ProgressVariant::Primary,
    show_label: true,
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Progress & Progress Bar" }
                Text { dimmed: true, size: TextSize::Sm, "Smooth progress bar for chunked uploads, P2P file transfers, latency benchmarking, and radio scans." }
            }

            FeatureBanner { feature_name: "progress" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-center",
                        div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] flex flex-col justify-center min-h-[160px] shadow-inner space-y-4",
                            ProgressBar {
                                value: progress_val(),
                                size: selected_size(),
                                variant: selected_variant(),
                                indeterminate: is_indeterminate(),
                                show_label: show_label(),
                            }
                        }

                        div { class: "space-y-4 text-xs font-mono",
                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Bar Thickness (Size):" }
                                div { class: "flex gap-2",
                                    for s in [ProgressSize::Sm, ProgressSize::Md, ProgressSize::Lg] {
                                        button {
                                            r#type: "button",
                                            class: if selected_size() == s {
                                                "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                            } else {
                                                "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                            },
                                            onclick: move |_| selected_size.set(s),
                                            match s {
                                                ProgressSize::Sm => "SM (4px)",
                                                ProgressSize::Md => "MD (8px)",
                                                ProgressSize::Lg => "LG (12px)",
                                            }
                                        }
                                    }
                                }
                            }

                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Color Variant:" }
                                div { class: "flex flex-wrap gap-2",
                                    for v in [ProgressVariant::Primary, ProgressVariant::Success, ProgressVariant::Warning, ProgressVariant::Danger] {
                                        button {
                                            r#type: "button",
                                            class: if selected_variant() == v {
                                                "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                            } else {
                                                "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                            },
                                            onclick: move |_| selected_variant.set(v),
                                            match v {
                                                ProgressVariant::Primary => "Primary",
                                                ProgressVariant::Success => "Success",
                                                ProgressVariant::Warning => "Warning",
                                                ProgressVariant::Danger => "Danger",
                                            }
                                        }
                                    }
                                }
                            }

                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Progress Value: {progress_val() as i32}%" }
                                input {
                                    r#type: "range",
                                    min: "0",
                                    max: "100",
                                    value: "{progress_val()}",
                                    class: "w-full accent-purple-500 cursor-pointer",
                                    oninput: move |e| {
                                        if let Ok(v) = e.value().parse::<f32>() {
                                            progress_val.set(v);
                                        }
                                    },
                                }
                            }

                            div { class: "pt-2 flex flex-col gap-2 border-t border-white/[0.06]",
                                Checkbox {
                                    checked: is_indeterminate,
                                    label: "Indeterminate Shimmer".to_string(),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: show_label,
                                    label: "Show Percentage Label".to_string(),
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
