use shadow_icons::*;
use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::clipboard::copy_text;
use crate::components::CodeBlock;

pub const STORAGE_KEY: &str = "shadow_design_custom_theme";

fn is_valid_hex(hex: &str) -> bool {
    let s = hex.trim();
    if !s.starts_with('#') {
        return false;
    }
    let rest = &s[1..];
    (rest.len() == 3 || rest.len() == 6 || rest.len() == 8)
        && rest.chars().all(|c| c.is_ascii_hexdigit())
}

pub fn save_theme_to_storage(theme: &Theme) {
    if let Ok(json) = serde_json::to_string(theme) {
        let js = format!(
            "try {{ localStorage.setItem('{}', {:?}); }} catch(e) {{}} return true;",
            STORAGE_KEY, json
        );
        let eval = document::eval(&js);
        spawn(async move {
            let _ = eval.await;
        });
    }
}

pub fn clear_theme_from_storage() {
    let js = format!("try {{ localStorage.removeItem('{}'); }} catch(e) {{}} return true;", STORAGE_KEY);
    let eval = document::eval(&js);
    spawn(async move {
        let _ = eval.await;
    });
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum BuilderSection {
    #[default]
    Palette,
    Shape,
    Overrides,
    Json,
}

#[component]
pub fn ThemeBuilderPage() -> Element {
    let mut theme = use_theme();
    let mut toast = use_notification();

    // Editor local controls
    let mut active_section = use_signal(|| BuilderSection::Palette);
    let auto_save = use_signal(|| true);
    let test_input_val = use_signal(|| "Reactive test value".to_string());
    let test_checkbox = use_signal(|| true);
    let test_switch = use_signal(|| true);
    let mut test_dropdown_open = use_signal(|| false);
    let mut custom_hex_input = use_signal(|| {
        theme().primary_color.hex().to_string()
    });
    let mut custom_name_input = use_signal(|| "Custom Accent".to_string());
    let mut custom_prefix_input = use_signal(|| "custom".to_string());
    let mut json_input = use_signal(String::new);
    let mut json_parse_error = use_signal(|| Option::<String>::None);

    // Helper to sync theme edits and trigger auto-save
    let apply_change = move || {
        if *auto_save.read() {
            save_theme_to_storage(&theme());
        }
    };

    // Dynamic Rust code generation
    let generated_rust_code = {
        let t = theme();
        let primary_code = match &t.primary_color {
            PrimaryColor::Violet => "PrimaryColor::Violet".to_string(),
            PrimaryColor::Obsidian => "PrimaryColor::Obsidian".to_string(),
            PrimaryColor::Crimson => "PrimaryColor::Crimson".to_string(),
            PrimaryColor::Cyan => "PrimaryColor::Cyan".to_string(),
            PrimaryColor::Emerald => "PrimaryColor::Emerald".to_string(),
            PrimaryColor::Custom { name, hex, css_prefix } => {
                format!(
                    "PrimaryColor::custom_with_prefix(\"{}\", \"{}\", \"{}\")",
                    name,
                    hex,
                    css_prefix.as_deref().unwrap_or("custom")
                )
            }
        };

        let radius_code = match t.radius_scale {
            RadiusScale::Sharp => "RadiusScale::Sharp",
            RadiusScale::Medium => "RadiusScale::Medium",
            RadiusScale::Soft => "RadiusScale::Soft",
        };

        let elevation_code = match t.elevation_style {
            ElevationStyle::NeonGlow => "ElevationStyle::NeonGlow",
            ElevationStyle::HardBlock => "ElevationStyle::HardBlock",
            ElevationStyle::SoftElevated => "ElevationStyle::SoftElevated",
            ElevationStyle::Flat => "ElevationStyle::Flat",
        };

        let glow_code = match t.glow_mode {
            GlowMode::Off => "GlowMode::Off",
            GlowMode::Subtle => "GlowMode::Subtle",
            GlowMode::Expressive => "GlowMode::Expressive",
        };

        let mut overrides_code = String::new();
        for (comp_name, ovr) in &t.components {
            let mut chained = String::new();
            if let Some(base) = &ovr.base_class {
                if !base.is_empty() {
                    chained.push_str(&format!(".with_base_class(\"{base}\")"));
                }
            }
            for (v_name, v_class) in &ovr.variant_classes {
                chained.push_str(&format!(".with_variant(\"{v_name}\", \"{v_class}\")"));
            }
            for (s_name, s_class) in &ovr.size_classes {
                chained.push_str(&format!(".with_size(\"{s_name}\", \"{s_class}\")"));
            }
            if let Some(sh) = &ovr.shadow_class {
                chained.push_str(&format!(".with_shadow(\"{sh}\")"));
            }
            if !chained.is_empty() {
                overrides_code.push_str(&format!("\n        .override_component(\"{comp_name}\", |c| c{chained})"));
            }
        }

        format!(
r#"use shadow_design::theme::{{ThemeBuilder, PrimaryColor, RadiusScale, ElevationStyle, GlowMode}};

/// Generates the custom theme with all customizations and component overrides.
pub fn build_my_custom_theme() -> shadow_design::theme::Theme {{
    ThemeBuilder::new()
        .name("{name}")
        .primary_color({primary})
        .radius_scale({radius})
        .elevation_style({elevation})
        .glow_mode({glow})
        .surface_0("{s0}")
        .surface_1("{s1}")
        .surface_2("{s2}")
        .surface_3("{s3}"){overrides}
        .build()
}}

// To activate across your Dioxus application:
// use_context_provider(|| Signal::new(build_my_custom_theme()));"#,
            name = t.name,
            primary = primary_code,
            radius = radius_code,
            elevation = elevation_code,
            glow = glow_code,
            s0 = t.surface_0,
            s1 = t.surface_1,
            s2 = t.surface_2,
            s3 = t.surface_3,
            overrides = overrides_code,
        )
    };

    let theme_json = serde_json::to_string_pretty(&theme()).unwrap_or_default();
    let rust_to_copy = generated_rust_code.clone();
    let json_to_copy = theme_json.clone();

    rsx! {
        div { class: "max-w-6xl space-y-8 pb-12",
            // Header & Action Toolbar
            div { class: "flex flex-col md:flex-row md:items-center justify-between gap-4 pb-4 border-b border-white/[0.08]",
                div { class: "space-y-1",
                    div { class: "flex items-center gap-2.5",
                        Heading { order: HeadingOrder::H2, "Theme Builder & Live Studio" }
                        Badge {
                            label: "Multi-Page • Persistent".to_string(),
                            variant: BadgeVariant::Success,
                            dot: true,
                            pill: true,
                        }
                    }
                    Text { dimmed: true, size: TextSize::Sm,
                        "Create, customize, and test your multi-level theme in real time across 6 built-in presets (starting from pure black #000000 void). Changes persist automatically across reloads and showcase navigation."
                    }
                }

                // Quick actions: Save, Copy Rust, Reset
                div { class: "flex flex-wrap items-center gap-2.5 shrink-0",
                    Button {
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::Sm,
                        left_icon: rsx! { CheckIcon { size: 14 } },
                        onclick: move |_| {
                            save_theme_to_storage(&theme());
                            toast.success("Theme saved to browser! It will remain active across navigation and reboots.");
                        },
                        "Save to Browser"
                    }

                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        left_icon: rsx! { CopyIcon { size: 14 } },
                        onclick: move |_| {
                            let text = rust_to_copy.clone();
                            spawn(async move {
                                if copy_text(&text).await {
                                    toast.info("Rust code (ThemeBuilder) copied to clipboard!");
                                } else {
                                    toast.danger("Unable to copy to clipboard.");
                                }
                            });
                        },
                        "Copy Rust Code"
                    }

                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        left_icon: rsx! { XIcon { size: 14 } },
                        onclick: move |_| {
                            clear_theme_from_storage();
                            *theme.write() = Theme::shadow();
                            toast.warning("Theme reset to default (Ultraviolet Shadow).");
                        },
                        "Reset Default"
                    }
                }
            }

            // Persistence Status Bar & Quick Starter Presets
            Card {
                shadow: CardShadow::Sm,
                div { class: "flex flex-wrap items-center justify-between gap-4",
                    div { class: "flex items-center gap-3",
                        Checkbox {
                            checked: auto_save,
                            size: CheckboxSize::Sm,
                            label: "Auto-save on changes (localStorage)".to_string(),
                        }
                        span { class: "text-zinc-600", "•" }
                        span { class: "text-xs font-mono sd-text-accent-bright",
                            "Active Theme: "
                            strong { "{theme().name}" }
                        }
                    }

                    // Quick Preset Buttons
                    div { class: "flex flex-wrap items-center gap-1.5",
                        span { class: "text-[11px] font-mono text-zinc-500 uppercase mr-1", "Scheme:" }
                        button {
                            r#type: "button",
                            class: if theme().color_scheme == ColorScheme::Dark {
                                "px-2.5 py-1 text-xs font-mono font-bold rounded sd-accent-soft sd-text-accent-bright border sd-border-accent cursor-pointer transition-colors flex items-center gap-1"
                            } else {
                                "px-2.5 py-1 text-xs font-mono rounded bg-white/[0.04] hover:bg-white/[0.08] text-zinc-400 border border-white/[0.08] cursor-pointer transition-colors flex items-center gap-1"
                            },
                            onclick: move |_| {
                                theme.write().apply_color_scheme(ColorScheme::Dark);
                                apply_change();
                                toast.info("Switched to Dark mode");
                            },
                            MoonIcon { size: 12 }
                            "Dark"
                        }
                        button {
                            r#type: "button",
                            class: if theme().color_scheme == ColorScheme::Light {
                                "px-2.5 py-1 text-xs font-mono font-bold rounded sd-accent-soft sd-text-accent-bright border sd-border-accent cursor-pointer transition-colors flex items-center gap-1"
                            } else {
                                "px-2.5 py-1 text-xs font-mono rounded bg-white/[0.04] hover:bg-white/[0.08] text-zinc-400 border border-white/[0.08] cursor-pointer transition-colors flex items-center gap-1"
                            },
                            onclick: move |_| {
                                theme.write().apply_color_scheme(ColorScheme::Light);
                                apply_change();
                                toast.info("Switched to Light mode");
                            },
                            SunIcon { size: 12 }
                            "Light"
                        }

                        span { class: "text-[11px] font-mono text-zinc-500 uppercase ml-2 mr-1", "Preset:" }
                        button {
                            r#type: "button",
                            class: "px-2.5 py-1 text-xs font-mono rounded bg-white/[0.04] hover:bg-white/[0.08] sd-text-accent-bright border sd-border-accent cursor-pointer transition-colors",
                            onclick: move |_| {
                                let scheme = theme().color_scheme;
                                *theme.write() = Theme::shadow().with_color_scheme(scheme);
                                apply_change();
                                toast.info("Applied preset: Ultraviolet Shadow");
                            },
                            "Shadow"
                        }
                        button {
                            r#type: "button",
                            class: "px-2.5 py-1 text-xs font-mono rounded bg-white/[0.04] hover:bg-white/[0.08] text-zinc-300 border border-white/20 cursor-pointer transition-colors",
                            onclick: move |_| {
                                let scheme = theme().color_scheme;
                                *theme.write() = Theme::obsidian().with_color_scheme(scheme);
                                apply_change();
                                toast.info("Applied preset: Obsidian Titanium");
                            },
                            "Obsidian"
                        }
                        button {
                            r#type: "button",
                            class: "px-2.5 py-1 text-xs font-mono rounded bg-white/[0.04] hover:bg-white/[0.08] text-rose-300 border border-rose-500/30 cursor-pointer transition-colors",
                            onclick: move |_| {
                                let scheme = theme().color_scheme;
                                *theme.write() = Theme::crimson().with_color_scheme(scheme);
                                apply_change();
                                toast.info("Applied preset: Crimson Phoenix");
                            },
                            "Crimson"
                        }
                        button {
                            r#type: "button",
                            class: "px-2.5 py-1 text-xs font-mono rounded bg-white/[0.04] hover:bg-white/[0.08] text-cyan-300 border border-cyan-500/30 cursor-pointer transition-colors",
                            onclick: move |_| {
                                let scheme = theme().color_scheme;
                                *theme.write() = Theme::cyan().with_color_scheme(scheme);
                                apply_change();
                                toast.info("Applied preset: Cyber Cyan");
                            },
                            "Cyan"
                        }
                        button {
                            r#type: "button",
                            class: "px-2.5 py-1 text-xs font-mono rounded bg-white/[0.04] hover:bg-white/[0.08] text-emerald-300 border border-emerald-500/30 cursor-pointer transition-colors",
                            onclick: move |_| {
                                let scheme = theme().color_scheme;
                                *theme.write() = Theme::emerald().with_color_scheme(scheme);
                                apply_change();
                                toast.info("Applied preset: Emerald Matrix");
                            },
                            "Emerald"
                        }
                        button {
                            r#type: "button",
                            class: "px-2.5 py-1 text-xs font-mono font-bold rounded bg-amber-500/20 hover:bg-amber-500/30 text-amber-300 border border-amber-500/50 cursor-pointer transition-colors shadow-sm",
                            onclick: move |_| {
                                *theme.write() = Theme::cartoon();
                                apply_change();
                                toast.success("Applied preset: Cartoon Pop Neo-Brutalist!");
                            },
                            "Cartoon Pop"
                        }
                    }
                }
            }

            // Tabbed Editor Section (Theme Configuration)
            Card {
                title: "Theme Parameter Configuration".to_string(),
                subtitle: "Modify tokens and watch components update instantaneously across the entire app".to_string(),
                shadow: CardShadow::Md,

                // Editor Tab Selector
                div { class: "flex items-center gap-2 pb-4 mb-6 border-b border-white/[0.08] overflow-x-auto",
                    button {
                        r#type: "button",
                        class: if *active_section.read() == BuilderSection::Palette {
                            "px-3 py-1.5 text-xs font-mono font-bold rounded-lg bg-white/[0.08] sd-text-accent-bright border sd-border-accent cursor-pointer shadow-sm flex items-center gap-1.5"
                        } else {
                            "px-3 py-1.5 text-xs font-mono rounded-lg bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors flex items-center gap-1.5"
                        },
                        onclick: move |_| *active_section.write() = BuilderSection::Palette,
                        PaletteIcon { size: 14 }
                        "1. Palette & Surfaces"
                    }
                    button {
                        r#type: "button",
                        class: if *active_section.read() == BuilderSection::Shape {
                            "px-3 py-1.5 text-xs font-mono font-bold rounded-lg bg-white/[0.08] sd-text-accent-bright border sd-border-accent cursor-pointer shadow-sm flex items-center gap-1.5"
                        } else {
                            "px-3 py-1.5 text-xs font-mono rounded-lg bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors flex items-center gap-1.5"
                        },
                        onclick: move |_| *active_section.write() = BuilderSection::Shape,
                        BoxIcon { size: 14 }
                        "2. Radius & Elevation"
                    }
                    button {
                        r#type: "button",
                        class: if *active_section.read() == BuilderSection::Overrides {
                            "px-3 py-1.5 text-xs font-mono font-bold rounded-lg bg-white/[0.08] sd-text-accent-bright border sd-border-accent cursor-pointer shadow-sm flex items-center gap-1.5"
                        } else {
                            "px-3 py-1.5 text-xs font-mono rounded-lg bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors flex items-center gap-1.5"
                        },
                        onclick: move |_| *active_section.write() = BuilderSection::Overrides,
                        LayersIcon { size: 14 }
                        "3. Component Overrides (L2)"
                    }
                    button {
                        r#type: "button",
                        class: if *active_section.read() == BuilderSection::Json {
                            "px-3 py-1.5 text-xs font-mono font-bold rounded-lg bg-white/[0.08] sd-text-accent-bright border sd-border-accent cursor-pointer shadow-sm flex items-center gap-1.5"
                        } else {
                            "px-3 py-1.5 text-xs font-mono rounded-lg bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors flex items-center gap-1.5"
                        },
                        onclick: move |_| *active_section.write() = BuilderSection::Json,
                        CodeIcon { size: 14 }
                        "4. JSON Import / Export"
                    }
                }

                // Tab Content
                match *active_section.read() {
                    BuilderSection::Palette => rsx! {
                        div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8",
                            // Left Column: Name and Primary Color
                            div { class: "space-y-5",
                                div { class: "space-y-1.5",
                                    label { class: "text-xs font-mono uppercase tracking-wider text-zinc-400 block", "Theme Name:" }
                                    input {
                                        class: "sd-input",
                                        value: "{theme().name}",
                                        oninput: move |e| {
                                            theme.write().name = e.value();
                                            apply_change();
                                        },
                                        placeholder: "E.g. Cyber Amber Studio...",
                                    }
                                }

                                div { class: "space-y-3",
                                    label { class: "text-xs font-mono uppercase tracking-wider text-zinc-400 block", "Primary Color (PrimaryColor):" }
                                    div { class: "flex flex-wrap gap-2",
                                        for p in [PrimaryColor::Violet, PrimaryColor::Obsidian, PrimaryColor::Crimson, PrimaryColor::Cyan, PrimaryColor::Emerald] {
                                            {
                                                let p_choice = p.clone();
                                                let hex = p.hex();
                                                let name = p.name();
                                                let is_active = theme().primary_color == p;
                                                rsx! {
                                                    button {
                                                        r#type: "button",
                                                        class: if is_active {
                                                            "px-3 py-1.5 text-xs font-mono font-bold rounded-lg bg-white/[0.08] sd-text-accent-bright border sd-border-accent cursor-pointer shadow-sm flex items-center gap-2"
                                                        } else {
                                                            "px-3 py-1.5 text-xs font-mono rounded-lg bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors flex items-center gap-2"
                                                        },
                                                        onclick: move |_| {
                                                            theme.write().apply_primary_color(p_choice.clone());
                                                            custom_hex_input.set(p_choice.hex().to_string());
                                                            apply_change();
                                                        },
                                                        span { class: "w-3 h-3 rounded-full border border-white/20 shrink-0", style: "background-color: {hex};" }
                                                        "{name}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // Custom HEX Color Customization
                                div { class: "p-4 rounded-xl sd-surface border border-white/[0.08] space-y-4",
                                    span { class: "text-xs font-mono font-bold text-white uppercase tracking-wider block flex items-center gap-2",
                                        PaletteIcon { size: 14 }
                                        "Custom Primary Color (Free HEX):"
                                    }

                                    div { class: "grid grid-cols-1 sm:grid-cols-3 gap-3 items-end",
                                        div { class: "space-y-1",
                                            span { class: "text-[11px] font-mono text-zinc-400 block", "Picker / HEX:" }
                                            div { class: "flex items-center gap-2",
                                                input {
                                                    r#type: "color",
                                                    class: "w-10 h-10 rounded cursor-pointer border border-white/20 bg-transparent p-0",
                                                    value: "{custom_hex_input}",
                                                    oninput: move |e| {
                                                        let val = e.value();
                                                        custom_hex_input.set(val.clone());
                                                        let name = custom_name_input();
                                                        let prefix = custom_prefix_input();
                                                        theme.write().apply_primary_color(PrimaryColor::custom_with_prefix(name, val, prefix));
                                                        apply_change();
                                                    },
                                                }
                                                input {
                                                    class: "sd-input font-mono text-xs",
                                                    value: "{custom_hex_input}",
                                                    oninput: move |e| {
                                                        let val = e.value();
                                                        custom_hex_input.set(val.clone());
                                                        if is_valid_hex(&val) {
                                                            let name = custom_name_input();
                                                            let prefix = custom_prefix_input();
                                                            theme.write().apply_primary_color(PrimaryColor::custom_with_prefix(name, val, prefix));
                                                            apply_change();
                                                        }
                                                    },
                                                }
                                            }
                                        }

                                        div { class: "space-y-1",
                                            span { class: "text-[11px] font-mono text-zinc-400 block", "Color Name:" }
                                            input {
                                                class: "sd-input text-xs",
                                                value: "{custom_name_input}",
                                                oninput: move |e| {
                                                    let val = e.value();
                                                    custom_name_input.set(val.clone());
                                                    let hex = custom_hex_input();
                                                    let prefix = custom_prefix_input();
                                                    theme.write().apply_primary_color(PrimaryColor::custom_with_prefix(val, hex, prefix));
                                                    apply_change();
                                                },
                                            }
                                        }

                                        div { class: "space-y-1",
                                            span { class: "text-[11px] font-mono text-zinc-400 block", "CSS Prefix:" }
                                            input {
                                                class: "sd-input font-mono text-xs",
                                                value: "{custom_prefix_input}",
                                                oninput: move |e| {
                                                    let val = e.value();
                                                    custom_prefix_input.set(val.clone());
                                                    let name = custom_name_input();
                                                    let hex = custom_hex_input();
                                                    theme.write().apply_primary_color(PrimaryColor::custom_with_prefix(name, hex, val));
                                                    apply_change();
                                                },
                                            }
                                        }
                                    }
                                }
                            }

                            // Right Column: 4-Level Surface Tokens
                            div { class: "space-y-4",
                                label { class: "text-xs font-mono uppercase tracking-wider text-zinc-400 block", "4-Level Surface Tokens (CSS Variables):" }

                                div { class: "grid grid-cols-1 sm:grid-cols-2 gap-3",
                                    // surface_0
                                    div { class: "p-3 rounded-lg sd-surface border border-white/[0.08] space-y-1.5",
                                        div { class: "flex items-center justify-between",
                                            span { class: "text-xs font-mono text-zinc-300", "surface_0 (Pure Black Void #000000)" }
                                            input {
                                                r#type: "color",
                                                class: "w-6 h-6 rounded cursor-pointer border border-white/20 bg-transparent p-0",
                                                value: "{theme().surface_0}",
                                                oninput: move |e| {
                                                    theme.write().surface_0 = e.value();
                                                    apply_change();
                                                },
                                            }
                                        }
                                        input {
                                            class: "sd-input font-mono text-xs h-8",
                                            value: "{theme().surface_0}",
                                            oninput: move |e| {
                                                theme.write().surface_0 = e.value();
                                                apply_change();
                                            },
                                        }
                                    }

                                    // surface_1
                                    div { class: "p-3 rounded-lg sd-surface border border-white/[0.08] space-y-1.5",
                                        div { class: "flex items-center justify-between",
                                            span { class: "text-xs font-mono text-zinc-300", "surface_1 (Card Base)" }
                                            input {
                                                r#type: "color",
                                                class: "w-6 h-6 rounded cursor-pointer border border-white/20 bg-transparent p-0",
                                                value: "{theme().surface_1}",
                                                oninput: move |e| {
                                                    theme.write().surface_1 = e.value();
                                                    apply_change();
                                                },
                                            }
                                        }
                                        input {
                                            class: "sd-input font-mono text-xs h-8",
                                            value: "{theme().surface_1}",
                                            oninput: move |e| {
                                                theme.write().surface_1 = e.value();
                                                apply_change();
                                            },
                                        }
                                    }

                                    // surface_2
                                    div { class: "p-3 rounded-lg sd-surface border border-white/[0.08] space-y-1.5",
                                        div { class: "flex items-center justify-between",
                                            span { class: "text-xs font-mono text-zinc-300", "surface_2 (Elevated)" }
                                            input {
                                                r#type: "color",
                                                class: "w-6 h-6 rounded cursor-pointer border border-white/20 bg-transparent p-0",
                                                value: "{theme().surface_2}",
                                                oninput: move |e| {
                                                    theme.write().surface_2 = e.value();
                                                    apply_change();
                                                },
                                            }
                                        }
                                        input {
                                            class: "sd-input font-mono text-xs h-8",
                                            value: "{theme().surface_2}",
                                            oninput: move |e| {
                                                theme.write().surface_2 = e.value();
                                                apply_change();
                                            },
                                        }
                                    }

                                    // surface_3
                                    div { class: "p-3 rounded-lg sd-surface border border-white/[0.08] space-y-1.5",
                                        div { class: "flex items-center justify-between",
                                            span { class: "text-xs font-mono text-zinc-300", "surface_3 (Overlay/Menu)" }
                                            input {
                                                r#type: "color",
                                                class: "w-6 h-6 rounded cursor-pointer border border-white/20 bg-transparent p-0",
                                                value: "{theme().surface_3}",
                                                oninput: move |e| {
                                                    theme.write().surface_3 = e.value();
                                                    apply_change();
                                                },
                                            }
                                        }
                                        input {
                                            class: "sd-input font-mono text-xs h-8",
                                            value: "{theme().surface_3}",
                                            oninput: move |e| {
                                                theme.write().surface_3 = e.value();
                                                apply_change();
                                            },
                                        }
                                    }
                                }
                            }
                        }
                    },

                    BuilderSection::Shape => rsx! {
                        div { class: "grid grid-cols-1 md:grid-cols-3 gap-6",
                            // Corner Radius
                            div { class: "p-5 rounded-xl sd-surface border border-white/[0.08] space-y-3",
                                span { class: "text-xs font-mono font-bold text-white uppercase tracking-wider block", "Corner Radius (RadiusScale):" }
                                div { class: "flex flex-col gap-2",
                                    for r in [RadiusScale::Sharp, RadiusScale::Medium, RadiusScale::Soft] {
                                        button {
                                            r#type: "button",
                                            class: if theme().radius_scale == r {
                                                "w-full text-left px-3 py-2 text-xs font-mono font-bold rounded-lg bg-white/[0.08] sd-text-accent-bright border sd-border-accent cursor-pointer shadow-sm flex items-center justify-between"
                                            } else {
                                                "w-full text-left px-3 py-2 text-xs font-mono rounded-lg bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors flex items-center justify-between"
                                            },
                                            onclick: move |_| {
                                                theme.write().apply_radius_scale(r);
                                                apply_change();
                                            },
                                            span { "{r.name()}" }
                                            span { class: "text-[10px] opacity-70",
                                                match r {
                                                    RadiusScale::Sharp => "2px",
                                                    RadiusScale::Medium => "8px",
                                                    RadiusScale::Soft => "14px",
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // Elevation Style
                            div { class: "p-5 rounded-xl sd-surface border border-white/[0.08] space-y-3",
                                span { class: "text-xs font-mono font-bold text-white uppercase tracking-wider block", "Elevation Style (Shadows):" }
                                div { class: "flex flex-col gap-2",
                                    for (e, label, desc) in [
                                        (ElevationStyle::NeonGlow, "Neon Glow", "Soft specular halo"),
                                        (ElevationStyle::HardBlock, "Hard Block", "Crisp comic/manga shadow"),
                                        (ElevationStyle::SoftElevated, "Soft Elevated", "Neutral soft shadows"),
                                        (ElevationStyle::Flat, "Flat Minimal", "Zero shadows"),
                                    ] {
                                        button {
                                            r#type: "button",
                                            class: if theme().elevation_style == e {
                                                "w-full text-left px-3 py-2 text-xs font-mono font-bold rounded-lg bg-white/[0.08] sd-text-accent-bright border sd-border-accent cursor-pointer shadow-sm flex items-center justify-between"
                                            } else {
                                                "w-full text-left px-3 py-2 text-xs font-mono rounded-lg bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors flex items-center justify-between"
                                            },
                                            onclick: move |_| {
                                                theme.write().apply_elevation_style(e);
                                                apply_change();
                                            },
                                            span { "{label}" }
                                            span { class: "text-[10px] text-zinc-500", "{desc}" }
                                        }
                                    }
                                }
                            }

                            // Glow Mode
                            div { class: "p-5 rounded-xl sd-surface border border-white/[0.08] space-y-3",
                                span { class: "text-xs font-mono font-bold text-white uppercase tracking-wider block", "Glow Intensity (Glow Mode):" }
                                div { class: "flex flex-col gap-2",
                                    for g in [GlowMode::Off, GlowMode::Subtle, GlowMode::Expressive] {
                                        button {
                                            r#type: "button",
                                            class: if theme().glow_mode == g {
                                                "w-full text-left px-3 py-2 text-xs font-mono font-bold rounded-lg bg-white/[0.08] sd-text-accent-bright border sd-border-accent cursor-pointer shadow-sm flex items-center justify-between"
                                            } else {
                                                "w-full text-left px-3 py-2 text-xs font-mono rounded-lg bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors flex items-center justify-between"
                                            },
                                            onclick: move |_| {
                                                theme.write().apply_glow_mode(g);
                                                apply_change();
                                            },
                                            span {
                                                match g {
                                                    GlowMode::Off => "Off (Disabled)",
                                                    GlowMode::Subtle => "Subtle (Calibrated)",
                                                    GlowMode::Expressive => "Expressive (Vibrant)",
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },

                    BuilderSection::Overrides => rsx! {
                        div { class: "space-y-6",
                            Text { size: TextSize::Sm, dimmed: true,
                                "Level 2 allows applying custom classes for specific components. Overrides take automatic priority via the @layer sd-components architecture."
                            }

                            div { class: "grid grid-cols-1 md:grid-cols-3 gap-6",
                                // Button Overrides
                                div { class: "p-4 rounded-xl sd-surface border border-white/[0.08] space-y-3",
                                    span { class: "text-xs font-mono font-bold text-white uppercase tracking-wider block", "Button Overrides:" }
                                    div { class: "space-y-2",
                                        span { class: "text-[11px] font-mono text-zinc-400 block", "Additional Base Class:" }
                                        input {
                                            class: "sd-input font-mono text-xs",
                                            placeholder: "E.g. sd-btn--comic",
                                            value: theme().components.get("button").and_then(|c| c.base_class.clone()).unwrap_or_default(),
                                            oninput: move |e| {
                                                let val = e.value();
                                                let mut btn_ov = theme.write().components.remove("button").unwrap_or_default();
                                                btn_ov.base_class = if val.trim().is_empty() { None } else { Some(val) };
                                                theme.write().components.insert("button".to_string(), btn_ov);
                                                apply_change();
                                            },
                                        }
                                    }
                                }

                                // Card Overrides
                                div { class: "p-4 rounded-xl sd-surface border border-white/[0.08] space-y-3",
                                    span { class: "text-xs font-mono font-bold text-white uppercase tracking-wider block", "Card Overrides:" }
                                    div { class: "space-y-2",
                                        span { class: "text-[11px] font-mono text-zinc-400 block", "Additional Base Class:" }
                                        input {
                                            class: "sd-input font-mono text-xs",
                                            placeholder: "E.g. sd-card--comic",
                                            value: theme().components.get("card").and_then(|c| c.base_class.clone()).unwrap_or_default(),
                                            oninput: move |e| {
                                                let val = e.value();
                                                let mut card_ov = theme.write().components.remove("card").unwrap_or_default();
                                                card_ov.base_class = if val.trim().is_empty() { None } else { Some(val) };
                                                theme.write().components.insert("card".to_string(), card_ov);
                                                apply_change();
                                            },
                                        }
                                    }
                                }

                                // Badge Overrides
                                div { class: "p-4 rounded-xl sd-surface border border-white/[0.08] space-y-3",
                                    span { class: "text-xs font-mono font-bold text-white uppercase tracking-wider block", "Badge Overrides:" }
                                    div { class: "space-y-2",
                                        span { class: "text-[11px] font-mono text-zinc-400 block", "Additional Base Class:" }
                                        input {
                                            class: "sd-input font-mono text-xs",
                                            placeholder: "E.g. sd-badge--comic",
                                            value: theme().components.get("badge").and_then(|c| c.base_class.clone()).unwrap_or_default(),
                                            oninput: move |e| {
                                                let val = e.value();
                                                let mut badge_ov = theme.write().components.remove("badge").unwrap_or_default();
                                                badge_ov.base_class = if val.trim().is_empty() { None } else { Some(val) };
                                                theme.write().components.insert("badge".to_string(), badge_ov);
                                                apply_change();
                                            },
                                        }
                                    }
                                }
                            }
                        }
                    },

                    BuilderSection::Json => rsx! {
                        div { class: "space-y-4",
                            div { class: "flex items-center justify-between",
                                span { class: "text-xs font-mono uppercase tracking-wider text-zinc-400", "Serialized JSON Representation:" }
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Secondary,
                                    left_icon: rsx! { CopyIcon { size: 12 } },
                                    onclick: move |_| {
                                        let text = json_to_copy.clone();
                                        spawn(async move {
                                            if copy_text(&text).await {
                                                toast.info("Theme JSON copied to clipboard!");
                                            } else {
                                                toast.danger("Unable to copy to clipboard.");
                                            }
                                        });
                                    },
                                    "Copy JSON"
                                }
                            }

                            pre { class: "p-4 rounded-xl sd-content border border-white/[0.08] font-mono text-xs sd-text-accent-bright overflow-x-auto max-h-60",
                                code { "{theme_json}" }
                            }

                            // Manual Import
                            div { class: "pt-4 border-t border-white/[0.08] space-y-2",
                                span { class: "text-xs font-mono text-zinc-400 block", "Paste JSON to import:" }
                                textarea {
                                    class: "sd-input font-mono text-xs w-full min-h-[100px]",
                                    placeholder: "Paste valid JSON here...",
                                    value: "{json_input}",
                                    oninput: move |e| {
                                        json_input.set(e.value());
                                        json_parse_error.set(None);
                                    },
                                }
                                if let Some(err_msg) = json_parse_error() {
                                    p { class: "text-xs text-red-400 font-mono", "{err_msg}" }
                                }
                                div { class: "flex justify-end",
                                    Button {
                                        size: ButtonSize::Md,
                                        variant: ButtonVariant::Primary,
                                        onclick: move |_| {
                                            let text = json_input();
                                            match serde_json::from_str::<Theme>(&text) {
                                                Ok(loaded) => {
                                                    *theme.write() = loaded;
                                                    apply_change();
                                                    json_parse_error.set(None);
                                                    toast.success("Theme imported successfully!");
                                                }
                                                Err(err) => {
                                                    let err_msg = format!("JSON parse error: {}", err);
                                                    json_parse_error.set(Some(err_msg.clone()));
                                                    toast.danger(err_msg);
                                                }
                                            }
                                        },
                                        "Import"
                                    }
                                }
                            }
                        }
                    },
                }
            }

            // ==============================================================================
            // LIVE COMPONENT PLAYGROUND & INTEGRATED VERIFICATION
            // ==============================================================================
            div { class: "space-y-6 pt-4",
                div { class: "flex items-center justify-between pb-2 border-b border-white/[0.08]",
                    div { class: "flex items-center gap-2",
                        SparklesIcon { size: 18 }
                        Heading { order: HeadingOrder::H3, "Live Component Playground" }
                    }
                    span { class: "text-xs font-mono text-zinc-500", "Simultaneous testing across all components" }
                }

                // 1. Buttons Arena
                Card {
                    title: "Buttons (Button Suite)".to_string(),
                    subtitle: "All color variants, sizes, and tactile states".to_string(),
                    shadow: CardShadow::Md,
                    div { class: "space-y-4",
                        div { class: "flex flex-wrap items-center gap-3",
                            Button { variant: ButtonVariant::Primary, "Primary" }
                            Button { variant: ButtonVariant::Secondary, "Secondary" }
                            Button { variant: ButtonVariant::Secondary, "Outline" }
                            Button { variant: ButtonVariant::Ghost, "Ghost" }
                            Button { variant: ButtonVariant::Destructive, "Danger" }
                            Button { variant: ButtonVariant::Primary, "Success" }
                        }

                        div { class: "flex flex-wrap items-center gap-3 pt-2 border-t border-white/[0.06]",
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Primary,
                                left_icon: rsx! { SparklesIcon { size: 13 } },
                                "Size Sm"
                            }
                            Button {
                                size: ButtonSize::Md,
                                variant: ButtonVariant::Secondary,
                                right_icon: rsx! { ExternalLinkIcon { size: 14 } },
                                "Size Md"
                            }
                            Button {
                                size: ButtonSize::Lg,
                                variant: ButtonVariant::Secondary,
                                left_icon: rsx! { CheckIcon { size: 16 } },
                                "Size Lg"
                            }
                            Button {
                                variant: ButtonVariant::Primary,
                                loading: true,
                            }
                        }
                    }
                }

                // 2. Cards & Metrics
                div { class: "grid grid-cols-1 md:grid-cols-3 gap-5",
                    Card {
                        title: "Standard Card".to_string(),
                        subtitle: "High-contrast base container".to_string(),
                        footer: rsx! {
                            div { class: "flex items-center justify-between text-xs text-zinc-400",
                                span { "Card Footer" }
                                Button { size: ButtonSize::Sm, variant: ButtonVariant::Ghost, "Action" }
                            }
                        },
                        p { class: "text-xs text-zinc-300 leading-relaxed",
                            "The custom theme applies border radius and elevation fully reactively."
                        }
                    }

                    Card {
                        variant: CardVariant::Interactive,
                        hover_glow: true,
                        div { class: "space-y-2",
                            span { class: "text-[11px] font-mono uppercase tracking-wider sd-text-accent-bright block", "Card Interactive" }
                            p { class: "text-sm text-white font-semibold", "Hover to observe micro-glow" }
                            span { class: "text-xs text-zinc-400 block", "Elevation respects active mode." }
                        }
                    }

                    Card {
                        variant: CardVariant::Metric,
                        div { class: "flex items-start justify-between gap-3",
                            div { class: "space-y-1.5",
                                span { class: "text-[11px] font-mono uppercase tracking-wider text-zinc-400 block", "Active Metric" }
                                div { class: "text-2xl font-extrabold text-white tracking-tight", "99.98%" }
                                span { class: "text-[11px] text-emerald-400 font-mono flex items-center gap-1",
                                    CheckIcon { size: 12 }
                                    "Optimized Runtime"
                                }
                            }
                            span { class: "p-2.5 rounded-xl bg-white/[0.06] border sd-border-accent sd-text-accent-bright flex items-center justify-center shrink-0",
                                SparklesIcon { size: 18 }
                            }
                        }
                    }
                }

                // 3. TextInput & Dropdown & Toggles
                div { class: "grid grid-cols-1 lg:grid-cols-2 gap-6 items-start",
                    Card {
                        title: "Input Fields & Dropdowns".to_string(),
                        subtitle: "User interactivity and high-precision menus".to_string(),
                        div { class: "space-y-5",
                            TextInput {
                                value: test_input_val,
                                label: "Input with Icon & Clear Button".to_string(),
                                placeholder: "Type something...".to_string(),
                                left_icon: Some(IconKind::Terminal.into()),
                                clearable: true,
                                help_text: "Edit text to verify reactive binding.".to_string(),
                            }

                            div { class: "pt-2 flex items-center justify-between",
                                span { class: "text-xs text-zinc-400 font-mono", "Anchored Dropdown:" }
                                Dropdown {
                                    is_open: test_dropdown_open,
                                    placement: DropdownPlacement::BottomRight,
                                    trigger: rsx! {
                                        Button {
                                            variant: ButtonVariant::Primary,
                                            size: ButtonSize::Sm,
                                            right_icon: rsx! { ChevronDownIcon { size: 14 } },
                                            "Open Dropdown"
                                        }
                                    },
                                    DropdownItem {
                                        icon: Some(IconKind::Sparkles),
                                        onclick: move |_| {
                                            toast.info("Action executed from Dropdown!");
                                            test_dropdown_open.set(false);
                                        },
                                        "Quick Action 1"
                                    }
                                    DropdownItem {
                                        icon: Some(IconKind::Settings),
                                        onclick: move |_| {
                                            test_dropdown_open.set(false);
                                        },
                                        "Settings"
                                    }
                                    DropdownDivider {}
                                    DropdownItem {
                                        icon: Some(IconKind::XCircle),
                                        danger: true,
                                        onclick: move |_| {
                                            toast.danger("Destructive action executed.");
                                            test_dropdown_open.set(false);
                                        },
                                        "Delete Resource"
                                    }
                                }
                            }
                        }
                    }

                    Card {
                        title: "Badge, Checkbox & Switch".to_string(),
                        subtitle: "Selection states and information pills".to_string(),
                        div { class: "space-y-5",
                            // Badge
                            div { class: "flex flex-wrap items-center gap-2",
                                Badge { label: "Default".to_string(), variant: BadgeVariant::Default }
                                Badge { label: "Primary".to_string(), variant: BadgeVariant::Primary }
                                Badge { label: "Success".to_string(), variant: BadgeVariant::Success, dot: true }
                                Badge { label: "Warning".to_string(), variant: BadgeVariant::Warning }
                                Badge { label: "Danger".to_string(), variant: BadgeVariant::Danger }
                                Badge { label: "Pill Style".to_string(), variant: BadgeVariant::Primary, pill: true }
                            }

                            // Checkbox & Switch
                            div { class: "pt-3 border-t border-white/[0.06] space-y-3",
                                Checkbox {
                                    checked: test_checkbox,
                                    label: "Interactive verification checkbox".to_string(),
                                    description: "Check visual feedback on click.".to_string(),
                                }

                                Switch {
                                    checked: test_switch,
                                    label: "Toggle switch control".to_string(),
                                    description: "Synchronized with theme primary accent color.".to_string(),
                                }
                            }
                        }
                    }
                }

                // 4. System Alerts
                div { class: "grid grid-cols-1 sm:grid-cols-2 gap-4",
                    Alert {
                        title: "System Information".to_string(),
                        variant: AlertVariant::Info,
                        "The newly created theme is active across the application."
                    }
                    Alert {
                        title: "Operation Successful".to_string(),
                        variant: AlertVariant::Success,
                        "Optical borders and contrasts calibrated according to design standards."
                    }
                }
            }

            // ==============================================================================
            // GENERATED RUST SNIPPET (READY TO COPY)
            // ==============================================================================
            Card {
                title: "Generated Rust Code for Your Project".to_string(),
                subtitle: "Paste this code into your Dioxus application (desktop or web)".to_string(),
                shadow: CardShadow::Lg,
                CodeBlock {
                    code: generated_rust_code,
                    language: "rust",
                }
            }
        }
    }
}