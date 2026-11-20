use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn ButtonsPage() -> Element {
    let mut click_count = use_signal(|| 0);
    let mut selected_variant = use_signal(|| ButtonVariant::Primary);
    let mut selected_size = use_signal(|| ButtonSize::Md);
    let is_loading = use_signal(|| false);
    let is_disabled = use_signal(|| false);
    let show_left_icon = use_signal(|| true);
    let show_right_icon = use_signal(|| false);
    let is_full_width = use_signal(|| false);
    let enable_glow = use_signal(|| false);

    let props = vec![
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

    let code_snippet = r#"Button {
    variant: ButtonVariant::Primary,
    size: ButtonSize::Md,
    left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Sparkles), size: 16 } },
    onclick: move |_| println!("Button clicked!"),
    "Primary Action"
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Button" }
                Text { dimmed: true, size: TextSize::Sm, "Tactile buttons with press optical feedback, native icon support, accessible loading state, and theme-scalable radius." }
            }

            FeatureBanner { feature_name: "button" }

            // Configurator Playground Tabs
            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-center",
                        // Preview Box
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
                                        Some(rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Sparkles), size: 15 } })
                                    } else {
                                        None
                                    },
                                    right_icon: if show_right_icon() {
                                        Some(rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::ChevronRight), size: 15 } })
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

                        // Controls Box
                        div { class: "space-y-4 text-xs font-mono",
                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Color Variant:" }
                                div { class: "flex flex-wrap gap-1.5",
                                    for v in [ButtonVariant::Primary, ButtonVariant::Secondary, ButtonVariant::Ghost, ButtonVariant::Destructive] {
                                        button {
                                            key: "{v:?}",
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

                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Size:" }
                                div { class: "flex flex-wrap gap-1.5",
                                    for s in [ButtonSize::Sm, ButtonSize::Md, ButtonSize::Lg] {
                                        button {
                                            key: "{s:?}",
                                            r#type: "button",
                                            class: if selected_size() == s {
                                                "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer shadow-sm"
                                            } else {
                                                "px-2.5 py-1 rounded bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors"
                                            },
                                            onclick: move |_| selected_size.set(s),
                                            "{s:?}"
                                        }
                                    }
                                }
                            }

                            div { class: "pt-2 border-t border-white/[0.06] grid grid-cols-2 gap-2.5",
                                Checkbox {
                                    checked: is_loading,
                                    label: Some("Loading State".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: is_disabled,
                                    label: Some("Disabled".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: show_left_icon,
                                    label: Some("Left Icon".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: show_right_icon,
                                    label: Some("Right Icon".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: is_full_width,
                                    label: Some("Full Width (100%)".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                                Checkbox {
                                    checked: enable_glow,
                                    label: Some("Enable Glow".to_string()),
                                    size: CheckboxSize::Sm,
                                }
                            }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }

            // Visual Catalog
            Card {
                title: "Size & Variant Catalog".to_string(),
                subtitle: "All size scales with tactile press feedback".to_string(),
                div { class: "space-y-6",
                    div { class: "flex flex-wrap items-center gap-3",
                        Button { size: ButtonSize::Sm, variant: ButtonVariant::Primary, "Small (32px)" }
                        Button { size: ButtonSize::Md, variant: ButtonVariant::Primary, "Medium (40px)" }
                        Button { size: ButtonSize::Lg, variant: ButtonVariant::Primary, "Large (48px)" }
                    }
                    div { class: "flex flex-wrap items-center gap-3 pt-4 border-t border-white/[0.06]",
                        Button { variant: ButtonVariant::Primary, "Primary" }
                        Button { variant: ButtonVariant::Secondary, "Secondary" }
                        Button { variant: ButtonVariant::Ghost, "Ghost" }
                        Button { variant: ButtonVariant::Destructive, "Destructive" }
                    }
                }
            }
        }
    }
}