//! Programmatic `Dynamic` theme and composable Rust helper functions.

use std::collections::BTreeMap;

use super::tokens::{contrast_fg, hex_to_rgb, is_valid_hex_color, ColorScheme, GlowLevel, RadiusPreset};

/// The accent hex stored by [`apply_accent_color`] and the seed for lazy
/// `--sd-accent*` palette derivation in [`DynamicTheme::to_inline_css_variables`].
const DEFAULT_ACCENT: &str = "#a855f7";

/// `--sd-accent*` tokens owned by [`apply_accent_color`] and re-derived from the
/// current [`ColorScheme`] on emit, so accent and scheme can be set in any order.
const ACCENT_TOKENS: [&str; 13] = [
    "--sd-primary-color",
    "--sd-accent",
    "--sd-accent-default",
    "--sd-accent-rgb",
    "--sd-accent-strong",
    "--sd-accent-soft",
    "--sd-accent-soft-bg",
    "--sd-accent-border",
    "--sd-accent-fg",
    "--sd-accent-glow",
    "--sd-focus-ring",
    "--sd-highlight-color",
    "--sd-ring-color",
];

/// Returns true if `name` is a valid CSS custom-property name (must start with
/// `--` and contain only `[a-zA-Z0-9-_]`).
#[must_use]
pub fn is_valid_token_name(name: &str) -> bool {
    name.starts_with("--")
        && name.len() > 2
        && name[2..].bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Returns true if `value` is safe to emit inside an inline `style` attribute:
/// non-empty, no `; { } < > " '` and no control characters. Parentheses are
/// allowed so CSS functions like `color-mix(...)` and `rgba(...)` work.
#[must_use]
pub fn is_valid_token_value(value: &str) -> bool {
    !value.trim().is_empty()
        && value.bytes().all(|b| !b";{}<>\"'".contains(&b) && !b.is_ascii_control())
}

/// Programmatic theme backed by a flat map of `--sd-*` CSS custom properties.
#[derive(Clone, PartialEq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DynamicTheme {
    pub color_scheme: ColorScheme,
    pub tokens: BTreeMap<String, String>,
}

impl DynamicTheme {
    /// Creates an empty `DynamicTheme` with no token overrides.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Creates a `DynamicTheme` pre-populated with the `Shadow` dark baseline tokens.
    #[must_use]
    pub fn shadow_base() -> Self {
        let mut t = Self::empty();
        apply_accent_color(&mut t, "#a855f7");
        set_surface_scale(&mut t, "#000000", "#09090d", "#111118", "#181824");
        set_radius_preset(&mut t, RadiusPreset::Medium);
        set_glow_level(&mut t, GlowLevel::Subtle);
        t
    }

    /// Returns a fluent `DynamicThemeBuilder`.
    #[must_use]
    pub fn builder() -> DynamicThemeBuilder {
        DynamicThemeBuilder {
            theme: Self::empty(),
        }
    }

    /// Sets a single `--sd-*` CSS custom property. Invalid names or values are
    /// rejected as a no-op.
    pub fn set_token(&mut self, name: &str, value: &str) {
        let key = if name.starts_with("--") {
            name.to_string()
        } else {
            format!("--sd-{name}")
        };
        if !is_valid_token_name(&key) || !is_valid_token_value(value) {
            return;
        }
        self.tokens.insert(key, value.to_string());
    }

    /// Removes a token override.
    pub fn remove_token(&mut self, name: &str) {
        let key = if name.starts_with("--") {
            name.to_string()
        } else {
            format!("--sd-{name}")
        };
        self.tokens.remove(&key);
    }

    /// Formats all tokens as inline CSS declarations. Accent-derived tokens are
    /// re-derived from the current [`ColorScheme`], and invalid entries left by
    /// deserialization are skipped.
    #[must_use]
    pub fn to_inline_css_variables(&self) -> String {
        let accent = self
            .tokens
            .get("--sd-accent")
            .filter(|hex| is_valid_hex_color(hex))
            .map(String::as_str)
            .unwrap_or(DEFAULT_ACCENT);
        let palette = accent_palette(accent, self.color_scheme);
        let mut out = String::new();
        for (k, v) in &self.tokens {
            if ACCENT_TOKENS.contains(&k.as_str()) {
                continue; // re-emitted from the palette below (current scheme)
            }
            if is_valid_token_name(k) && is_valid_token_value(v) {
                out.push_str(k);
                out.push_str(": ");
                out.push_str(v);
                out.push_str("; ");
            }
        }
        out.push_str(&palette);
        out
    }

    /// Formats all tokens wrapped in `@layer overrides { :root { ... } }`.
    #[must_use]
    pub fn to_css_variables(&self) -> String {
        if self.tokens.is_empty() {
            return String::new();
        }
        let vars = self.to_inline_css_variables();
        format!("@layer overrides {{ :root {{ {vars} }} }}")
    }
}

/// Fluent builder for `DynamicTheme`.
#[derive(Clone, Debug, Default)]
pub struct DynamicThemeBuilder {
    theme: DynamicTheme,
}

impl DynamicThemeBuilder {
    #[must_use]
    pub fn color_scheme(mut self, scheme: ColorScheme) -> Self {
        set_color_scheme(&mut self.theme, scheme);
        self
    }

    #[must_use]
    pub fn accent(mut self, hex: &str) -> Self {
        apply_accent_color(&mut self.theme, hex);
        self
    }

    #[must_use]
    pub fn surfaces(mut self, s0: &str, s1: &str, s2: &str, s3: &str) -> Self {
        set_surface_scale(&mut self.theme, s0, s1, s2, s3);
        self
    }

    #[must_use]
    pub fn radius(mut self, preset: RadiusPreset) -> Self {
        set_radius_preset(&mut self.theme, preset);
        self
    }

    #[must_use]
    pub fn glow(mut self, level: GlowLevel) -> Self {
        set_glow_level(&mut self.theme, level);
        self
    }

    #[must_use]
    pub fn token(mut self, name: &str, value: &str) -> Self {
        self.theme.set_token(name, value);
        self
    }

    #[must_use]
    pub fn build(self) -> DynamicTheme {
        self.theme
    }
}

/// Computes the full `--sd-accent*` palette declarations for `hex` under
/// `scheme`, ordered by token name for deterministic output.
fn accent_palette(hex: &str, scheme: ColorScheme) -> String {
    let safe = if is_valid_hex_color(hex) {
        hex
    } else {
        DEFAULT_ACCENT
    };
    let (r, g, b) = hex_to_rgb(safe).unwrap_or((168, 85, 247));
    let fg = contrast_fg(r, g, b);
    let mix_target = match scheme {
        ColorScheme::Light => "black",
        ColorScheme::Dark => "white",
    };
    let palette = BTreeMap::from([
        ("--sd-primary-color", safe.to_string()),
        ("--sd-accent", safe.to_string()),
        ("--sd-accent-default", safe.to_string()),
        ("--sd-accent-rgb", format!("{r}, {g}, {b}")),
        (
            "--sd-accent-strong",
            format!("color-mix(in srgb, {safe} 80%, {mix_target})"),
        ),
        ("--sd-accent-soft", format!("rgba({r}, {g}, {b}, 0.16)")),
        ("--sd-accent-soft-bg", format!("rgba({r}, {g}, {b}, 0.2)")),
        ("--sd-accent-border", format!("rgba({r}, {g}, {b}, 0.4)")),
        ("--sd-accent-fg", fg.to_string()),
        ("--sd-accent-glow", format!("rgba({r}, {g}, {b}, 0.4)")),
        ("--sd-focus-ring", safe.to_string()),
        ("--sd-highlight-color", format!("rgba({r}, {g}, {b}, 0.28)")),
        ("--sd-ring-color", safe.to_string()),
    ]);
    let mut out = String::new();
    for (k, v) in &palette {
        out.push_str(k);
        out.push_str(": ");
        out.push_str(v);
        out.push_str("; ");
    }
    out
}

/// Stores the accent token for later palette derivation. Invalid hex is ignored.
pub fn apply_accent_color(theme: &mut DynamicTheme, hex: &str) {
    if !is_valid_hex_color(hex) {
        return;
    }
    theme.set_token("--sd-accent", hex);
}

/// Sets the 4-level surface hierarchy (`--sd-surface-void` / `primary` / `secondary` / `tertiary`).
pub fn set_surface_scale(theme: &mut DynamicTheme, s0: &str, s1: &str, s2: &str, s3: &str) {
    theme.set_token("--sd-surface-void", s0);
    theme.set_token("--sd-surface-primary", s1);
    theme.set_token("--sd-surface-secondary", s2);
    theme.set_token("--sd-surface-tertiary", s3);
    theme.set_token("--sd-surface-elevated", s1);
    theme.set_token("--sd-surface-0", s0);
    theme.set_token("--sd-surface-1", s1);
    theme.set_token("--sd-surface-2", s2);
    theme.set_token("--sd-surface-3", s3);
}

/// Sets `color_scheme` on `DynamicTheme` and updates default surfaces and text if not customized.
pub fn set_color_scheme(theme: &mut DynamicTheme, scheme: ColorScheme) {
    theme.color_scheme = scheme;
    match scheme {
        ColorScheme::Light => {
            set_surface_scale(theme, "#f4f4f6", "#ffffff", "#f8f8fa", "#ededf2");
            theme.set_token("--sd-text-primary", "#09090b");
            theme.set_token("--sd-text-secondary", "#52525b");
            theme.set_token("--sd-text-muted", "#63636e");
            theme.set_token("--sd-text-inverse", "#ffffff");
        }
        ColorScheme::Dark => {
            set_surface_scale(theme, "#000000", "#09090d", "#111118", "#181824");
            theme.set_token("--sd-text-primary", "#f4f4f5");
            theme.set_token("--sd-text-secondary", "#a1a1aa");
            theme.set_token("--sd-text-muted", "#71717a");
            theme.set_token("--sd-text-inverse", "#09090b");
        }
    }
}

/// Sets `--sd-radius-xs..lg` from a `RadiusPreset`.
pub fn set_radius_preset(theme: &mut DynamicTheme, preset: RadiusPreset) {
    let (xs, sm, md, lg) = preset.css_values();
    theme.set_token("--sd-radius-xs", xs);
    theme.set_token("--sd-radius-sm", sm);
    theme.set_token("--sd-radius-md", md);
    theme.set_token("--sd-radius-lg", lg);
}

/// Sets `--sd-glow-strength` from a `GlowLevel`.
pub fn set_glow_level(theme: &mut DynamicTheme, level: GlowLevel) {
    theme.set_token("--sd-glow-strength", level.strength());
}

/// Applies a slice of `(token_name, value)` overrides to `DynamicTheme`.
pub fn apply_dynamic_overrides(theme: &mut DynamicTheme, overrides: &[(&str, &str)]) {
    for (k, v) in overrides {
        theme.set_token(k, v);
    }
}