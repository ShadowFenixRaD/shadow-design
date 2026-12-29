use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

use crate::components::demo::DemoSection;
use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

const PROPS: &[PropRow] = &[
    PropRow {
        name: "variant",
        r#type: "ButtonVariant",
        default: "ButtonVariant::Primary",
        description: "Color style (Primary, Secondary, Ghost, Destructive)",
    },
    PropRow {
        name: "size",
        r#type: "ButtonSize",
        default: "ButtonSize::Md",
        description: "Size scale (Sm, Md, Lg)",
    },
    PropRow {
        name: "loading",
        r#type: "bool",
        default: "false",
        description: "Displays a spinning SVG loader and sets aria-busy and aria-disabled",
    },
    PropRow {
        name: "loading_label",
        r#type: "Option<String>",
        default: "None",
        description: "Optional screen-reader label during the loading state",
    },
    PropRow {
        name: "disabled",
        r#type: "bool",
        default: "false",
        description: "Disables the button and lowers opacity with aria-disabled",
    },
    PropRow {
        name: "full_width",
        r#type: "bool",
        default: "false",
        description: "Expands the button to 100% of its container width",
    },
    PropRow {
        name: "glow",
        r#type: "Option<bool>",
        default: "None",
        description: "Explicitly enables or disables the perimeter micro-glow",
    },
    PropRow {
        name: "left_icon",
        r#type: "Option<Element>",
        default: "None",
        description: "Icon element rendered before the label (with aria-hidden)",
    },
    PropRow {
        name: "right_icon",
        r#type: "Option<Element>",
        default: "None",
        description: "Icon element rendered after the label (with aria-hidden)",
    },
    PropRow {
        name: "onclick",
        r#type: "Option<EventHandler<MouseEvent>>",
        default: "None",
        description: "Callback triggered on click or keyboard activation",
    },
    PropRow {
        name: "class",
        r#type: "String",
        default: "\"\"",
        description: "Additional CSS classes applied to the <button> element",
    },
];

fn option_pills<T: Copy + PartialEq + std::fmt::Debug + 'static>(
    label: &'static str,
    options: &'static [T],
    mut signal: Signal<T>,
) -> Element {
    rsx! {
        div {
            span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "{label}" }
            div { class: "flex flex-wrap gap-1.5",
                for opt in options.iter().copied() {
                    button {
                        key: "{opt:?}",
                        r#type: "button",
                        class: if signal() == opt {
                            "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer shadow-sm"
                        } else {
                            "px-2.5 py-1 rounded bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors"
                        },
                        onclick: move |_| signal.set(opt),
                        "{opt:?}"
                    }
                }
            }
        }
    }
}

#[component]
pub fn ButtonsPage() -> Element {
    let mut click_count = use_signal(|| 0);
    let selected_variant = use_signal(|| ButtonVariant::Primary);
    let selected_size = use_signal(|| ButtonSize::Md);
    let is_loading = use_signal(|| false);
    let is_disabled = use_signal(|| false);
    let show_left_icon = use_signal(|| true);
    let show_right_icon = use_signal(|| false);
    let is_full_width = use_signal(|| false);
    let enable_glow = use_signal(|| false);

    let variants: &[ButtonVariant] = &[
        ButtonVariant::Primary,
        ButtonVariant::Secondary,
        ButtonVariant::Ghost,
        ButtonVariant::Destructive,
    ];
    let sizes: &[ButtonSize] = &[ButtonSize::Sm, ButtonSize::Md, ButtonSize::Lg];
    let toggles = [
        (is_loading, "Loading State"),
        (is_disabled, "Disabled"),
        (show_left_icon, "Left Icon"),
        (show_right_icon, "Right Icon"),
        (is_full_width, "Full Width (100%)"),
        (enable_glow, "Enable Glow"),
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Button" }
                Text { dimmed: true, size: TextSize::Sm, "Tactile buttons with press optical feedback, native icon support, accessible loading state, and theme-scalable radius." }
            }

            FeatureBanner { feature_name: "button" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-center",
                        div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] flex flex-col items-center justify-center min-h-[180px] shadow-inner w-full",
                            div { class: if is_full_width() { "w-full" } else { "" },
                                Button {
                                    variant: selected_variant(),
                                    size: selected_size(),
                                    loading: is_loading(),
                                    disabled: is_disabled(),
                                    full_width: is_full_width(),
                                    glow: if enable_glow() { Some(true) } else { None },
                                    left_icon: if show_left_icon() {
                                        Some(rsx! { SparklesIcon { size: 15 } })
                                    } else {
                                        None
                                    },
                                    right_icon: if show_right_icon() {
                                        Some(rsx! { ChevronRightIcon { size: 15 } })
                                    } else {
                                        None
                                    },
                                    onclick: move |_| *click_count.write() += 1,
                                    "Interactive Button"
                                }
                            }
                            span { class: "text-xs font-mono text-zinc-500 mt-4",
                                "Recorded clicks: "
                                strong { class: "sd-text-accent-bright", "{click_count}" }
                            }
                        }

                        div { class: "space-y-4 text-xs font-mono",
                            {option_pills("Color Variant:", variants, selected_variant)}
                            {option_pills("Size:", sizes, selected_size)}

                            div { class: "pt-2 border-t border-white/[0.06] grid grid-cols-2 gap-2.5",
                                for (checked, label) in toggles {
                                    Checkbox {
                                        key: "{label}",
                                        checked: checked,
                                        label: Some(label.to_string()),
                                        size: CheckboxSize::Sm,
                                    }
                                }
                            }
                        }
                    }
                },
                snippet: "buttons_1.rs",
                props: PROPS,
            }

            DemoSection {
                title: "Size & Variant Catalog",
                subtitle: "All size scales with tactile press feedback",
                div { class: "space-y-6",
                    div { class: "flex flex-wrap items-center gap-3",
                        for (size, label) in [
                            (ButtonSize::Sm, "Small (32px)"),
                            (ButtonSize::Md, "Medium (40px)"),
                            (ButtonSize::Lg, "Large (48px)"),
                        ] {
                            Button { key: "{label}", size: size, variant: ButtonVariant::Primary, "{label}" }
                        }
                    }
                    div { class: "flex flex-wrap items-center gap-3 pt-4 border-t border-white/[0.06]",
                        for variant in variants.iter().copied() {
                            Button { key: "{variant:?}", variant: variant, "{variant:?}" }
                        }
                    }
                }
            }
        }
    }
}
