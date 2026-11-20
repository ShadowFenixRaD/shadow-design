use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::CodeBlock;
use crate::components::nav::all_cargo_features;


#[component]
pub fn Home() -> Element {
    let mut theme = use_theme();
    let nav = use_navigator();
    let cargo_features = all_cargo_features();

    let install_code = format!(
        r#"[dependencies]
# Import only the desired modules with default-features = false (zero bloat):
shadow-design = {{ version = "{VERSION}", default-features = false, features = ["button", "card", "theme", "icon"] }}

# Or include the full suite:
# shadow-design = {{ version = "{VERSION}", features = ["all"] }}"#
    );

    let rust_example = r#"use dioxus::prelude::*;
use shadow_design::prelude::*;

#[component]
pub fn App() -> Element {
    rsx! {
        // Include the native SCSS stylesheet
        document::Link { rel: "stylesheet", href: shadow_design::STYLES }

        Card {
            title: "Operations Panel".to_string(),
            variant: CardVariant::Interactive,
            hover_glow: true,
            p { "Tactile dark mode interface ready for production." }
            Button {
                variant: ButtonVariant::Primary,
                left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Check), size: 15 } },
                "Save Changes"
            }
        }
    }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-10",
            // Hero Section: Cyber-Industrial Tactile Craft
            div { class: "relative overflow-hidden rounded-2xl border border-white/[0.08] sd-surface p-8 sm:p-10 shadow-2xl shadow-black/80 specular-top",
                div { class: "relative z-10 space-y-5",
                    div { class: "flex items-center gap-3",
                        Badge {
                            label: "SHADOWFENIX ECOSYSTEM".to_string(),
                            variant: BadgeVariant::Primary,
                            pill: true,
                            dot: true,
                        }
                        span { class: "text-xs text-zinc-500 font-mono", "DIOXUS 0.7 • CRAFT UI" }
                    }
                    div { class: "space-y-2",
                        Heading { order: HeadingOrder::H1, "Shadow Design" }
                        Text { size: TextSize::Lg, dimmed: true,
                            "High-performance modular UI component library for Dioxus 0.7. Mantine-style theme architecture, 4-level dark surface hierarchy, 1px hairline borders with top specular highlights, and zero external dependencies."
                        }
                    }
                    div { class: "flex flex-wrap items-center gap-3 pt-2",
                        Button {
                            variant: ButtonVariant::Primary,
                            left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Sparkles), size: 15 } },
                            onclick: move |_| { nav.push(crate::Route::ButtonsPage {}); },
                            "Explore Components"
                        }
                        Button {
                            variant: ButtonVariant::Secondary,
                            left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Code), size: 15 } },
                            onclick: move |_| { nav.push(crate::Route::TypographyPage {}); },
                            "Geist Typography"
                        }
                    }
                }
            }

            // Mantine-Style Theme Showcase Card
            Card {
                title: "Mantine-Style Theme Engine".to_string(),
                subtitle: "Centralized control over color hue, border radius, and optical glow".to_string(),
                shadow: CardShadow::Lg,
                div { class: "space-y-6",
                    Text { size: TextSize::Sm,
                        "The theme engine allows switching primary high-contrast palettes, scaling border radius (Sharp, Medium, Soft), and adjusting optical glow intensity across all components with pure native SCSS architecture."
                    }

                    // Quick Preset Selector
                    div { class: "p-5 rounded-xl sd-surface border border-white/[0.14] space-y-4 shadow-inner",
                        div { class: "flex flex-wrap items-center justify-between gap-2",
                            span { class: "text-xs font-mono font-bold text-white uppercase tracking-wider flex items-center gap-1.5",
                                RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Palette), size: 14 }
                                "Live Theme Reactivity Collaudo (Live Preview)"
                            }
                            span { class: "text-xs font-mono px-2 py-0.5 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent",
                                "Attivo: {theme().name}"
                            }
                        }

                        div { class: "flex flex-wrap items-center gap-2.5",
                            Button {
                                size: ButtonSize::Sm,
                                variant: if theme().primary_color == PrimaryColor::Violet { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                left_icon: rsx! { span { style: "width: 8px; height: 8px; border-radius: 9999px; display: inline-block; background-color: #a855f7; box-shadow: 0 0 6px var(--sd-accent);" } },
                                onclick: move |_| theme.write().apply_primary_color(PrimaryColor::Violet),
                                "Violet (Default)"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: if theme().primary_color == PrimaryColor::Obsidian { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                left_icon: rsx! { span { style: "width: 8px; height: 8px; border-radius: 9999px; display: inline-block; background-color: #ffffff; box-shadow: 0 0 6px #ffffff;" } },
                                onclick: move |_| theme.write().apply_primary_color(PrimaryColor::Obsidian),
                                "Obsidian Titanium"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: if theme().primary_color == PrimaryColor::Crimson { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                left_icon: rsx! { span { style: "width: 8px; height: 8px; border-radius: 9999px; display: inline-block; background-color: #ff1744; box-shadow: 0 0 6px #ff1744;" } },
                                onclick: move |_| theme.write().apply_primary_color(PrimaryColor::Crimson),
                                "Crimson Phoenix"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: if theme().primary_color == PrimaryColor::Cyan { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                left_icon: rsx! { span { style: "width: 8px; height: 8px; border-radius: 9999px; display: inline-block; background-color: #00f0ff; box-shadow: 0 0 6px #00f0ff;" } },
                                onclick: move |_| theme.write().apply_primary_color(PrimaryColor::Cyan),
                                "Cyber Cyan"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: if theme().primary_color == PrimaryColor::Emerald { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                left_icon: rsx! { span { style: "width: 8px; height: 8px; border-radius: 9999px; display: inline-block; background-color: #00ff9d; box-shadow: 0 0 6px #00ff9d;" } },
                                onclick: move |_| theme.write().apply_primary_color(PrimaryColor::Emerald),
                                "Emerald Matrix"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Secondary,
                                left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Settings), size: 13 } },
                                onclick: move |_| { nav.push(crate::Route::ThemeBuilderPage {}); },
                                "Theme Builder Studio"
                            }
                        }
                    }
                }
            }

            // Architecture Grid
            div { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                Card {
                    title: "Library Crate (crate/shadow-design)".to_string(),
                    subtitle: "Zero bloat: modular cargo feature architecture".to_string(),
                    shadow: CardShadow::Md,
                    p { class: "text-xs text-zinc-300 mb-3 leading-relaxed",
                        "Every component is enclosed behind an independent Cargo feature flag. Compile exclusively the code your application utilizes."
                    }
                    div { class: "flex flex-wrap gap-1.5",
                        for feat in &cargo_features {
                            Badge { label: (*feat).to_string(), variant: BadgeVariant::Primary }
                        }
                    }
                }

                Card {
                    title: "Showcase App (showcase)".to_string(),
                    subtitle: "Interactive testing and documentation suite".to_string(),
                    shadow: CardShadow::Md,
                    p { class: "text-xs text-zinc-300 mb-3 leading-relaxed",
                        "Each component includes interactive tabs for real-time testing, copyable RSX code snippet viewer, and API parameter reference tables."
                    }
                    div { class: "flex flex-wrap gap-2",
                        Badge { label: "Dioxus 0.7".to_string(), variant: BadgeVariant::Success, dot: true }
                        Badge { label: "Geist Fonts".to_string(), variant: BadgeVariant::Default }
                        Badge { label: "Native SVG".to_string(), variant: BadgeVariant::Primary }
                        Badge { label: "SCSS Nativo Dioxus".to_string(), variant: BadgeVariant::Default }
                    }
                }
            }

            // Installation & Quick Start
            Card {
                title: "Quick Start & Integration Guide".to_string(),
                subtitle: "How to add Shadow Design to your Rust Dioxus projects".to_string(),
                shadow: CardShadow::Lg,
                div { class: "space-y-4",
                    div { class: "space-y-2",
                        span { class: "text-xs font-semibold text-zinc-300", "1. Configure Cargo.toml:" }
                        CodeBlock { code: install_code, language: "toml" }
                    }
                    div { class: "space-y-2 pt-2",
                        span { class: "text-xs font-semibold text-zinc-300", "2. Use components in your RSX code:" }
                        CodeBlock { code: rust_example, language: "rust" }
                    }
                }
            }
        }
    }
}