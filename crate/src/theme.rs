use dioxus::prelude::*;
use std::collections::HashMap;

#[cfg(feature = "alert")]
use crate::alert::AlertVariant;
#[cfg(feature = "badge")]
use crate::badge::BadgeVariant;
#[cfg(feature = "button")]
use crate::button::ButtonVariant;
#[cfg(feature = "card")]
use crate::card::CardShadow;

pub use crate::util::{hex_to_rgb, is_valid_hex_color, parse_hex_rgba};

fn sanitize_css_prefix(raw: &str) -> String {
    let sanitized: String = raw
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let trimmed = sanitized
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if trimmed.is_empty() {
        "custom".to_string()
    } else {
        trimmed
    }
}

/// Primary color palette in the style of Mantine / Material-UI, with extensible Custom color support.
#[derive(Clone, PartialEq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PrimaryColor {
    #[default]
    Violet,
    Obsidian,
    Crimson,
    Cyan,
    Emerald,
    Custom {
        name: String,
        hex: String,
        css_prefix: Option<String>,
    },
}

impl PrimaryColor {
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            PrimaryColor::Violet => "Violet",
            PrimaryColor::Obsidian => "Obsidian",
            PrimaryColor::Crimson => "Crimson",
            PrimaryColor::Cyan => "Cyan",
            PrimaryColor::Emerald => "Emerald",
            PrimaryColor::Custom { name, .. } => name.as_str(),
        }
    }

    /// Returns the primary hex value. For Violet, returns the vivid accent #a855f7 (VQA-22).
    #[must_use]
    pub fn hex(&self) -> &str {
        self.accent_hex()
    }

    /// Returns the vivid accent color for swatches and CSS variables (VQA-22).
    #[must_use]
    pub fn accent_hex(&self) -> &str {
        match self {
            PrimaryColor::Violet => "#a855f7",
            PrimaryColor::Obsidian => "#ffffff",
            PrimaryColor::Crimson => "#ff1744",
            PrimaryColor::Cyan => "#00f0ff",
            PrimaryColor::Emerald => "#00ff9d",
            PrimaryColor::Custom { hex, .. } => hex.as_str(),
        }
    }

    /// Returns the shadow color or deep shade (VQA-22).
    #[must_use]
    pub fn shadow_hex(&self) -> &str {
        match self {
            PrimaryColor::Violet => "#3b0764",
            PrimaryColor::Obsidian => "#27272a",
            PrimaryColor::Crimson => "#4c0519",
            PrimaryColor::Cyan => "#083344",
            PrimaryColor::Emerald => "#022c22",
            PrimaryColor::Custom { hex, .. } => hex.as_str(),
        }
    }

    /// Automatically derives the prefix or slug for CSS classes (e.g., "custom", "cartoon").
    /// If css_prefix is None, maps to "custom" (RS-02). If Some(p), sanitizes to alphanumeric characters and hyphens.
    #[must_use]
    pub fn css_prefix(&self) -> String {
        match self {
            PrimaryColor::Violet => "violet".to_string(),
            PrimaryColor::Obsidian => "obsidian".to_string(),
            PrimaryColor::Crimson => "crimson".to_string(),
            PrimaryColor::Cyan => "cyan".to_string(),
            PrimaryColor::Emerald => "emerald".to_string(),
            PrimaryColor::Custom { css_prefix, .. } => match css_prefix {
                None => "custom".to_string(),
                Some(p) => sanitize_css_prefix(p),
            },
        }
    }

    pub fn custom(name: impl Into<String>, hex: impl Into<String>) -> Self {
        let h = hex.into();
        let valid_hex = if is_valid_hex_color(&h) {
            h
        } else {
            "#a855f7".to_string()
        };
        Self::Custom {
            name: name.into(),
            hex: valid_hex,
            css_prefix: None,
        }
    }

    pub fn custom_with_prefix(
        name: impl Into<String>,
        hex: impl Into<String>,
        css_prefix: impl Into<String>,
    ) -> Self {
        let h = hex.into();
        let valid_hex = if is_valid_hex_color(&h) {
            h
        } else {
            "#a855f7".to_string()
        };
        let final_prefix = sanitize_css_prefix(&css_prefix.into());
        Self::Custom {
            name: name.into(),
            hex: valid_hex,
            css_prefix: Some(final_prefix),
        }
    }
}

/// Scala globale per i raggi di curvatura (Border Radius).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RadiusScale {
    Sharp,
    #[default]
    Medium,
    Soft,
}

impl RadiusScale {
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            RadiusScale::Sharp => "Sharp (2px)",
            RadiusScale::Medium => "Medium (8px)",
            RadiusScale::Soft => "Soft (14px)",
        }
    }

    #[must_use]
    pub fn sm(&self) -> &'static str {
        match self {
            RadiusScale::Sharp => "sd-radius-sharp",
            RadiusScale::Medium | RadiusScale::Soft => "sd-radius-sm",
        }
    }

    #[must_use]
    pub fn md(&self) -> &'static str {
        match self {
            RadiusScale::Sharp => "sd-radius-sharp",
            RadiusScale::Medium | RadiusScale::Soft => "sd-radius-md",
        }
    }

    #[must_use]
    pub fn lg(&self) -> &'static str {
        match self {
            RadiusScale::Sharp => "sd-radius-sharp",
            RadiusScale::Medium | RadiusScale::Soft => "sd-radius-lg",
        }
    }
}

/// Schema cromatico globale (Dark / Light).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ColorScheme {
    #[default]
    Dark,
    Light,
}

impl ColorScheme {
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            ColorScheme::Dark => "Dark",
            ColorScheme::Light => "Light",
        }
    }

    #[must_use]
    pub fn scheme_class(&self) -> &'static str {
        match self {
            ColorScheme::Dark => "sd-scheme-dark",
            ColorScheme::Light => "sd-scheme-light",
        }
    }

    #[must_use]
    pub fn attr_value(&self) -> &'static str {
        match self {
            ColorScheme::Dark => "dark",
            ColorScheme::Light => "light",
        }
    }
}

/// Intensity of the radial optical micro-glow.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GlowMode {
    #[default]
    Subtle,
    Expressive,
    Off,
}

/// Shadow elevation style (Level 1): Neon Glow, Cartoon Hard Block, Soft, or Flat.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ElevationStyle {
    #[default]
    NeonGlow,     // Soft specular neon glow (Cyberpunk / Ultraviolet)
    HardBlock,    // Solid offset shadows without blur (Cartoon / Manga Pop / Neo-brutalist)
    SoftElevated, // Soft material shadows
    Flat,         // No shadows
}

/// Component-specific customization (Level 2 - Component Level).
#[derive(Clone, PartialEq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct ComponentOverride {
    /// Additional or replacement base class
    pub base_class: Option<String>,
    /// Variant map (e.g., "primary" -> "my-primary-btn", "danger" -> "my-danger-btn")
    pub variant_classes: HashMap<String, String>,
    /// Size map (e.g., "sm" -> "my-sm-btn")
    pub size_classes: HashMap<String, String>,
    /// Shadow or elevation override for this component
    pub shadow_class: Option<String>,
    /// Conditional modifiers for specific classes
    pub class_modifiers: HashMap<String, String>,
}

impl ComponentOverride {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_base_class(mut self, base: impl Into<String>) -> Self {
        self.base_class = Some(base.into());
        self
    }

    #[must_use]
    pub fn with_variant(mut self, variant: impl Into<String>, class: impl Into<String>) -> Self {
        self.variant_classes.insert(variant.into(), class.into());
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<String>, class: impl Into<String>) -> Self {
        self.size_classes.insert(size.into(), class.into());
        self
    }

    #[must_use]
    pub fn with_shadow(mut self, shadow: impl Into<String>) -> Self {
        self.shadow_class = Some(shadow.into());
        self
    }

    #[must_use]
    pub fn with_class_modifier(
        mut self,
        target_class: impl Into<String>,
        modifier: impl Into<String>,
    ) -> Self {
        self.class_modifiers
            .insert(target_class.into(), modifier.into());
        self
    }
}

#[derive(Clone, Debug, Default)]
struct GlowTokens {
    glow: String,
    button: String,
    card: String,
    input: String,
    badge: String,
    modal: String,
    alert: String,
    dropdown: String,
    notification: String,
    switch: String,
    checkbox: String,
    select: String,
    tooltip: String,
    drawer: String,
}

#[derive(Clone, Debug)]
struct ColorTokens {
    sidebar_link_active: String,
    border_accent: String,
    text_accent: String,
    text_accent_bright: String,
    button_primary: String,
    badge_primary: String,
    banner: String,
}

/// Core theme structure for Shadow Design inspired by Mantine and Material-UI.
/// Supports 3-level hierarchical customization.
#[derive(Clone, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Theme {
    pub name: String,
    pub color_scheme: ColorScheme,
    pub primary_color: PrimaryColor,
    pub radius_scale: RadiusScale,
    pub elevation_style: ElevationStyle,
    pub glow_mode: GlowMode,

    // 4-Level Surface Tokens (Void, Base, Elevated, Overlay)
    pub surface_0: String,
    pub surface_1: String,
    pub surface_2: String,
    pub surface_3: String,

    // Layout & Structure
    pub root: String,
    pub header: String,
    pub sidebar: String,
    pub sidebar_link: String,
    pub sidebar_link_active: String,
    pub content: String,
    pub surface: String,
    pub panel: String,
    pub banner: String,

    // Accents & Borders
    pub border: String,
    pub border_subtle: String,
    pub border_accent: String,
    pub text_accent: String,
    pub text_accent_bright: String,
    pub glow: String,

    // Component-specific glows (Level 1 fallback)
    pub glow_button: String,
    pub glow_card: String,
    pub glow_input: String,
    pub glow_badge: String,
    pub glow_modal: String,
    pub glow_alert: String,
    pub glow_dropdown: String,
    pub glow_notification: String,
    pub glow_switch: String,
    pub glow_checkbox: String,
    pub glow_select: String,
    pub glow_tooltip: String,
    pub glow_drawer: String,

    // Component classes (Level 1 fallback)
    pub button_primary: String,
    pub button_secondary: String,
    pub button_ghost: String,
    pub button_destructive: String,

    pub card_base: String,
    pub card_header: String,
    pub card_footer: String,
    pub card_shadow_none: String,
    pub card_shadow_sm: String,
    pub card_shadow_md: String,
    pub card_shadow_lg: String,
    pub card_shadow_xl: String,

    pub input_base: String,
    pub input_normal_border: String,
    pub input_error_border: String,

    pub badge_default: String,
    pub badge_primary: String,
    pub badge_success: String,
    pub badge_warning: String,
    pub badge_danger: String,
    pub badge_outline: String,

    pub navbar_base: String,

    pub modal_backdrop: String,
    pub modal_dialog: String,
    pub modal_header: String,
    pub modal_close: String,

    pub alert_info: String,
    pub alert_success: String,
    pub alert_warning: String,
    pub alert_danger: String,
    pub alert_title_info: String,
    pub alert_title_success: String,
    pub alert_title_warning: String,
    pub alert_title_danger: String,

    // Level 2: Per-component and per-class customization registry
    pub components: HashMap<String, ComponentOverride>,
    pub class_overrides: HashMap<String, String>,
}

impl Default for Theme {
    fn default() -> Self {
        Self::shadow()
    }
}

impl Theme {
    /// Starts building a custom theme with a fluent builder.
    #[must_use]
    pub fn builder() -> ThemeBuilder {
        ThemeBuilder::default()
    }

    /// Resolves the variant class according to the hierarchy:
    /// Level 2 (Component Override) -> Level 1 (Global Theme Fallback).
    #[must_use]
    pub fn resolve_variant_class(
        &self,
        component: &str,
        variant: &str,
        fallback_class: &str,
    ) -> String {
        if let Some(comp_override) = self.components.get(component) {
            if let Some(custom) = comp_override.variant_classes.get(variant) {
                return custom.clone();
            }
        }
        fallback_class.to_string()
    }

    /// Resolves the size class for a component using Level 2 -> Level 1.
    #[must_use]
    pub fn resolve_size_class(&self, component: &str, size: &str, fallback_class: &str) -> String {
        if let Some(comp_override) = self.components.get(component) {
            if let Some(custom) = comp_override.size_classes.get(size) {
                return custom.clone();
            }
        }
        fallback_class.to_string()
    }

    /// Returns the optional base class defined for the component (Level 2).
    #[must_use]
    pub fn resolve_component_base(&self, component: &str) -> Option<&str> {
        self.components
            .get(component)
            .and_then(|c| c.base_class.as_deref())
    }

    /// Resolves conditional modifiers for specific classes (Level 2 per-class).
    #[must_use]
    pub fn resolve_class_modifiers(&self, component: &str, instance_classes: &str) -> String {
        let mut modifiers = Vec::new();

        // Check component-specific modifiers
        if let Some(comp) = self.components.get(component) {
            for word in instance_classes.split_whitespace() {
                if let Some(m) = comp.class_modifiers.get(word) {
                    modifiers.push(m.as_str());
                }
            }
        }

        // Check global per-class overrides
        for word in instance_classes.split_whitespace() {
            if let Some(m) = self.class_overrides.get(word) {
                modifiers.push(m.as_str());
            }
        }

        modifiers.join(" ")
    }

    /// Resolves the shadow / glow class based on ElevationStyle and component configuration.
    #[must_use]
    pub fn resolve_elevation_class(&self, component: &str, override_glow: Option<bool>) -> String {
        if override_glow == Some(false) {
            return String::new();
        }

        // If the component has an explicit Level 2 shadow/glow override
        if let Some(comp) = self.components.get(component) {
            if let Some(custom_shadow) = &comp.shadow_class {
                return custom_shadow.clone();
            }
        }

        match self.elevation_style {
            ElevationStyle::Flat => String::new(),
            ElevationStyle::HardBlock => match component {
                "button" => "sd-comic-shadow-sm".to_string(),
                "card" => "sd-comic-shadow-lg".to_string(),
                "modal" => "sd-comic-shadow-xl".to_string(),
                "dropdown" => "sd-comic-shadow-md".to_string(),
                "badge" => "sd-comic-shadow-xs".to_string(),
                "alert" => "sd-comic-shadow-md".to_string(),
                _ => "sd-comic-shadow-sm".to_string(),
            },
            ElevationStyle::SoftElevated => match component {
                "button" => "shadow-sm".to_string(),
                "card" => "shadow-md".to_string(),
                "modal" => "shadow-xl".to_string(),
                _ => "shadow-md".to_string(),
            },
            ElevationStyle::NeonGlow => {
                if self.is_component_glow_enabled(component, override_glow) {
                    self.component_glow(component).to_string()
                } else {
                    String::new()
                }
            }
        }
    }

    fn css_variable_declarations(&self) -> String {
        let is_light = self.color_scheme == ColorScheme::Light;
        let raw_primary = self.primary_color.accent_hex();
        let safe_primary = if is_valid_hex_color(raw_primary) {
            raw_primary
        } else {
            "#a855f7"
        };

        let (accent, accent_strong, accent_soft, accent_soft_bg, accent_border, accent_fg, accent_glow, focus_ring, rgb) =
            match &self.primary_color {
                PrimaryColor::Violet if is_light => (
                    "#7c3aed".to_string(),
                    "#6d28d9".to_string(),
                    "rgba(124, 58, 237, 0.12)".to_string(),
                    "rgba(124, 58, 237, 0.08)".to_string(),
                    "rgba(124, 58, 237, 0.30)".to_string(),
                    "#ffffff".to_string(),
                    "rgba(124, 58, 237, 0.25)".to_string(),
                    "#7c3aed".to_string(),
                    (124, 58, 237),
                ),
                PrimaryColor::Violet => (
                    "#a855f7".to_string(),
                    "#c084fc".to_string(),
                    "rgba(168, 85, 247, 0.16)".to_string(),
                    "rgba(59, 7, 100, 0.4)".to_string(),
                    "rgba(168, 85, 247, 0.36)".to_string(),
                    "#ffffff".to_string(),
                    "rgba(168, 85, 247, 0.4)".to_string(),
                    "#c084fc".to_string(),
                    (168u8, 85u8, 247u8),
                ),
                PrimaryColor::Crimson if is_light => (
                    "#e11d48".to_string(),
                    "#be123c".to_string(),
                    "rgba(225, 29, 72, 0.12)".to_string(),
                    "rgba(225, 29, 72, 0.08)".to_string(),
                    "rgba(225, 29, 72, 0.30)".to_string(),
                    "#ffffff".to_string(),
                    "rgba(225, 29, 72, 0.25)".to_string(),
                    "#e11d48".to_string(),
                    (225, 29, 72),
                ),
                PrimaryColor::Crimson => (
                    "#ff1744".to_string(),
                    "#ff5277".to_string(),
                    "rgba(255, 23, 68, 0.16)".to_string(),
                    "rgba(76, 5, 25, 0.4)".to_string(),
                    "rgba(255, 23, 68, 0.36)".to_string(),
                    "#ffffff".to_string(),
                    "rgba(255, 23, 68, 0.45)".to_string(),
                    "#ff5277".to_string(),
                    (255, 23, 68),
                ),
                PrimaryColor::Cyan if is_light => (
                    "#0891b2".to_string(),
                    "#0e7490".to_string(),
                    "rgba(8, 145, 178, 0.12)".to_string(),
                    "rgba(8, 145, 178, 0.08)".to_string(),
                    "rgba(8, 145, 178, 0.30)".to_string(),
                    "#ffffff".to_string(),
                    "rgba(8, 145, 178, 0.25)".to_string(),
                    "#0891b2".to_string(),
                    (8, 145, 178),
                ),
                PrimaryColor::Cyan => (
                    "#00f0ff".to_string(),
                    "#80f7ff".to_string(),
                    "rgba(0, 240, 255, 0.16)".to_string(),
                    "rgba(8, 51, 68, 0.4)".to_string(),
                    "rgba(0, 240, 255, 0.36)".to_string(),
                    "#000000".to_string(),
                    "rgba(0, 240, 255, 0.45)".to_string(),
                    "#80f7ff".to_string(),
                    (0, 240, 255),
                ),
                PrimaryColor::Emerald if is_light => (
                    "#059669".to_string(),
                    "#047857".to_string(),
                    "rgba(5, 150, 105, 0.12)".to_string(),
                    "rgba(5, 150, 105, 0.08)".to_string(),
                    "rgba(5, 150, 105, 0.30)".to_string(),
                    "#ffffff".to_string(),
                    "rgba(5, 150, 105, 0.25)".to_string(),
                    "#059669".to_string(),
                    (5, 150, 105),
                ),
                PrimaryColor::Emerald => (
                    "#00ff9d".to_string(),
                    "#6ee7b7".to_string(),
                    "rgba(0, 255, 157, 0.16)".to_string(),
                    "rgba(2, 44, 34, 0.4)".to_string(),
                    "rgba(0, 255, 157, 0.36)".to_string(),
                    "#000000".to_string(),
                    "rgba(0, 255, 157, 0.45)".to_string(),
                    "#6ee7b7".to_string(),
                    (0, 255, 157),
                ),
                PrimaryColor::Obsidian if is_light => (
                    "#18181b".to_string(),
                    "#09090b".to_string(),
                    "rgba(24, 24, 27, 0.10)".to_string(),
                    "rgba(24, 24, 27, 0.08)".to_string(),
                    "rgba(24, 24, 27, 0.28)".to_string(),
                    "#ffffff".to_string(),
                    "rgba(24, 24, 27, 0.18)".to_string(),
                    "#18181b".to_string(),
                    (24, 24, 27),
                ),
                PrimaryColor::Obsidian => (
                    "#ffffff".to_string(),
                    "#ffffff".to_string(),
                    "rgba(255, 255, 255, 0.12)".to_string(),
                    "rgba(255, 255, 255, 0.1)".to_string(),
                    "rgba(255, 255, 255, 0.28)".to_string(),
                    "#000000".to_string(),
                    "rgba(255, 255, 255, 0.25)".to_string(),
                    "#ffffff".to_string(),
                    (255, 255, 255),
                ),
                PrimaryColor::Custom { css_prefix: Some(p), .. } if p == "cartoon" => (
                    "#ffcc00".to_string(),
                    "#000000".to_string(),
                    "rgba(255, 204, 0, 0.25)".to_string(),
                    "rgba(255, 204, 0, 0.35)".to_string(),
                    "#000000".to_string(),
                    "#000000".to_string(),
                    "transparent".to_string(),
                    "#000000".to_string(),
                    (255, 204, 0),
                ),
                PrimaryColor::Custom { .. } => {
                    let (r, g, b) = hex_to_rgb(safe_primary).unwrap_or((168, 85, 247));
                    let lum = 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
                    let fg = if lum > 186.0 { "#000000" } else { "#ffffff" };
                    let mix_target = if is_light { "black" } else { "white" };
                    (
                        safe_primary.to_string(),
                        format!("color-mix(in srgb, {safe_primary} 80%, {mix_target})"),
                        format!("rgba({r}, {g}, {b}, 0.16)"),
                        format!("rgba({r}, {g}, {b}, 0.2)"),
                        format!("rgba({r}, {g}, {b}, 0.4)"),
                        fg.to_string(),
                        format!("rgba({r}, {g}, {b}, 0.4)"),
                        safe_primary.to_string(),
                        (r, g, b),
                    )
                }
            };

        let (r, g, b) = rgb;
        let glow_strength = match self.glow_mode {
            GlowMode::Off => "0",
            GlowMode::Subtle => "0.5",
            GlowMode::Expressive => "1.0",
        };

        let surface_vars = if is_light {
            let s0 = if self.surface_0 == "#000000" || !is_valid_hex_color(&self.surface_0) {
                "#f4f4f6"
            } else {
                &self.surface_0
            };
            let s1 = if self.surface_1 == "#09090d" || !is_valid_hex_color(&self.surface_1) {
                "#ffffff"
            } else {
                &self.surface_1
            };
            let s2 = if self.surface_2 == "#111118" || !is_valid_hex_color(&self.surface_2) {
                "#f8f8fa"
            } else {
                &self.surface_2
            };
            let s3 = if self.surface_3 == "#181824" || !is_valid_hex_color(&self.surface_3) {
                "#ededf2"
            } else {
                &self.surface_3
            };
            format!(
                " color-scheme: light; \
                --sd-surface-void: {s0}; \
                --sd-surface-primary: {s1}; \
                --sd-surface-secondary: {s2}; \
                --sd-surface-tertiary: {s3}; \
                --sd-surface-elevated: {s1}; \
                --sd-surface-0: {s0}; \
                --sd-surface-1: {s1}; \
                --sd-surface-2: {s2}; \
                --sd-surface-3: {s3}; \
                --sd-text-primary: #09090b; \
                --sd-text-secondary: #52525b; \
                --sd-text-muted: #63636e; \
                --sd-text-inverse: #ffffff; \
                --sd-border-subtle: rgba(9, 9, 11, 0.08); \
                --sd-border-default: rgba(9, 9, 11, 0.16); \
                --sd-border-strong: rgba(9, 9, 11, 0.28);"
            )
        } else {
            let safe_s0 = if is_valid_hex_color(&self.surface_0) {
                &self.surface_0
            } else {
                "#000000"
            };
            let safe_s1 = if is_valid_hex_color(&self.surface_1) {
                &self.surface_1
            } else {
                "#09090d"
            };
            let safe_s2 = if is_valid_hex_color(&self.surface_2) {
                &self.surface_2
            } else {
                "#111118"
            };
            let safe_s3 = if is_valid_hex_color(&self.surface_3) {
                &self.surface_3
            } else {
                "#181824"
            };
            format!(
                " --sd-surface-void: {safe_s0}; \
                --sd-surface-primary: {safe_s1}; \
                --sd-surface-secondary: {safe_s2}; \
                --sd-surface-tertiary: {safe_s3}; \
                --sd-surface-0: {safe_s0}; \
                --sd-surface-1: {safe_s1}; \
                --sd-surface-2: {safe_s2}; \
                --sd-surface-3: {safe_s3};"
            )
        };

        format!(
            "--sd-primary-color: {accent}; \
            --sd-accent: {accent}; \
            --sd-accent-default: {accent}; \
            --sd-accent-rgb: {r}, {g}, {b}; \
            --sd-accent-strong: {accent_strong}; \
            --sd-accent-soft: {accent_soft}; \
            --sd-accent-soft-bg: {accent_soft_bg}; \
            --sd-accent-border: {accent_border}; \
            --sd-accent-fg: {accent_fg}; \
            --sd-accent-glow: {accent_glow}; \
            --sd-focus-ring: {focus_ring}; \
            --sd-highlight-color: rgba({r}, {g}, {b}, 0.28); \
            --sd-ring-color: {accent};{surface_vars} \
            --sd-glow-strength: {glow_strength};"
        )
    }

    /// Generates the CSS Custom Properties string to inject dynamically at runtime (DS-10, SC-15).
    #[must_use]
    pub fn to_css_variables(&self) -> String {
        let vars = self.css_variable_declarations();
        format!("@layer sd-theme {{ :root {{ {vars} }} }}")
    }

    /// Returns only the CSS variables as inline styles for scoped wrapping.
    #[must_use]
    pub fn to_inline_css_variables(&self) -> String {
        self.css_variable_declarations()
    }

    /// Computes glow values for each component based on primary color and mode (DS-13, DS-12, DS-02).
    fn calculate_glows(color: &PrimaryColor, mode: GlowMode) -> GlowTokens {
        if mode == GlowMode::Off {
            return GlowTokens::default();
        }

        let prefix = color.css_prefix();
        let is_subtle = mode == GlowMode::Subtle;

        match color {
            PrimaryColor::Violet => GlowTokens {
                glow: if is_subtle {
                    String::new()
                } else {
                    "glow-violet".to_string()
                },
                button: "sd-btn--glow".to_string(),
                card: if is_subtle {
                    String::new()
                } else {
                    "sd-card--hover-glow".to_string()
                },
                input: String::new(),
                badge: if is_subtle {
                    String::new()
                } else {
                    "sd-badge--glow".to_string()
                },
                modal: if is_subtle {
                    String::new()
                } else {
                    "sd-modal-dialog--glow".to_string()
                },
                alert: if is_subtle {
                    String::new()
                } else {
                    "sd-alert--glow-info".to_string()
                },
                dropdown: if is_subtle {
                    String::new()
                } else {
                    "sd-dropdown-menu--glow".to_string()
                },
                notification: if is_subtle {
                    String::new()
                } else {
                    "sd-toast--glow-info".to_string()
                },
                switch: "sd-switch__track--glow".to_string(),
                checkbox: "sd-checkbox__box--glow".to_string(),
                select: if is_subtle {
                    String::new()
                } else {
                    "sd-select-trigger--glow".to_string()
                },
                tooltip: if is_subtle {
                    String::new()
                } else {
                    "sd-tooltip__bubble--glow".to_string()
                },
                drawer: if is_subtle {
                    String::new()
                } else {
                    "sd-drawer-panel--glow".to_string()
                },
            },
            PrimaryColor::Obsidian => GlowTokens {
                glow: String::new(),
                button: "sd-btn--glow-obsidian".to_string(),
                card: if is_subtle {
                    String::new()
                } else {
                    "sd-card--hover-glow".to_string()
                },
                input: String::new(),
                badge: if is_subtle {
                    String::new()
                } else {
                    "sd-badge--glow".to_string()
                },
                modal: if is_subtle {
                    String::new()
                } else {
                    "sd-modal-dialog--glow".to_string()
                },
                alert: String::new(),
                dropdown: if is_subtle {
                    String::new()
                } else {
                    "sd-dropdown-menu--glow".to_string()
                },
                notification: String::new(),
                switch: "sd-switch__track--glow-obsidian".to_string(),
                checkbox: "sd-checkbox__box--glow".to_string(),
                select: String::new(),
                tooltip: String::new(),
                drawer: String::new(),
            },
            PrimaryColor::Crimson => GlowTokens {
                glow: if is_subtle {
                    String::new()
                } else {
                    "glow-crimson".to_string()
                },
                button: "sd-btn--glow-crimson".to_string(),
                card: if is_subtle {
                    String::new()
                } else {
                    "sd-card--hover-glow".to_string()
                },
                input: String::new(),
                badge: if is_subtle {
                    String::new()
                } else {
                    "sd-badge--glow".to_string()
                },
                modal: if is_subtle {
                    String::new()
                } else {
                    "sd-modal-dialog--glow".to_string()
                },
                alert: if is_subtle {
                    String::new()
                } else {
                    "sd-alert--glow-danger".to_string()
                },
                dropdown: if is_subtle {
                    String::new()
                } else {
                    "sd-dropdown-menu--glow".to_string()
                },
                notification: if is_subtle {
                    String::new()
                } else {
                    "sd-toast--glow-danger".to_string()
                },
                switch: "sd-switch__track--glow-crimson".to_string(),
                checkbox: "sd-checkbox__box--glow".to_string(),
                select: if is_subtle {
                    String::new()
                } else {
                    "sd-select-trigger--glow".to_string()
                },
                tooltip: if is_subtle {
                    String::new()
                } else {
                    "sd-tooltip__bubble--glow".to_string()
                },
                drawer: if is_subtle {
                    String::new()
                } else {
                    "sd-drawer-panel--glow".to_string()
                },
            },
            PrimaryColor::Cyan => GlowTokens {
                glow: if is_subtle {
                    String::new()
                } else {
                    "glow-cyan".to_string()
                },
                button: "sd-btn--glow-cyan".to_string(),
                card: if is_subtle {
                    String::new()
                } else {
                    "sd-card--hover-glow".to_string()
                },
                input: String::new(),
                badge: if is_subtle {
                    String::new()
                } else {
                    "sd-badge--glow".to_string()
                },
                modal: if is_subtle {
                    String::new()
                } else {
                    "sd-modal-dialog--glow".to_string()
                },
                alert: String::new(),
                dropdown: if is_subtle {
                    String::new()
                } else {
                    "sd-dropdown-menu--glow".to_string()
                },
                notification: String::new(),
                switch: "sd-switch__track--glow-cyan".to_string(),
                checkbox: "sd-checkbox__box--glow".to_string(),
                select: if is_subtle {
                    String::new()
                } else {
                    "sd-select-trigger--glow".to_string()
                },
                tooltip: if is_subtle {
                    String::new()
                } else {
                    "sd-tooltip__bubble--glow".to_string()
                },
                drawer: if is_subtle {
                    String::new()
                } else {
                    "sd-drawer-panel--glow".to_string()
                },
            },
            PrimaryColor::Emerald => GlowTokens {
                glow: if is_subtle {
                    String::new()
                } else {
                    "glow-emerald".to_string()
                },
                button: "sd-btn--glow-emerald".to_string(),
                card: if is_subtle {
                    String::new()
                } else {
                    "sd-card--hover-glow".to_string()
                },
                input: String::new(),
                badge: if is_subtle {
                    String::new()
                } else {
                    "sd-badge--glow".to_string()
                },
                modal: if is_subtle {
                    String::new()
                } else {
                    "sd-modal-dialog--glow".to_string()
                },
                alert: if is_subtle {
                    String::new()
                } else {
                    "sd-alert--glow-success".to_string()
                },
                dropdown: if is_subtle {
                    String::new()
                } else {
                    "sd-dropdown-menu--glow".to_string()
                },
                notification: if is_subtle {
                    String::new()
                } else {
                    "sd-toast--glow-success".to_string()
                },
                switch: "sd-switch__track--glow-emerald".to_string(),
                checkbox: "sd-checkbox__box--glow".to_string(),
                select: if is_subtle {
                    String::new()
                } else {
                    "sd-select-trigger--glow".to_string()
                },
                tooltip: if is_subtle {
                    String::new()
                } else {
                    "sd-tooltip__bubble--glow".to_string()
                },
                drawer: if is_subtle {
                    String::new()
                } else {
                    "sd-drawer-panel--glow".to_string()
                },
            },
            PrimaryColor::Custom { .. } => GlowTokens {
                glow: if is_subtle {
                    String::new()
                } else {
                    format!("glow-{}", prefix)
                },
                button: format!("sd-btn--glow-{}", prefix),
                card: if is_subtle {
                    String::new()
                } else {
                    format!("sd-card--glow-{}", prefix)
                },
                input: String::new(),
                badge: if is_subtle {
                    String::new()
                } else {
                    format!("sd-badge--glow-{}", prefix)
                },
                modal: if is_subtle {
                    String::new()
                } else {
                    format!("sd-modal-dialog--glow-{}", prefix)
                },
                alert: String::new(),
                dropdown: if is_subtle {
                    String::new()
                } else {
                    "sd-dropdown-menu--glow".to_string()
                },
                notification: String::new(),
                switch: format!("sd-switch__track--glow-{}", prefix),
                checkbox: "sd-checkbox__box--glow".to_string(),
                select: if is_subtle {
                    String::new()
                } else {
                    "sd-select-trigger--glow".to_string()
                },
                tooltip: if is_subtle {
                    String::new()
                } else {
                    "sd-tooltip__bubble--glow".to_string()
                },
                drawer: if is_subtle {
                    String::new()
                } else {
                    "sd-drawer-panel--glow".to_string()
                },
            },
        }
    }

    fn color_tokens(color: &PrimaryColor) -> ColorTokens {
        match color {
            PrimaryColor::Violet => ColorTokens {
                sidebar_link_active: "sd-sidebar-link--active".to_string(),
                border_accent: "sd-border-accent".to_string(),
                text_accent: "sd-text-accent".to_string(),
                text_accent_bright: "sd-text-accent-bright".to_string(),
                button_primary: "sd-btn--primary".to_string(),
                badge_primary: "sd-badge--primary".to_string(),
                banner: "sd-banner".to_string(),
            },
            PrimaryColor::Obsidian => ColorTokens {
                sidebar_link_active: "sd-sidebar-link--active-obsidian".to_string(),
                border_accent: "sd-border-accent".to_string(),
                text_accent: "sd-text-accent".to_string(),
                text_accent_bright: "sd-text-accent-bright".to_string(),
                button_primary: "sd-btn--primary-obsidian".to_string(),
                badge_primary: "sd-badge--default".to_string(),
                banner: "sd-banner sd-banner--obsidian".to_string(),
            },
            PrimaryColor::Crimson => ColorTokens {
                sidebar_link_active: "sd-sidebar-link--active-crimson".to_string(),
                border_accent: "sd-border-accent".to_string(),
                text_accent: "sd-text-accent".to_string(),
                text_accent_bright: "sd-text-accent-bright".to_string(),
                button_primary: "sd-btn--primary-crimson".to_string(),
                badge_primary: "sd-badge--danger".to_string(),
                banner: "sd-banner sd-banner--crimson".to_string(),
            },
            PrimaryColor::Cyan => ColorTokens {
                sidebar_link_active: "sd-sidebar-link--active-cyan".to_string(),
                border_accent: "sd-border-accent".to_string(),
                text_accent: "sd-text-accent".to_string(),
                text_accent_bright: "sd-text-accent-bright".to_string(),
                button_primary: "sd-btn--primary-cyan".to_string(),
                badge_primary: "sd-badge--primary".to_string(),
                banner: "sd-banner sd-banner--cyan".to_string(),
            },
            PrimaryColor::Emerald => ColorTokens {
                sidebar_link_active: "sd-sidebar-link--active-emerald".to_string(),
                border_accent: "sd-border-accent".to_string(),
                text_accent: "sd-text-accent".to_string(),
                text_accent_bright: "sd-text-accent-bright".to_string(),
                button_primary: "sd-btn--primary-emerald".to_string(),
                badge_primary: "sd-badge--success".to_string(),
                banner: "sd-banner sd-banner--emerald".to_string(),
            },
            PrimaryColor::Custom { .. } => {
                let prefix = color.css_prefix();
                ColorTokens {
                    sidebar_link_active: "sd-sidebar-link--active".to_string(),
                    border_accent: "sd-border-accent".to_string(),
                    text_accent: "sd-text-accent".to_string(),
                    text_accent_bright: "sd-text-accent-bright".to_string(),
                    button_primary: format!("sd-btn--primary-{}", prefix),
                    badge_primary: "sd-badge--primary".to_string(),
                    banner: "sd-banner".to_string(),
                }
            }
        }
    }

    /// Tema di default Shadow Design (Ultraviolet Obsidian: Nero profondo con accenti viola).
    #[must_use]
    pub fn shadow() -> Self {
        let glows = Self::calculate_glows(&PrimaryColor::Violet, GlowMode::Subtle);

        Self {
            name: "Ultraviolet Shadow".to_string(),
            color_scheme: ColorScheme::Dark,
            primary_color: PrimaryColor::Violet,
            radius_scale: RadiusScale::Medium,
            elevation_style: ElevationStyle::NeonGlow,
            glow_mode: GlowMode::Subtle,

            surface_0: "#000000".to_string(),
            surface_1: "#09090d".to_string(),
            surface_2: "#111118".to_string(),
            surface_3: "#181824".to_string(),

            root: "sd-root".to_string(),
            header: "sd-header".to_string(),
            sidebar: "sd-sidebar".to_string(),
            sidebar_link: "sd-sidebar-link".to_string(),
            sidebar_link_active: "sd-sidebar-link--active".to_string(),
            content: "sd-content".to_string(),
            surface: "sd-surface".to_string(),
            panel: "sd-panel".to_string(),
            banner: "sd-banner".to_string(),

            border: "sd-border".to_string(),
            border_subtle: "sd-border-subtle".to_string(),
            border_accent: "sd-border-accent".to_string(),
            text_accent: "sd-text-accent".to_string(),
            text_accent_bright: "sd-text-accent-bright".to_string(),
            glow: glows.glow,

            glow_button: glows.button,
            glow_card: glows.card,
            glow_input: glows.input,
            glow_badge: glows.badge,
            glow_modal: glows.modal,
            glow_alert: glows.alert,
            glow_dropdown: glows.dropdown,
            glow_notification: glows.notification,
            glow_switch: glows.switch,
            glow_checkbox: glows.checkbox,
            glow_select: glows.select,
            glow_tooltip: glows.tooltip,
            glow_drawer: glows.drawer,

            button_primary: "sd-btn--primary".to_string(),
            button_secondary: "sd-btn--secondary".to_string(),
            button_ghost: "sd-btn--ghost".to_string(),
            button_destructive: "sd-btn--destructive".to_string(),

            card_base: "sd-card".to_string(),
            card_header: "sd-card__header".to_string(),
            card_footer: "sd-card__footer".to_string(),
            card_shadow_none: "sd-card--shadow-none".to_string(),
            card_shadow_sm: "sd-card--shadow-sm".to_string(),
            card_shadow_md: "sd-card--shadow-md".to_string(),
            card_shadow_lg: "sd-card--shadow-lg".to_string(),
            card_shadow_xl: "sd-card--shadow-xl".to_string(),

            input_base: "sd-input".to_string(),
            input_normal_border: String::new(),
            input_error_border: "sd-input--error".to_string(),

            badge_default: "sd-badge--default".to_string(),
            badge_primary: "sd-badge--primary".to_string(),
            badge_success: "sd-badge--success".to_string(),
            badge_warning: "sd-badge--warning".to_string(),
            badge_danger: "sd-badge--danger".to_string(),
            badge_outline: "sd-badge--outline".to_string(),

            navbar_base: "sd-navbar".to_string(),

            modal_backdrop: "sd-modal-backdrop".to_string(),
            modal_dialog: "sd-modal-dialog".to_string(),
            modal_header: "sd-modal-dialog__header".to_string(),
            modal_close: "sd-modal-dialog__close".to_string(),

            alert_info: "sd-alert--info".to_string(),
            alert_success: "sd-alert--success".to_string(),
            alert_warning: "sd-alert--warning".to_string(),
            alert_danger: "sd-alert--danger".to_string(),
            alert_title_info: "sd-alert__title--info".to_string(),
            alert_title_success: "sd-alert__title--success".to_string(),
            alert_title_warning: "sd-alert__title--warning".to_string(),
            alert_title_danger: "sd-alert__title--danger".to_string(),

            components: HashMap::new(),
            class_overrides: HashMap::new(),
        }
    }

    /// Preset Obsidian Titanium (Monocromatico con accenti grafite).
    #[must_use]
    pub fn obsidian() -> Self {
        let mut t = Self::shadow();
        t.name = "Obsidian Titanium".to_string();
        t.apply_primary_color(PrimaryColor::Obsidian);
        t
    }

    /// Preset Crimson Phoenix.
    #[must_use]
    pub fn crimson() -> Self {
        let mut t = Self::shadow();
        t.name = "Crimson Phoenix".to_string();
        t.apply_primary_color(PrimaryColor::Crimson);
        t
    }

    /// Preset Cyber Cyan.
    #[must_use]
    pub fn cyan() -> Self {
        let mut t = Self::shadow();
        t.name = "Cyber Cyan".to_string();
        t.apply_primary_color(PrimaryColor::Cyan);
        t
    }

    /// Preset Emerald Matrix.
    #[must_use]
    pub fn emerald() -> Self {
        let mut t = Self::shadow();
        t.name = "Emerald Matrix".to_string();
        t.apply_primary_color(PrimaryColor::Emerald);
        t
    }

    /// Switches `color_scheme` and updates default dark/light surfaces accordingly
    /// (preserving custom user-defined surfaces).
    pub fn apply_color_scheme(&mut self, scheme: ColorScheme) {
        self.color_scheme = scheme;
        match scheme {
            ColorScheme::Light => {
                if self.surface_0 == "#000000" {
                    self.surface_0 = "#f4f4f6".to_string();
                }
                if self.surface_1 == "#09090d" {
                    self.surface_1 = "#ffffff".to_string();
                }
                if self.surface_2 == "#111118" {
                    self.surface_2 = "#f8f8fa".to_string();
                }
                if self.surface_3 == "#181824" {
                    self.surface_3 = "#ededf2".to_string();
                }
            }
            ColorScheme::Dark => {
                if self.surface_0 == "#f4f4f6" {
                    self.surface_0 = "#000000".to_string();
                }
                if self.surface_1 == "#ffffff" {
                    self.surface_1 = "#09090d".to_string();
                }
                if self.surface_2 == "#f8f8fa" {
                    self.surface_2 = "#111118".to_string();
                }
                if self.surface_3 == "#ededf2" {
                    self.surface_3 = "#181824".to_string();
                }
            }
        }
    }

    /// Fluent helper to set the `ColorScheme` (Dark or Light) on a `Theme`.
    #[must_use]
    pub fn with_color_scheme(mut self, scheme: ColorScheme) -> Self {
        self.apply_color_scheme(scheme);
        self
    }

    /// Light variant of the Ultraviolet Shadow preset.
    #[must_use]
    pub fn shadow_light() -> Self {
        let mut t = Self::shadow().with_color_scheme(ColorScheme::Light);
        t.name = "Ultraviolet Shadow (Light)".to_string();
        t
    }

    /// Light variant of the Obsidian Titanium preset.
    #[must_use]
    pub fn obsidian_light() -> Self {
        let mut t = Self::obsidian().with_color_scheme(ColorScheme::Light);
        t.name = "Obsidian Titanium (Light)".to_string();
        t
    }

    /// Light variant of the Crimson Phoenix preset.
    #[must_use]
    pub fn crimson_light() -> Self {
        let mut t = Self::crimson().with_color_scheme(ColorScheme::Light);
        t.name = "Crimson Phoenix (Light)".to_string();
        t
    }

    /// Light variant of the Cyber Cyan preset.
    #[must_use]
    pub fn cyan_light() -> Self {
        let mut t = Self::cyan().with_color_scheme(ColorScheme::Light);
        t.name = "Cyber Cyan (Light)".to_string();
        t
    }

    /// Light variant of the Emerald Matrix preset.
    #[must_use]
    pub fn emerald_light() -> Self {
        let mut t = Self::emerald().with_color_scheme(ColorScheme::Light);
        t.name = "Emerald Matrix (Light)".to_string();
        t
    }

    /// Native Preset: Cartoon Pop / Manga Neo-Brutalist (DS-09).
    #[must_use]
    pub fn cartoon() -> Self {
        let mut t = Self::shadow();
        t.name = "Cartoon Pop".to_string();
        t.color_scheme = ColorScheme::Light;
        t.primary_color = PrimaryColor::custom_with_prefix("Cartoon Yellow", "#FFCC00", "cartoon");
        t.radius_scale = RadiusScale::Sharp;
        t.elevation_style = ElevationStyle::HardBlock;
        t.glow_mode = GlowMode::Off;

        t.surface_0 = "#FBFAF3".to_string();
        t.surface_1 = "#FFFFFF".to_string();
        t.surface_2 = "#F4F4F4".to_string();
        t.surface_3 = "#EAE6DF".to_string();

        t.root = "sd-root sd-root--cartoon".to_string();
        t.header = "sd-header sd-header--cartoon".to_string();
        t.border = "border-3 border-black".to_string();
        t.border_accent = "border-4 border-black".to_string();
        t.text_accent = "text-[#FF3333]".to_string();
        t.text_accent_bright = "text-[#FFCC00]".to_string();

        t.button_primary = "sd-btn--primary-cartoon".to_string();
        t.button_secondary = "sd-btn--secondary-cartoon".to_string();
        t.card_base = "sd-card--comic".to_string();
        t.badge_primary = "sd-badge--primary-cartoon".to_string();

        // Level 2: Component configuration
        let mut btn_override = ComponentOverride::new();
        btn_override.base_class = Some("sd-btn--comic".to_string());
        btn_override
            .variant_classes
            .insert("primary".to_string(), "sd-btn--primary-cartoon".to_string());
        btn_override
            .variant_classes
            .insert("secondary".to_string(), "sd-btn--secondary-cartoon".to_string());
        t.components.insert("button".to_string(), btn_override);

        let mut card_override = ComponentOverride::new();
        card_override.base_class = Some("sd-card--comic".to_string());
        t.components.insert("card".to_string(), card_override);

        let mut badge_override = ComponentOverride::new();
        badge_override.base_class = Some("sd-badge--comic".to_string());
        t.components.insert("badge".to_string(), badge_override);

        t.apply_glow_mode(GlowMode::Off);
        t
    }

    /// Applies a primary color by updating only color tokens without destroying
    /// existing name, surfaces, components, and configurations (RS-06).
    pub fn apply_primary_color(&mut self, color: PrimaryColor) {
        let tokens = Self::color_tokens(&color);
        self.primary_color = color;
        self.sidebar_link_active = tokens.sidebar_link_active;
        self.border_accent = tokens.border_accent;
        self.text_accent = tokens.text_accent;
        self.text_accent_bright = tokens.text_accent_bright;
        self.button_primary = tokens.button_primary;
        self.badge_primary = tokens.badge_primary;
        self.banner = tokens.banner;
        self.apply_glow_mode(self.glow_mode);
    }

    /// Applies a global border-radius scale.
    pub fn apply_radius_scale(&mut self, radius: RadiusScale) {
        self.radius_scale = radius;
    }

    /// Applies a global elevation style.
    pub fn apply_elevation_style(&mut self, elevation: ElevationStyle) {
        self.elevation_style = elevation;
    }

    /// Applies a micro-glow intensity mode, recalculating all components.
    pub fn apply_glow_mode(&mut self, glow: GlowMode) {
        self.glow_mode = glow;
        let glows = Self::calculate_glows(&self.primary_color, glow);
        self.glow = glows.glow;
        self.glow_button = glows.button;
        self.glow_card = glows.card;
        self.glow_input = glows.input;
        self.glow_badge = glows.badge;
        self.glow_modal = glows.modal;
        self.glow_alert = glows.alert;
        self.glow_dropdown = glows.dropdown;
        self.glow_notification = glows.notification;
        self.glow_switch = glows.switch;
        self.glow_checkbox = glows.checkbox;
        self.glow_select = glows.select;
        self.glow_tooltip = glows.tooltip;
        self.glow_drawer = glows.drawer;
    }

    /// Returns the configured glow class for a given component (DS-12).
    #[must_use]
    pub fn component_glow(&self, component: &str) -> &str {
        match component {
            "button" => &self.glow_button,
            "card" => &self.glow_card,
            "input" => &self.glow_input,
            "badge" => &self.glow_badge,
            "modal" => &self.glow_modal,
            "alert" => &self.glow_alert,
            "dropdown" => &self.glow_dropdown,
            "notification" => &self.glow_notification,
            "switch" => &self.glow_switch,
            "checkbox" => &self.glow_checkbox,
            "select" => &self.glow_select,
            "tooltip" => &self.glow_tooltip,
            "drawer" => &self.glow_drawer,
            _ => &self.glow,
        }
    }

    /// Resolves whether glow is active for a component, taking the optional override into account.
    #[must_use]
    pub fn is_component_glow_enabled(&self, component: &str, override_glow: Option<bool>) -> bool {
        match override_glow {
            Some(enabled) => enabled,
            None => !self.component_glow(component).is_empty(),
        }
    }

    // Backward-compatible fluent builder methods
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    #[must_use]
    pub fn with_primary(mut self, button_primary: impl Into<String>) -> Self {
        self.button_primary = button_primary.into();
        self
    }

    #[must_use]
    pub fn with_card_base(mut self, card_base: impl Into<String>) -> Self {
        self.card_base = card_base.into();
        self
    }

    #[must_use]
    pub fn with_glow(mut self, glow: impl Into<String>) -> Self {
        self.glow = glow.into();
        self
    }

    #[must_use]
    pub fn with_elevation(mut self, elevation: ElevationStyle) -> Self {
        self.elevation_style = elevation;
        self
    }

    #[must_use]
    pub fn with_component_override(
        mut self,
        component: impl Into<String>,
        component_override: ComponentOverride,
    ) -> Self {
        self.components.insert(component.into(), component_override);
        self
    }

    #[must_use]
    pub fn with_class_override(
        mut self,
        target_class: impl Into<String>,
        replacement_or_extra: impl Into<String>,
    ) -> Self {
        self.class_overrides
            .insert(target_class.into(), replacement_or_extra.into());
        self
    }

    // Component helpers (RS-05)
    #[cfg(feature = "button")]
    #[must_use]
    pub fn button_variant_classes(&self, variant: ButtonVariant) -> &str {
        match variant {
            ButtonVariant::Primary => &self.button_primary,
            ButtonVariant::Secondary => &self.button_secondary,
            ButtonVariant::Ghost => &self.button_ghost,
            ButtonVariant::Destructive => &self.button_destructive,
        }
    }

    #[cfg(feature = "card")]
    #[must_use]
    pub fn card_shadow_classes(&self, shadow: CardShadow) -> &str {
        match shadow {
            CardShadow::None => &self.card_shadow_none,
            CardShadow::Sm => &self.card_shadow_sm,
            CardShadow::Md => &self.card_shadow_md,
            CardShadow::Lg => &self.card_shadow_lg,
            CardShadow::Xl => &self.card_shadow_xl,
        }
    }

    #[cfg(feature = "badge")]
    #[must_use]
    pub fn badge_variant_classes(&self, variant: BadgeVariant) -> &str {
        match variant {
            BadgeVariant::Default => &self.badge_default,
            BadgeVariant::Primary => &self.badge_primary,
            BadgeVariant::Success => &self.badge_success,
            BadgeVariant::Warning => &self.badge_warning,
            BadgeVariant::Danger => &self.badge_danger,
            BadgeVariant::Outline => &self.badge_outline,
        }
    }

    #[cfg(feature = "alert")]
    #[must_use]
    pub fn alert_variant_classes(&self, variant: AlertVariant) -> &str {
        match variant {
            AlertVariant::Info => &self.alert_info,
            AlertVariant::Success => &self.alert_success,
            AlertVariant::Warning => &self.alert_warning,
            AlertVariant::Danger => &self.alert_danger,
        }
    }

    #[cfg(feature = "alert")]
    #[must_use]
    pub fn alert_title_classes(&self, variant: AlertVariant) -> &str {
        match variant {
            AlertVariant::Info => &self.alert_title_info,
            AlertVariant::Success => &self.alert_title_success,
            AlertVariant::Warning => &self.alert_title_warning,
            AlertVariant::Danger => &self.alert_title_danger,
        }
    }

    #[must_use]
    pub fn input_border_class(&self, is_error: bool) -> &str {
        if is_error {
            &self.input_error_border
        } else {
            &self.input_normal_border
        }
    }
}

/// Builder avanzato per costruire temi in modo fluido ed ergonomico.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ThemeBuilder {
    theme: Theme,
}

impl ThemeBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.theme.name = name.into();
        self
    }

    #[must_use]
    pub fn color_scheme(mut self, scheme: ColorScheme) -> Self {
        self.theme.apply_color_scheme(scheme);
        self
    }

    #[must_use]
    pub fn primary_color(mut self, color: PrimaryColor) -> Self {
        self.theme.apply_primary_color(color);
        self
    }

    #[must_use]
    pub fn radius_scale(mut self, radius: RadiusScale) -> Self {
        self.theme.apply_radius_scale(radius);
        self
    }

    #[must_use]
    pub fn elevation_style(mut self, elevation: ElevationStyle) -> Self {
        self.theme.apply_elevation_style(elevation);
        self
    }

    #[must_use]
    pub fn glow_mode(mut self, glow: GlowMode) -> Self {
        self.theme.apply_glow_mode(glow);
        self
    }

    #[must_use]
    pub fn surface_0(mut self, val: impl Into<String>) -> Self {
        let s = val.into();
        if is_valid_hex_color(&s) {
            self.theme.surface_0 = s;
        }
        self
    }

    #[must_use]
    pub fn surface_1(mut self, val: impl Into<String>) -> Self {
        let s = val.into();
        if is_valid_hex_color(&s) {
            self.theme.surface_1 = s;
        }
        self
    }

    #[must_use]
    pub fn surface_2(mut self, val: impl Into<String>) -> Self {
        let s = val.into();
        if is_valid_hex_color(&s) {
            self.theme.surface_2 = s;
        }
        self
    }

    #[must_use]
    pub fn surface_3(mut self, val: impl Into<String>) -> Self {
        let s = val.into();
        if is_valid_hex_color(&s) {
            self.theme.surface_3 = s;
        }
        self
    }

    /// Level 2 customization for a specific component.
    #[must_use]
    pub fn override_component(
        mut self,
        component: impl Into<String>,
        config_fn: impl FnOnce(ComponentOverride) -> ComponentOverride,
    ) -> Self {
        let key = component.into();
        let existing = self.theme.components.remove(&key).unwrap_or_default();
        let updated = config_fn(existing);
        self.theme.components.insert(key, updated);
        self
    }

    /// Level 2 customization for a specific target class.
    #[must_use]
    pub fn override_class(
        mut self,
        target_class: impl Into<String>,
        modifier: impl Into<String>,
    ) -> Self {
        self.theme
            .class_overrides
            .insert(target_class.into(), modifier.into());
        self
    }

    #[must_use]
    pub fn build(self) -> Theme {
        self.theme
    }
}

/// Provider per iniettare il tema reattivo nel Context Dioxus (RS-07, DS-02, DS-10).
#[component]
pub fn ThemeProvider(
    #[props(default)] theme: Option<Signal<Theme>>,
    #[props(default)] persist_key: Option<String>,
    children: Element,
) -> Element {
    let owned = use_signal(Theme::default);
    #[allow(unused_mut)]
    let mut active_theme = theme.unwrap_or(owned);
    use_context_provider(|| active_theme);

    #[cfg(feature = "serde")]
    {
        let mut is_restored = use_signal(|| persist_key.is_none());
        if let Some(storage_key) = persist_key.clone() {
            use_hook(move || {
                let sk = storage_key.clone();
                spawn(async move {
                    let js = format!(
                        r#"
                        try {{
                            return (typeof window !== "undefined" && window.localStorage)
                                ? (window.localStorage.getItem("{sk}") || "")
                                : "";
                        }} catch(e) {{
                            return "";
                        }}
                        "#
                    );
                    let eval = document::eval(&js);
                    if let Ok(val) = eval.await {
                        if let Some(json_str) = val.as_str() {
                            if !json_str.is_empty() {
                                if let Ok(loaded) = serde_json::from_str::<Theme>(json_str) {
                                    *active_theme.write() = loaded;
                                }
                            }
                        }
                    }
                    is_restored.set(true);
                });
            });

            let save_key = persist_key.unwrap_or_default();
            use_effect(move || {
                if !is_restored() {
                    return;
                }
                let current = active_theme();
                if let Ok(json) = serde_json::to_string(&current) {
                    let sk = save_key.clone();
                    spawn(async move {
                        let js_str = serde_json::to_string(&json).unwrap_or_default();
                        let eval = document::eval(&format!(
                            r#"
                            try {{
                                if (typeof window !== "undefined" && window.localStorage) {{
                                    window.localStorage.setItem("{sk}", {js_str});
                                }}
                            }} catch(e) {{}}
                            "#
                        ));
                        let _ = eval.await;
                    });
                }
            });
        }
    }

    let theme_val = active_theme.read();
    let prefix = theme_val.primary_color.css_prefix();
    let radius_class = match theme_val.radius_scale {
        RadiusScale::Sharp => "sd-radius-sharp",
        RadiusScale::Medium => "sd-radius-medium",
        RadiusScale::Soft => "sd-radius-soft",
    };
    let glow_class = match theme_val.glow_mode {
        GlowMode::Off => "sd-glow-off",
        GlowMode::Subtle => "sd-glow-subtle",
        GlowMode::Expressive => "sd-glow-expressive",
    };
    let scheme_class = theme_val.color_scheme.scheme_class();
    let scheme_attr = theme_val.color_scheme.attr_value();
    let css_vars = theme_val.to_css_variables();
    let inline_vars = theme_val.to_inline_css_variables();

    rsx! {
        div {
            class: "sd-theme-wrapper sd-theme-{prefix} {radius_class} {glow_class} {scheme_class}",
            "data-sd-theme": "{prefix}",
            "data-sd-color-scheme": "{scheme_attr}",
            style: "display: contents; {inline_vars}",
            document::Style { "{css_vars}" }
            {children}
        }
    }
}

/// Hook per accedere e modificare il tema attivo (RS-07).
pub fn use_theme() -> Signal<Theme> {
    match try_use_context::<Signal<Theme>>() {
        Some(s) => s,
        None => {
            #[cfg(debug_assertions)]
            {
                static WARNED: std::sync::atomic::AtomicBool =
                    std::sync::atomic::AtomicBool::new(false);
                if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                    eprintln!(
                        "Warning: `use_theme()` called without an ancestor `ThemeProvider`. Using shared root context fallback."
                    );
                }
            }
            let rt = dioxus_core::Runtime::current();
            let sig = Signal::new_in_scope(Theme::default(), ScopeId::ROOT);
            rt.provide_context(ScopeId::ROOT, sig)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_primary_color_custom_classes() {
        let custom = PrimaryColor::custom("Brand", "#ff8800");
        assert_eq!(custom.css_prefix(), "custom");
        assert_eq!(custom.hex(), "#ff8800");

        let themed = Theme::builder().primary_color(custom).build();
        assert_eq!(themed.button_primary, "sd-btn--primary-custom");
    }

    #[test]
    fn test_primary_color_custom_with_prefix_sanitized() {
        let custom = PrimaryColor::custom_with_prefix("Brand", "#ff8800", "My Brand_123!");
        assert_eq!(custom.css_prefix(), "my-brand-123");
    }

    #[test]
    fn test_hex_color_validation() {
        assert!(is_valid_hex_color("#fff"));
        assert!(is_valid_hex_color("#ffffff"));
        assert!(is_valid_hex_color("#123456aa"));
        assert!(!is_valid_hex_color(""));
        assert!(!is_valid_hex_color("fff"));
        assert!(!is_valid_hex_color("#12"));
        assert!(!is_valid_hex_color("#123456789"));
        assert!(!is_valid_hex_color("#${alert(1)}"));
    }

    #[test]
    fn test_builder_preserves_overrides_when_changing_color() {
        let theme = Theme::builder()
            .override_component("button", |o| o.with_base_class("my-btn"))
            .primary_color(PrimaryColor::Crimson)
            .build();
        assert_eq!(theme.primary_color, PrimaryColor::Crimson);
        assert_eq!(theme.resolve_component_base("button"), Some("my-btn"));
    }

    #[test]
    fn test_cartoon_apply_primary_color_keeps_components() {
        let mut theme = Theme::cartoon();
        theme.apply_primary_color(PrimaryColor::Crimson);
        assert_eq!(theme.primary_color, PrimaryColor::Crimson);
        assert!(theme.components.contains_key("button"));
        assert_eq!(theme.root, "sd-root sd-root--cartoon");
    }

    #[test]
    fn test_vivid_violet_accent() {
        assert_eq!(PrimaryColor::Violet.hex(), "#a855f7");
        assert_eq!(PrimaryColor::Violet.accent_hex(), "#a855f7");
        assert_eq!(PrimaryColor::Violet.shadow_hex(), "#3b0764");
    }

    #[test]
    fn test_glow_modes_different() {
        let mut theme = Theme::shadow();
        theme.apply_glow_mode(GlowMode::Off);
        assert!(theme.glow_button.is_empty());
        assert!(theme.glow_card.is_empty());

        theme.apply_glow_mode(GlowMode::Subtle);
        assert!(!theme.glow_button.is_empty());
        assert!(
            theme.glow_card.is_empty(),
            "Cards should not glow in Subtle mode"
        );

        theme.apply_glow_mode(GlowMode::Expressive);
        assert!(!theme.glow_button.is_empty());
        assert!(
            !theme.glow_card.is_empty(),
            "Cards should glow in Expressive mode"
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_theme_serde_missing_fields() {
        let json = r#"{"name": "Saved Theme", "primary_color": "Violet"}"#;
        let deserialized: Result<Theme, _> = serde_json::from_str(json);
        assert!(
            deserialized.is_ok(),
            "Theme should deserialize with missing fields: {:?}",
            deserialized.err()
        );
        let theme = deserialized.unwrap();
        assert_eq!(theme.name, "Saved Theme");
        assert_eq!(theme.primary_color, PrimaryColor::Violet);
        assert_eq!(theme.radius_scale, RadiusScale::Medium);
    }

    #[test]
    fn test_shadow_void_pure_black_and_layer() {
        let theme = Theme::shadow();
        assert_eq!(theme.surface_0, "#000000");
        assert_eq!(theme.border, "sd-border");
        assert_eq!(theme.border_subtle, "sd-border-subtle");
        assert_eq!(theme.border_accent, "sd-border-accent");
        assert_eq!(theme.text_accent, "sd-text-accent");
        assert_eq!(theme.text_accent_bright, "sd-text-accent-bright");

        let css = theme.to_css_variables();
        assert!(css.starts_with("@layer sd-theme {"));
        assert!(css.contains("--sd-surface-void: #000000;"));
        assert!(css.contains("--sd-surface-primary: #09090d;"));
        assert!(css.contains("--sd-surface-secondary: #111118;"));
        assert!(css.contains("--sd-surface-tertiary: #181824;"));
        assert!(css.contains("--sd-surface-0: #000000;"));
        assert!(css.contains("--sd-surface-1: #09090d;"));
        assert!(css.contains("--sd-surface-2: #111118;"));
        assert!(css.contains("--sd-surface-3: #181824;"));
        assert!(css.contains("--sd-glow-strength: 0.5;"));
    }

    #[test]
    fn test_css_variables_respects_light_scheme() {
        let mut theme = Theme::shadow();
        theme.apply_color_scheme(ColorScheme::Light);
        let css = theme.to_css_variables();
        let inline = theme.to_inline_css_variables();
        assert!(css.contains("color-scheme: light;"));
        assert!(css.contains("--sd-surface-void: #f4f4f6;"));
        assert!(css.contains("--sd-surface-primary: #ffffff;"));
        assert!(inline.contains("--sd-surface-void: #f4f4f6;"));
        assert!(css.contains("--sd-accent: #7c3aed;"));
    }

    #[test]
    fn test_light_presets_and_color_scheme_toggle() {
        let obs_light = Theme::obsidian_light();
        assert_eq!(obs_light.color_scheme, ColorScheme::Light);
        assert_eq!(obs_light.surface_0, "#f4f4f6");
        assert_eq!(obs_light.surface_1, "#ffffff");
        let obs_css = obs_light.to_css_variables();
        assert!(obs_css.contains("--sd-accent: #18181b;"));
        assert!(obs_css.contains("--sd-surface-void: #f4f4f6;"));

        let mut toggled = Theme::obsidian();
        toggled.apply_color_scheme(ColorScheme::Light);
        assert_eq!(toggled.surface_0, "#f4f4f6");
        toggled.apply_color_scheme(ColorScheme::Dark);
        assert_eq!(toggled.surface_0, "#000000");

        for preset in [
            Theme::shadow_light(),
            Theme::crimson_light(),
            Theme::cyan_light(),
            Theme::emerald_light(),
        ] {
            assert_eq!(preset.color_scheme, ColorScheme::Light);
            assert_eq!(preset.surface_0, "#f4f4f6");
        }

        let built = Theme::builder().color_scheme(ColorScheme::Light).build();
        assert_eq!(built.color_scheme, ColorScheme::Light);
        assert_eq!(built.surface_0, "#f4f4f6");
    }

    #[test]
    fn test_css_variables_custom_accent_vars() {
        let theme = Theme::builder()
            .primary_color(PrimaryColor::custom("Brand Amber", "#ff8800"))
            .build();
        let css = theme.to_css_variables();
        assert!(css.contains("--sd-accent: #ff8800;"));
        assert!(css.contains("--sd-accent-default: #ff8800;"));
        assert!(css.contains("--sd-accent-rgb: 255, 136, 0;"));
        assert!(css.contains("--sd-accent-strong:"));
        assert!(css.contains("--sd-accent-soft: rgba(255, 136, 0, 0.16);"));
        assert!(css.contains("--sd-accent-soft-bg: rgba(255, 136, 0, 0.2);"));
        assert!(css.contains("--sd-accent-border: rgba(255, 136, 0, 0.4);"));
        assert!(css.contains("--sd-accent-fg: #ffffff;"));
        assert!(css.contains("--sd-accent-glow: rgba(255, 136, 0, 0.4);"));
        assert!(css.contains("--sd-focus-ring: #ff8800;"));
    }

    #[test]
    fn test_radius_scale_semantic_classes() {
        assert_eq!(RadiusScale::Sharp.sm(), "sd-radius-sharp");
        assert_eq!(RadiusScale::Sharp.md(), "sd-radius-sharp");
        assert_eq!(RadiusScale::Sharp.lg(), "sd-radius-sharp");

        assert_eq!(RadiusScale::Medium.sm(), "sd-radius-sm");
        assert_eq!(RadiusScale::Medium.md(), "sd-radius-md");
        assert_eq!(RadiusScale::Medium.lg(), "sd-radius-lg");

        assert_eq!(RadiusScale::Soft.sm(), "sd-radius-sm");
        assert_eq!(RadiusScale::Soft.md(), "sd-radius-md");
        assert_eq!(RadiusScale::Soft.lg(), "sd-radius-lg");
    }
}
