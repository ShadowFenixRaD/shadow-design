use shadow_icons::*;
use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn RatingPage() -> Element {
    let score = use_signal(|| 4.0);
    let half_score = use_signal(|| 3.5);
    let flame_score = use_signal(|| 5.0);

    let mut star_count = use_signal(|| 5usize);
    let mut fractions_val = use_signal(|| 1usize);
    let is_readonly = use_signal(|| false);
    let is_disabled = use_signal(|| false);

    let props = vec![
        PropRow {
            name: "value",
            r#type: "Signal<f64>",
            default: "-",
            description: "Bidirectional reactive signal connected to the current rating score",
        },
        PropRow {
            name: "count",
            r#type: "usize",
            default: "5",
            description: "Total number of stars or vector icons displayed in the scale",
        },
        PropRow {
            name: "fractions",
            r#type: "usize",
            default: "1",
            description: "Allowed fractions: 1 for whole stars (1, 2, 3), 2 for half stars (0.5, 1.0, 1.5)",
        },
        PropRow {
            name: "readonly",
            r#type: "bool",
            default: "false",
            description: "Prevents user edits displaying the rating in read-only mode",
        },
        PropRow {
            name: "disabled",
            r#type: "bool",
            default: "false",
            description: "Disables interactions by opacifying the component",
        },
        PropRow {
            name: "icon",
            r#type: "Option<IconKind>",
            default: "None",
            description: "Custom vector icon to use instead of the classic 5-pointed star",
        },
        PropRow {
            name: "size",
            r#type: "u32",
            default: "22",
            description: "Size in pixels of each star or icon",
        },
    ];

    let code_snippet = r#"let mut score = use_signal(|| 4.0);
let mut half_score = use_signal(|| 3.5);

// Standard Whole Stars
Rating {
    value: score,
    count: 5,
    fractions: 1,
}

// Half Stars (0.5 Precision)
Rating {
    value: half_score,
    count: 5,
    fractions: 2,
}

// Custom Icon (Flame)
Rating {
    value: score,
    icon: Some(IconKind::Flame),
    size: 24,
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Rating" }
                Text { dimmed: true, size: TextSize::Sm, "Star or vector icon rating component with support for half ratings (0.5 precision), dynamic hover preview, and keyboard navigation (ArrowLeft / ArrowRight)." }
            }

            FeatureBanner { feature_name: "rating" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-start",
                        div { class: "p-6 rounded-xl sd-surface border border-white/[0.08] flex flex-col gap-6 shadow-inner",
                            div { class: "flex flex-col gap-2",
                                span { class: "text-xs font-mono text-zinc-400", "Standard Rating: [{score}]" }
                                Rating {
                                    value: score,
                                    count: star_count(),
                                    fractions: fractions_val(),
                                    readonly: is_readonly(),
                                    disabled: is_disabled(),
                                }
                            }

                            div { class: "pt-4 border-t border-white/[0.06] flex flex-col gap-2",
                                span { class: "text-xs font-mono text-zinc-400", "Half Stars (Fractions 0.5): [{half_score}]" }
                                Rating {
                                    value: half_score,
                                    count: 5,
                                    fractions: 2,
                                    readonly: is_readonly(),
                                    disabled: is_disabled(),
                                }
                            }

                            div { class: "pt-4 border-t border-white/[0.06] flex flex-col gap-2",
                                span { class: "text-xs font-mono text-zinc-400", "Custom Icon (Flame): [{flame_score}]" }
                                Rating {
                                    value: flame_score,
                                    count: 5,
                                    icon: Some(IconKind::Flame),
                                    size: 24,
                                    readonly: is_readonly(),
                                    disabled: is_disabled(),
                                }
                            }
                        }

                        div { class: "space-y-4 text-xs font-mono",
                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Star Count:" }
                                div { class: "flex gap-2",
                                    for c in [5, 7, 10] {
                                        button {
                                            r#type: "button",
                                            class: if star_count() == c {
                                                "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                            } else {
                                                "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                            },
                                            onclick: move |_| star_count.set(c),
                                            "{c} stars"
                                        }
                                    }
                                }
                            }

                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Fractions:" }
                                div { class: "flex gap-2",
                                    button {
                                        r#type: "button",
                                        class: if fractions_val() == 1 {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| fractions_val.set(1),
                                        "Whole (1.0)"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if fractions_val() == 2 {
                                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "px-2.5 py-1 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| fractions_val.set(2),
                                        "Half (0.5)"
                                    }
                                }
                            }

                            div { class: "pt-2 flex flex-col gap-2 border-t border-white/[0.06]",
                                Checkbox {
                                    checked: is_readonly,
                                    label: "Readonly".to_string(),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: is_disabled,
                                    label: "Disabled".to_string(),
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
