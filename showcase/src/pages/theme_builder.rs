use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::{Icon, IconKind};

use crate::components::CodeBlock;

const ACCENT_PRESETS: &[(&str, &str)] = &[
    ("Ultraviolet", "#a855f7"),
    ("Amber", "#f59e0b"),
    ("Cyber Cyan", "#06b6d4"),
    ("Emerald", "#10b981"),
    ("Crimson", "#f43f5e"),
    ("Indigo", "#6366f1"),
];

const SURFACE_PRESETS: &[(&str, &str, &str, &str, &str)] = &[
    ("Void Black", "#000000", "#09090d", "#111118", "#181824"),
    ("Deep Slate", "#09090b", "#111116", "#18181f", "#22222c"),
    ("Midnight Navy", "#030712", "#0f172a", "#1e293b", "#334155"),
];

const SCSS_OVERLAY_EXAMPLE: &str = r##"// App stylesheet loaded after shadow_design::STYLES
@layer overrides {
  [data-theme="shadow"] {
    --sd-accent: #f59e0b;
    --sd-accent-strong: #fbbf24;
    --sd-accent-soft: rgba(245, 158, 11, 0.16);
    --sd-accent-border: rgba(245, 158, 11, 0.4);
    --sd-accent-glow: rgba(245, 158, 11, 0.35);
    --sd-focus-ring: #fbbf24;
    --sd-radius-md: 10px;
  }
}"##;

const SCSS_DEFINE_THEME_EXAMPLE: &str = r##"@use 'theme_presets' as *;

@layer sd-theme {
  @include sd-define-theme('amber-studio', (
    '--sd-primary-color': #f59e0b,
    '--sd-accent': #f59e0b,
    '--sd-accent-strong': #fbbf24,
    '--sd-accent-soft': rgba(245, 158, 11, 0.16),
    '--sd-accent-border': rgba(245, 158, 11, 0.4),
    '--sd-accent-fg': #000000,
    '--sd-surface-void': #070709,
    '--sd-surface-primary': #101014,
    '--sd-surface-secondary': #17171d,
    '--sd-surface-tertiary': #202029,
    '--sd-radius-md': 12px,
    '--sd-glow-strength': 0.5,
  ));
}"##;

const RUST_DYNAMIC_EXAMPLE: &str = r##"use shadow_design::prelude::*;

// 1. Compose with DynamicTheme::empty() + pure helpers
let mut custom = DynamicTheme::empty();
apply_accent_color(&mut custom, "#06b6d4");
set_surface_scale(&mut custom, "#030712", "#0f172a", "#1e293b", "#334155");
set_radius_preset(&mut custom, RadiusPreset::Soft);
set_glow_level(&mut custom, GlowLevel::Expressive);
set_color_scheme(&mut custom, ColorScheme::Dark);

// 2. Or build fluently via DynamicTheme::builder()
let built = DynamicTheme::builder()
    .color_scheme(ColorScheme::Dark)
    .accent("#06b6d4")
    .surfaces("#030712", "#0f172a", "#1e293b", "#334155")
    .radius(RadiusPreset::Soft)
    .glow(GlowLevel::Expressive)
    .token("--sd-border-default", "rgba(255, 255, 255, 0.2)")
    .build();

// 3. Mutate or reset at runtime via ThemeManager
// ThemeManager::apply(theme_signal, built);
// ThemeManager::set_token(theme_signal, "--sd-accent-glow", "rgba(6, 182, 212, 0.5)");
// ThemeManager::reset_to_shadow(theme_signal);"##;

/// Applies a mutation to `DynamicTheme`, transitioning from `Shadow` via `DynamicTheme::empty()`.
fn update_dynamic(mut theme: Signal<ThemeState>, f: impl FnOnce(&mut DynamicTheme)) {
    let mut next = {
        let state = theme.read();
        if state.kind == ThemeKind::Dynamic {
            state.dynamic.clone()
        } else {
            let mut empty = DynamicTheme::empty();
            empty.color_scheme = state.color_scheme;
            empty
        }
    };
    f(&mut next);
    *theme.write() = ThemeState::dynamic(next);
}

#[component]
pub fn ThemeBuilderPage() -> Element {
    let mut theme = use_theme();
    let mut toast = use_notification();
    let hex_input = use_signal(|| "#a855f7".to_string());
    let token_name = use_signal(|| "--sd-radius-md".to_string());
    let token_value = use_signal(|| "14px".to_string());

    let state = theme.read().clone();
    let is_dynamic = state.kind == ThemeKind::Dynamic;
    let is_light = state.color_scheme == ColorScheme::Light;
    let token_count = state.dynamic.tokens.len();

    rsx! {
        div { class: "max-w-6xl space-y-8 pb-12",
            ThemeHeader {
                kind: state.kind,
                scheme: state.color_scheme,
                token_count,
                on_shadow: move |_| {
                    ThemeManager::reset_to_shadow(theme);
                    toast.info("Reset to Shadow default theme.");
                },
                on_dynamic: move |_| {
                    // Preserve the active color scheme: DynamicTheme::empty()
                    // defaults to Dark, which would flip a Light session back.
                    let scheme = theme.read().color_scheme;
                    let mut dyn_theme = DynamicTheme::empty();
                    set_color_scheme(&mut dyn_theme, scheme);
                    *theme.write() = ThemeState::dynamic(dyn_theme);
                    toast.info("Switched to DynamicTheme::empty().");
                },
                on_toggle_scheme: move |_| {
                    let next = if is_light { ColorScheme::Dark } else { ColorScheme::Light };
                    if is_dynamic {
                        update_dynamic(theme, |d| set_color_scheme(d, next));
                    } else {
                        ThemeManager::set_scheme(theme, next);
                    }
                },
            }

            div { class: "grid grid-cols-1 lg:grid-cols-2 gap-6",
                ThemeControls {
                    theme,
                    hex_input,
                    token_name,
                    token_value,
                    is_light,
                }
                LiveThemePreview {
                    state: state.clone(),
                }
            }

            ThemeCodeExamples {
                dynamic_css: state.dynamic.to_css_variables(),
                is_dynamic,
            }
        }
    }
}

#[component]
fn ThemeHeader(
    kind: ThemeKind,
    scheme: ColorScheme,
    token_count: usize,
    on_shadow: EventHandler<()>,
    on_dynamic: EventHandler<()>,
    on_toggle_scheme: EventHandler<()>,
) -> Element {
    let is_dynamic = kind == ThemeKind::Dynamic;
    let is_light = scheme == ColorScheme::Light;

    rsx! {
        div { class: "space-y-4 pb-4 border-b border-white/[0.08]",
            div { class: "flex flex-col md:flex-row md:items-center justify-between gap-4",
                div { class: "space-y-1",
                    div { class: "flex flex-wrap items-center gap-2.5",
                        Heading { order: HeadingOrder::H2, "Theme Engine & Studio" }
                        Badge {
                            content: format!("ThemeKind::{kind:?}"),
                            variant: if is_dynamic { BadgeVariant::Primary } else { BadgeVariant::Success },
                            dot: true,
                            pill: true,
                        }
                        Badge {
                            content: format!("{} ({token_count} overrides)", scheme.name()),
                            variant: BadgeVariant::Outline,
                            pill: true,
                        }
                    }
                    Text { dimmed: true, size: TextSize::Sm,
                        "Switch between the zero-overhead Shadow CSS baseline and programmatic Dynamic overrides driven by pure Rust token helpers."
                    }
                }

                div { class: "flex flex-wrap items-center gap-2 shrink-0",
                    Button {
                        variant: if !is_dynamic { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        size: ButtonSize::Sm,
                        left_icon: rsx! { Icon { kind: IconKind::Layers, size: 14 } },
                        onclick: move |_| on_shadow.call(()),
                        "Shadow (Default)"
                    }
                    Button {
                        variant: if is_dynamic { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        size: ButtonSize::Sm,
                        left_icon: rsx! { Icon { kind: IconKind::Sparkles, size: 14 } },
                        onclick: move |_| on_dynamic.call(()),
                        "Dynamic (Empty)"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        left_icon: rsx! { Icon { kind: if is_light { IconKind::Moon } else { IconKind::Sun }, size: 14 } },
                        onclick: move |_| on_toggle_scheme.call(()),
                        if is_light { "Dark Scheme" } else { "Light Scheme" }
                    }
                }
            }
        }
    }
}

#[component]
fn ThemeControls(
    theme: Signal<ThemeState>,
    mut hex_input: Signal<String>,
    token_name: Signal<String>,
    token_value: Signal<String>,
    is_light: bool,
) -> Element {
    let mut toast = use_notification();

    rsx! {
        Card {
            title: "Programmatic Dynamic Controls".to_string(),
            subtitle: "Mutates Signal<ThemeState> via exported Rust theme helpers".to_string(),
            shadow: CardShadow::Md,
            div { class: "space-y-5",
                // Accent color
                div { class: "space-y-2",
                    Text { size: TextSize::Xs, dimmed: true, "apply_accent_color(&mut dynamic, hex)" }
                    div { class: "flex flex-wrap gap-2",
                        for (label, hex) in ACCENT_PRESETS.iter().copied() {
                            Button {
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                left_icon: rsx! {
                                    span {
                                        class: "w-2.5 h-2.5 rounded-full inline-block",
                                        style: "background-color: {hex};",
                                    }
                                },
                                onclick: move |_| {
                                    hex_input.set(hex.to_string());
                                    update_dynamic(theme, |d| apply_accent_color(d, hex));
                                },
                                "{label}"
                            }
                        }
                    }
                    div { class: "flex items-center gap-2 pt-1",
                        div { class: "flex-1",
                            TextInput {
                                value: hex_input,
                                placeholder: "#a855f7".to_string(),
                            }
                        }
                        Button {
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            onclick: move |_| {
                                let hex = hex_input.read().trim().to_string();
                                if is_valid_hex_color(&hex) {
                                    update_dynamic(theme, |d| apply_accent_color(d, &hex));
                                } else {
                                    toast.warning("Enter a valid #RGB or #RRGGBB hex color.");
                                }
                            },
                            "Apply Hex"
                        }
                    }
                }

                // Surface scale & color scheme
                div { class: "space-y-2 pt-3 border-t border-white/[0.06]",
                    Text { size: TextSize::Xs, dimmed: true, "set_surface_scale & set_color_scheme" }
                    div { class: "flex flex-wrap gap-2",
                        for (name, s0, s1, s2, s3) in SURFACE_PRESETS.iter().copied() {
                            Button {
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                onclick: move |_| {
                                    update_dynamic(theme, |d| set_surface_scale(d, s0, s1, s2, s3));
                                },
                                "{name}"
                            }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| {
                                let next = if is_light { ColorScheme::Dark } else { ColorScheme::Light };
                                update_dynamic(theme, |d| set_color_scheme(d, next));
                            },
                            if is_light { "Scheme: Light -> Dark" } else { "Scheme: Dark -> Light" }
                        }
                    }
                }

                // Radius & Glow presets
                div { class: "grid grid-cols-1 sm:grid-cols-2 gap-4 pt-3 border-t border-white/[0.06]",
                    div { class: "space-y-2",
                        Text { size: TextSize::Xs, dimmed: true, "set_radius_preset" }
                        div { class: "flex flex-wrap gap-1.5",
                            for preset in [RadiusPreset::Sharp, RadiusPreset::Medium, RadiusPreset::Soft] {
                                Button {
                                    variant: ButtonVariant::Secondary,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| update_dynamic(theme, |d| set_radius_preset(d, preset)),
                                    "{preset.name()}"
                                }
                            }
                        }
                    }
                    div { class: "space-y-2",
                        Text { size: TextSize::Xs, dimmed: true, "set_glow_level" }
                        div { class: "flex flex-wrap gap-1.5",
                            for (label, level) in [
                                ("Off", GlowLevel::Off),
                                ("Subtle", GlowLevel::Subtle),
                                ("Expressive", GlowLevel::Expressive),
                            ] {
                                Button {
                                    variant: ButtonVariant::Secondary,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| update_dynamic(theme, |d| set_glow_level(d, level)),
                                    "{label}"
                                }
                            }
                        }
                    }
                }

                // Direct token override via ThemeManager::set_token
                div { class: "space-y-2 pt-3 border-t border-white/[0.06]",
                    Text { size: TextSize::Xs, dimmed: true, "ThemeManager::set_token(theme, name, value)" }
                    div { class: "grid grid-cols-1 sm:grid-cols-2 gap-2",
                        TextInput {
                            value: token_name,
                            placeholder: "--sd-accent".to_string(),
                        }
                        TextInput {
                            value: token_value,
                            placeholder: "14px".to_string(),
                        }
                    }
                    div { class: "flex items-center gap-2",
                        Button {
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            onclick: move |_| {
                                let k = token_name.read().trim().to_string();
                                let v = token_value.read().trim().to_string();
                                if !k.is_empty() && !v.is_empty() {
                                    ThemeManager::set_token(theme, &k, &v);
                                    toast.success(format!("Applied token {k}: {v}"));
                                }
                            },
                            "Set Token"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| {
                                ThemeManager::reset_to_shadow(theme);
                                toast.info("ThemeManager::reset_to_shadow()");
                            },
                            "Reset to Shadow"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn LiveThemePreview(state: ThemeState) -> Element {
    let preview_switch = use_signal(|| true);
    let preview_check = use_signal(|| true);
    let preview_text = use_signal(|| "Live token reactive input".to_string());
    let inline_vars = state.dynamic.to_inline_css_variables();

    rsx! {
        Card {
            title: "Live Reactive Preview".to_string(),
            subtitle: format!("data-theme=\"{}\" • data-sd-color-scheme=\"{}\"", state.kind.attr_value(), state.color_scheme.attr_value()),
            shadow: CardShadow::Md,
            div { class: "space-y-4",
                div { class: "flex flex-wrap items-center gap-2.5",
                    Button { variant: ButtonVariant::Primary, "Primary" }
                    Button { variant: ButtonVariant::Secondary, "Secondary" }
                    Button { variant: ButtonVariant::Ghost, "Ghost" }
                    Badge { content: "Accent".to_string(), variant: BadgeVariant::Primary, pill: true, dot: true }
                }

                TextInput {
                    label: "Sample Input".to_string(),
                    value: preview_text,
                }

                div { class: "flex flex-wrap items-center gap-6",
                    Switch {
                        checked: preview_switch,
                        label: "Glow Active".to_string(),
                    }
                    Checkbox {
                        checked: preview_check,
                        size: CheckboxSize::Md,
                        label: "Reactive Token".to_string(),
                    }
                }

                Alert {
                    variant: AlertVariant::Info,
                    title: "CSS Cascade Layer".to_string(),
                    "Dynamic inline variables override [data-theme=\"shadow\"] cleanly without recompiling SCSS."
                }

                div { class: "p-3 rounded-lg bg-white/[0.03] border border-white/[0.08] space-y-1",
                    Text { size: TextSize::Xs, dimmed: true, "Generated Inline CSS Tokens:" }
                    pre { class: "text-xs font-mono text-zinc-300 overflow-x-auto",
                        if inline_vars.is_empty() {
                            "/* Shadow baseline active ([data-theme=\"shadow\"]) — 0 inline overrides */"
                        } else {
                            "{inline_vars}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ThemeCodeExamples(dynamic_css: String, is_dynamic: bool) -> Element {
    let live_block = if is_dynamic && !dynamic_css.is_empty() {
        format!("{RUST_DYNAMIC_EXAMPLE}\n\n/* Active DynamicTheme CSS output:\n{dynamic_css}\n*/")
    } else {
        RUST_DYNAMIC_EXAMPLE.to_string()
    };

    rsx! {
        Card {
            title: "Theming Recipes (SCSS & Rust)".to_string(),
            subtitle: "Copyable patterns for CSS overrides, custom SCSS themes, and programmatic DynamicTheme".to_string(),
            shadow: CardShadow::Md,
            Tabs {
                default_value: Some("rust-dynamic".to_string()),
                TabList {
                    aria_label: Some("Theme code examples".to_string()),
                    Tab {
                        value: "rust-dynamic".to_string(),
                        icon: Some(IconKind::Code),
                        "Rust DynamicTheme"
                    }
                    Tab {
                        value: "scss-overlay".to_string(),
                        icon: Some(IconKind::Layers),
                        "SCSS @layer overrides"
                    }
                    Tab {
                        value: "scss-theme".to_string(),
                        icon: Some(IconKind::Palette),
                        "SCSS @mixin sd-define-theme"
                    }
                }
                TabPanel {
                    value: "rust-dynamic".to_string(),
                    div { class: "pt-4",
                        CodeBlock {
                            code: live_block,
                            language: "rust".to_string(),
                            filename: Some("theme.rs".to_string()),
                        }
                    }
                }
                TabPanel {
                    value: "scss-overlay".to_string(),
                    div { class: "pt-4",
                        CodeBlock {
                            code: SCSS_OVERLAY_EXAMPLE.to_string(),
                            language: "scss".to_string(),
                            filename: Some("overrides.scss".to_string()),
                        }
                    }
                }
                TabPanel {
                    value: "scss-theme".to_string(),
                    div { class: "pt-4",
                        CodeBlock {
                            code: SCSS_DEFINE_THEME_EXAMPLE.to_string(),
                            language: "scss".to_string(),
                            filename: Some("custom-theme.scss".to_string()),
                        }
                    }
                }
            }
        }
    }
}
