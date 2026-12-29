use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

use crate::components::nav::all_cargo_features;
use crate::components::CodeBlock;

#[component]
pub fn Home() -> Element {
    let theme = use_theme();
    let nav = use_navigator();
    let cargo_features = all_cargo_features();

    let (active_kind, active_scheme, active_accent) = {
        let state = theme.read();
        let accent = match state.kind {
            ThemeKind::Shadow => match state.color_scheme {
                ColorScheme::Dark => "#a855f7".to_string(),
                ColorScheme::Light => "#7c3aed".to_string(),
            },
            ThemeKind::Dynamic => state
                .dynamic
                .tokens
                .get("--sd-accent")
                .cloned()
                .unwrap_or_else(|| "#a855f7".to_string()),
        };
        (state.kind, state.color_scheme, accent)
    };

    let active_theme_label = match active_kind {
        ThemeKind::Shadow => format!("Shadow ({})", active_scheme.name()),
        ThemeKind::Dynamic => format!("Dynamic ({active_accent}, {})", active_scheme.name()),
    };

    let apply_dynamic_accent = move |hex: &'static str| {
        let scheme = theme.read().color_scheme;
        let mut dyn_theme = DynamicTheme::empty();
        set_color_scheme(&mut dyn_theme, scheme);
        apply_accent_color(&mut dyn_theme, hex);
        ThemeManager::apply(theme, dyn_theme);
    };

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
                left_icon: rsx! { CheckIcon { size: 15 } },
                "Save Changes"
            }
        }
    }
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-10",
            // Hero Section: Cyber-Industrial Tactile Craft
            div { class: "relative overflow-hidden rounded-2xl border border-white/[0.08] sd-surface p-4 sm:p-8 md:p-10 shadow-2xl shadow-black/80 specular-top",
                div { class: "relative z-10 space-y-5",
                    div { class: "flex flex-wrap items-center gap-2 sm:gap-3",
                        Badge {
                            content: "SHADOWFENIX ECOSYSTEM".to_string(),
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
                            left_icon: rsx! { SparklesIcon { size: 15 } },
                            onclick: move |_| { nav.push(crate::route_for_slug("buttons")); },
                            "Explore Components"
                        }
                        Button {
                            variant: ButtonVariant::Secondary,
                            left_icon: rsx! { CodeIcon { size: 15 } },
                            onclick: move |_| { nav.push(crate::route_for_slug("typography")); },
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
                    div { class: "p-3 sm:p-5 rounded-xl sd-surface border border-white/[0.14] space-y-4 shadow-inner",
                        div { class: "flex flex-wrap items-center justify-between gap-2",
                            span { class: "text-xs font-mono font-bold text-white uppercase tracking-wider flex items-center gap-1.5",
                                PaletteIcon { size: 14 }
                                "Live Theme Preview"
                            }
                            span { class: "text-xs font-mono px-2 py-0.5 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent",
                                "Active: {active_theme_label}"
                            }
                        }

                        div { class: "flex flex-wrap items-center gap-2.5",
                            Button {
                                size: ButtonSize::Sm,
                                variant: if active_kind == ThemeKind::Shadow { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                left_icon: rsx! { span { style: "width: 8px; height: 8px; border-radius: 9999px; display: inline-block; background-color: #a855f7; box-shadow: 0 0 6px var(--sd-accent);" } },
                                onclick: move |_| ThemeManager::reset_to_shadow(theme),
                                "Shadow (Default)"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: if active_kind == ThemeKind::Dynamic && active_accent.eq_ignore_ascii_case("#ffffff") { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                left_icon: rsx! { span { style: "width: 8px; height: 8px; border-radius: 9999px; display: inline-block; background-color: #ffffff; box-shadow: 0 0 6px #ffffff;" } },
                                onclick: move |_| apply_dynamic_accent("#ffffff"),
                                "Obsidian Titanium"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: if active_kind == ThemeKind::Dynamic && active_accent.eq_ignore_ascii_case("#ff1744") { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                left_icon: rsx! { span { style: "width: 8px; height: 8px; border-radius: 9999px; display: inline-block; background-color: #ff1744; box-shadow: 0 0 6px #ff1744;" } },
                                onclick: move |_| apply_dynamic_accent("#ff1744"),
                                "Crimson Phoenix"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: if active_kind == ThemeKind::Dynamic && active_accent.eq_ignore_ascii_case("#00f0ff") { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                left_icon: rsx! { span { style: "width: 8px; height: 8px; border-radius: 9999px; display: inline-block; background-color: #00f0ff; box-shadow: 0 0 6px #00f0ff;" } },
                                onclick: move |_| apply_dynamic_accent("#00f0ff"),
                                "Cyber Cyan"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: if active_kind == ThemeKind::Dynamic && active_accent.eq_ignore_ascii_case("#00ff9d") { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                left_icon: rsx! { span { style: "width: 8px; height: 8px; border-radius: 9999px; display: inline-block; background-color: #00ff9d; box-shadow: 0 0 6px #00ff9d;" } },
                                onclick: move |_| apply_dynamic_accent("#00ff9d"),
                                "Emerald Matrix"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Secondary,
                                onclick: move |_| {
                                    let next = if active_scheme == ColorScheme::Dark {
                                        ColorScheme::Light
                                    } else {
                                        ColorScheme::Dark
                                    };
                                    ThemeManager::set_scheme(theme, next);
                                },
                                if active_scheme == ColorScheme::Dark { "Light Scheme" } else { "Dark Scheme" }
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Secondary,
                                left_icon: rsx! { SettingsIcon { size: 13 } },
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
                            Badge { content: (*feat).to_string(), variant: BadgeVariant::Primary }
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
                        Badge { content: "Dioxus 0.7".to_string(), variant: BadgeVariant::Success, dot: true }
                        Badge { content: "Geist Fonts".to_string(), variant: BadgeVariant::Default }
                        Badge { content: "Native SVG".to_string(), variant: BadgeVariant::Primary }
                        Badge { content: "SCSS Nativo Dioxus".to_string(), variant: BadgeVariant::Default }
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
