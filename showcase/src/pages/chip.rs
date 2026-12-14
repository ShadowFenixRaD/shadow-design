use shadow_icons::*;
use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::demo::{DemoSection, VariantGrid};
use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

const PROPS: &[PropRow] = &[
    PropRow {
        name: "checked",
        r#type: "Option<Signal<bool>>",
        default: "None",
        description: "Reactive boolean signal for controlled standalone usage",
    },
    PropRow {
        name: "value",
        r#type: "Option<String>",
        default: "None",
        description: "Unique identifier of the chip within a ChipGroup",
    },
    PropRow {
        name: "variant",
        r#type: "ChipVariant",
        default: "ChipVariant::Filled",
        description: "Visual variant of the component: Filled, Outline, Light, or Subtle",
    },
    PropRow {
        name: "size",
        r#type: "ControlSize",
        default: "ControlSize::Md",
        description: "Chip size: Sm (26px), Md (32px), Lg (38px)",
    },
    PropRow {
        name: "icon",
        r#type: "Option<IconKind>",
        default: "None",
        description: "Custom vector icon displayed before the label",
    },
    PropRow {
        name: "show_check",
        r#type: "bool",
        default: "true",
        description: "Automatically shows the animated checkmark icon when selected",
    },
    PropRow {
        name: "disabled",
        r#type: "bool",
        default: "false",
        description: "Disables chip interactions and dims its opacity",
    },
    PropRow {
        name: "on_toggle",
        r#type: "Option<EventHandler<bool>>",
        default: "None",
        description: "Callback invoked whenever the selection state changes",
    },
];

fn pill_selector<T: Copy + PartialEq + 'static>(
    label: &'static str,
    options: &'static [(T, &'static str)],
    mut signal: Signal<T>,
) -> Element {
    rsx! {
        div { class: "flex items-center gap-1.5",
            span { class: "text-xs text-zinc-400 mr-2", "{label}" }
            for (val, name) in options.iter().copied() {
                button {
                    key: "{name}",
                    r#type: "button",
                    class: if *signal.read() == val {
                        "px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer bg-white/[0.08] sd-text-accent-bright sd-border-accent"
                    } else {
                        "px-2.5 py-1 text-xs font-mono rounded-lg border transition-all cursor-pointer bg-white/[0.04] text-zinc-400 border-white/[0.06]"
                    },
                    onclick: move |_| signal.set(val),
                    "{name}"
                }
            }
        }
    }
}

#[component]
pub fn ChipPage() -> Element {
    let notify_chip = use_signal(|| true);
    let dark_mode_chip = use_signal(|| false);

    let single_selected = use_signal(|| vec!["rust".to_string()]);
    let multi_selected = use_signal(|| vec!["frontend".to_string(), "backend".to_string()]);

    let play_checked = use_signal(|| true);
    let play_variant = use_signal(|| ChipVariant::Filled);
    let play_size = use_signal(|| ControlSize::Md);
    let play_disabled = use_signal(|| false);

    let single_sel_str = single_selected.read().join(", ");
    let multi_sel_str = multi_selected.read().join(", ");

    let variants: &[(ChipVariant, &str)] = &[
        (ChipVariant::Filled, "Filled"),
        (ChipVariant::Outline, "Outline"),
        (ChipVariant::Light, "Light"),
        (ChipVariant::Subtle, "Subtle"),
    ];
    let sizes: &[(ControlSize, &str)] = &[
        (ControlSize::Sm, "Sm"),
        (ControlSize::Md, "Md"),
        (ControlSize::Lg, "Lg"),
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Chip & ChipGroup" }
                Text { dimmed: true, size: TextSize::Sm,
                    "Compact interactive pill elements for filters, tags, labels, and categorical selections. "
                    "Supports theme-coordinated micro-glow, checkmark animation, visual variants (Filled, Outline, Light, Subtle), "
                    "and single or multiple grouping via ChipGroup."
                }
            }

            FeatureBanner { feature_name: "chip" }

            ShowcaseTabs {
                props: PROPS,
                snippet: "chip_1.rs",
                preview: rsx! {
                    div { class: "space-y-8",
                        DemoSection {
                            title: "Live Playground",
                            div { class: "space-y-6",
                                div { class: "flex flex-wrap gap-4 items-center p-4 bg-zinc-950/60 rounded-lg border border-white/5",
                                    {pill_selector("Variant:", variants, play_variant)}
                                    {pill_selector("Size:", sizes, play_size)}
                                    Checkbox {
                                        checked: play_disabled,
                                        label: "Disabled".to_string(),
                                        size: CheckboxSize::Sm,
                                    }
                                }

                                div { class: "flex flex-col items-center justify-center p-8 bg-black/40 rounded-xl border border-white/10 gap-4",
                                    div { class: "flex flex-wrap items-center gap-3",
                                        Chip {
                                            checked: play_checked,
                                            variant: *play_variant.read(),
                                            size: *play_size.read(),
                                            disabled: *play_disabled.read(),
                                            icon: Some(IconKind::Sparkles),
                                            "Interactive Chip"
                                        }
                                    }

                                    div { class: "text-xs text-zinc-400 font-mono mt-2",
                                        "Selected state: "
                                        span { class: "sd-text-accent font-bold", "{play_checked}" }
                                    }
                                }
                            }
                        }

                        VariantGrid { class: "grid grid-cols-1 md:grid-cols-2 gap-6",
                            DemoSection {
                                title: "ChipGroup (Single Select)",
                                subtitle: "Enables exclusive selection of a single item at a time (radio-style).",
                                div { class: "space-y-4",
                                    div { class: "py-2",
                                        ChipGroup {
                                            value: single_selected,
                                            multiple: false,
                                            variant: Some(ChipVariant::Filled),
                                            for (val, label) in [("rust", "Rust"), ("typescript", "TypeScript"), ("python", "Python"), ("go", "Go")] {
                                                Chip { key: "{val}", value: val.to_string(), "{label}" }
                                            }
                                        }
                                    }
                                    div { class: "text-xs text-zinc-500 font-mono",
                                        "Selected: [{single_sel_str}]"
                                    }
                                }
                            }

                            DemoSection {
                                title: "ChipGroup (Multi Select)",
                                subtitle: "Ideal for search filters and preferences with independent toggling.",
                                div { class: "space-y-4",
                                    div { class: "py-2",
                                        ChipGroup {
                                            value: multi_selected,
                                            multiple: true,
                                            variant: Some(ChipVariant::Outline),
                                            for (val, icon, label) in [
                                                ("frontend", IconKind::Terminal, "Frontend"),
                                                ("backend", IconKind::Box, "Backend"),
                                                ("security", IconKind::Lock, "Security"),
                                                ("ai", IconKind::Sparkles, "AI / ML"),
                                            ] {
                                                Chip { key: "{val}", value: val.to_string(), icon: Some(icon), "{label}" }
                                            }
                                        }
                                    }
                                    div { class: "text-xs text-zinc-500 font-mono",
                                        "Selected: [{multi_sel_str}]"
                                    }
                                }
                            }

                            DemoSection {
                                title: "Style Variants",
                                div { class: "flex flex-wrap gap-2.5 pt-2",
                                    for (variant, name) in variants.iter().copied() {
                                        Chip { key: "{name}", default_checked: true, variant: variant, "{name}" }
                                    }
                                }
                            }

                            DemoSection {
                                title: "Size Scale & Standalone",
                                div { class: "flex flex-wrap items-center gap-3 pt-2",
                                    for (checked, size, icon, label) in [
                                        (Some(notify_chip), ControlSize::Sm, IconKind::Flame, "Notifications (Sm)"),
                                        (Some(dark_mode_chip), ControlSize::Md, IconKind::Moon, "Dark Mode (Md)"),
                                        (None, ControlSize::Lg, IconKind::Shield, "Protected (Lg)"),
                                    ] {
                                        Chip {
                                            key: "{label}",
                                            checked: checked,
                                            default_checked: checked.is_none(),
                                            size: size,
                                            icon: Some(icon),
                                            "{label}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}
