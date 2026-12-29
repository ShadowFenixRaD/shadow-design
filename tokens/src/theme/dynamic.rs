//! Programmatic `Dynamic` theme and composable Rust helper functions.

use std::collections::{BTreeMap, BTreeSet};

use super::tokens::{contrast_fg, hex_to_rgb, is_valid_hex_color, ColorScheme, GlowLevel, RadiusPreset};

/// `skip_serializing_if` helper for the `strict_namespace` flag.
#[cfg(feature = "serde")]
fn is_false(b: &bool) -> bool {
    !*b
}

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

/// Stricter emit-time value check used by
/// [`DynamicTheme::to_inline_css_variables`] (and therefore
/// [`DynamicTheme::to_css_variables`]).
///
/// In addition to [`is_valid_token_value`], it rejects values containing
/// `url(...)`, `var(...)` or CSS comments (`/* ... */`): those constructs can
/// escape the declaration context or pull in external resources even without
/// the `;`/`{` characters already filtered (issue #103). Matching is
/// case-insensitive.
#[must_use]
pub fn is_emit_safe_token_value(value: &str) -> bool {
    if !is_valid_token_value(value) {
        return false;
    }
    let lower = value.to_ascii_lowercase();
    !lower.contains("url(")
        && !lower.contains("var(")
        && !lower.contains("/*")
        && !lower.contains("*/")
}

/// Normalizes a token name: names already starting with `--` are kept as-is,
/// bare names are prefixed with `--sd-`.
fn normalize_token_name(name: &str) -> String {
    if name.starts_with("--") {
        name.to_string()
    } else {
        format!("--sd-{name}")
    }
}

/// Programmatic theme backed by a flat map of `--sd-*` CSS custom properties.
#[derive(Clone, PartialEq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DynamicTheme {
    pub color_scheme: ColorScheme,
    pub tokens: BTreeMap<String, String>,
    /// Tokens explicitly set by the caller via [`DynamicTheme::set_token`]
    /// (directly or through [`set_surface_scale`]). [`set_color_scheme`]
    /// never overwrites these (issue #103).
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "BTreeSet::is_empty"))]
    customized: BTreeSet<String>,
    /// When true, [`DynamicTheme::set_token`] and [`DynamicTheme::remove_token`]
    /// only accept names in the `--sd-*` namespace. Off by default so existing
    /// callers keep working (issue #103); enable via [`DynamicTheme::strict`],
    /// [`DynamicTheme::set_strict_namespace`] or
    /// [`DynamicThemeBuilder::strict_namespace`].
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    strict_namespace: bool,
}

impl DynamicTheme {
    /// Creates a [`DynamicTheme`] with strict `--sd-*` namespace enforcement
    /// enabled for [`DynamicTheme::set_token`] / [`DynamicTheme::remove_token`].
    #[must_use]
    pub fn strict() -> Self {
        Self {
            strict_namespace: true,
            ..Self::default()
        }
    }

    /// Enables or disables strict `--sd-*` namespace enforcement.
    pub fn set_strict_namespace(&mut self, strict: bool) {
        self.strict_namespace = strict;
    }

    /// Returns whether strict `--sd-*` namespace enforcement is enabled.
    #[must_use]
    pub fn is_strict_namespace(&self) -> bool {
        self.strict_namespace
    }

    /// Returns the set of tokens explicitly customized by the caller (see
    /// [`DynamicTheme::set_token`]). [`set_color_scheme`] will not overwrite
    /// them.
    #[must_use]
    pub fn customized_tokens(&self) -> &BTreeSet<String> {
        &self.customized
    }

    /// Inserts a token unconditionally, without marking it customized and
    /// without scheme-overwrite protection. Used for baseline/preset values
    /// that [`set_color_scheme`] is allowed to replace.
    fn set_token_baseline(&mut self, name: &str, value: &str) {
        if is_valid_token_name(name) && is_valid_token_value(value) {
            self.tokens.insert(name.to_string(), value.to_string());
        }
    }

    /// Inserts a token only when the caller has not customized it, and never
    /// marks it customized. Used by [`set_color_scheme`].
    fn set_token_scheme_default(&mut self, name: &str, value: &str) {
        if self.customized.contains(name) {
            return;
        }
        self.set_token_baseline(name, value);
    }

    /// Returns whether a normalized token name is accepted under the current
    /// namespace policy.
    fn accepts_token_name(&self, key: &str) -> bool {
        !self.strict_namespace || key.starts_with("--sd-")
    }

    /// Baseline variant of `set_surface_scale` used by
    /// [`DynamicTheme::shadow_base`]: does not mark surfaces customized.
    fn set_surface_scale_baseline(&mut self, s0: &str, s1: &str, s2: &str, s3: &str) {
        self.set_token_baseline("--sd-surface-void", s0);
        self.set_token_baseline("--sd-surface-primary", s1);
        self.set_token_baseline("--sd-surface-secondary", s2);
        self.set_token_baseline("--sd-surface-tertiary", s3);
        self.set_token_baseline("--sd-surface-elevated", s1);
        self.set_token_baseline("--sd-surface-0", s0);
        self.set_token_baseline("--sd-surface-1", s1);
        self.set_token_baseline("--sd-surface-2", s2);
        self.set_token_baseline("--sd-surface-3", s3);
    }

    /// Baseline variant of [`set_radius_preset`] used by
    /// [`DynamicTheme::shadow_base`].
    fn set_radius_preset_baseline(&mut self, preset: RadiusPreset) {
        let (xs, sm, md, lg) = preset.css_values();
        self.set_token_baseline("--sd-radius-xs", xs);
        self.set_token_baseline("--sd-radius-sm", sm);
        self.set_token_baseline("--sd-radius-md", md);
        self.set_token_baseline("--sd-radius-lg", lg);
    }

    /// Baseline variant of [`set_glow_level`] used by
    /// [`DynamicTheme::shadow_base`].
    fn set_glow_level_baseline(&mut self, level: GlowLevel) {
        self.set_token_baseline("--sd-glow-strength", level.strength());
    }
}

impl DynamicTheme {
    /// Creates an empty `DynamicTheme` with no token overrides.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Creates a `DynamicTheme` pre-populated with the `Shadow` dark baseline
    /// tokens. Baseline tokens are *not* marked customized, so a later
    /// [`set_color_scheme`] may still replace them.
    #[must_use]
    pub fn shadow_base() -> Self {
        let mut t = Self::empty();
        t.set_token_baseline("--sd-accent", "#a855f7");
        t.set_surface_scale_baseline("#000000", "#09090d", "#111118", "#181824");
        t.set_radius_preset_baseline(RadiusPreset::Medium);
        t.set_glow_level_baseline(GlowLevel::Subtle);
        t
    }

    /// Returns a fluent `DynamicThemeBuilder`.
    #[must_use]
    pub fn builder() -> DynamicThemeBuilder {
        DynamicThemeBuilder {
            theme: Self::empty(),
        }
    }

    /// Sets a single CSS custom property. Invalid names or values are
    /// rejected as a no-op.
    ///
    /// The token is marked as caller-customized: [`set_color_scheme`] will not
    /// overwrite it afterwards. When strict namespace mode is enabled (see
    /// [`DynamicTheme::strict`]), names outside the `--sd-*` namespace are
    /// rejected as a no-op (issue #103).
    pub fn set_token(&mut self, name: &str, value: &str) {
        let key = normalize_token_name(name);
        if !self.accepts_token_name(&key)
            || !is_valid_token_name(&key)
            || !is_valid_token_value(value)
        {
            return;
        }
        self.tokens.insert(key.clone(), value.to_string());
        self.customized.insert(key);
    }

    /// Removes a token override. The name is validated the same way as in
    /// [`DynamicTheme::set_token`] (including strict namespace mode); invalid
    /// or out-of-namespace names are a no-op.
    pub fn remove_token(&mut self, name: &str) {
        let key = normalize_token_name(name);
        if !self.accepts_token_name(&key) || !is_valid_token_name(&key) {
            return;
        }
        self.tokens.remove(&key);
        self.customized.remove(&key);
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
            if is_valid_token_name(k) && is_emit_safe_token_value(v) {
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

    /// Enables strict `--sd-*` namespace enforcement on the built theme.
    #[must_use]
    pub fn strict_namespace(mut self) -> Self {
        self.theme.strict_namespace = true;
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
///
/// Surfaces set through this function count as caller-customized: a later
/// [`set_color_scheme`] will not overwrite them (issue #103).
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

/// Sets `color_scheme` on `DynamicTheme` and updates default surfaces and text
/// **only if they were not customized by the caller** (issue #103). Tokens set
/// via [`DynamicTheme::set_token`] or [`set_surface_scale`] are preserved; the
/// `--sd-accent*` palette is re-derived from the current scheme at emit time.
pub fn set_color_scheme(theme: &mut DynamicTheme, scheme: ColorScheme) {
    theme.color_scheme = scheme;
    let (s0, s1, s2, s3, text_primary, text_secondary, text_muted, text_inverse) = match scheme {
        ColorScheme::Light => (
            "#f4f4f6",
            "#ffffff",
            "#f8f8fa",
            "#ededf2",
            "#09090b",
            "#52525b",
            "#63636e",
            "#ffffff",
        ),
        ColorScheme::Dark => (
            "#000000",
            "#09090d",
            "#111118",
            "#181824",
            "#f4f4f5",
            "#a1a1aa",
            "#71717a",
            "#09090b",
        ),
    };
    // Same token mapping as `set_surface_scale`, but skipped for customized tokens.
    theme.set_token_scheme_default("--sd-surface-void", s0);
    theme.set_token_scheme_default("--sd-surface-primary", s1);
    theme.set_token_scheme_default("--sd-surface-secondary", s2);
    theme.set_token_scheme_default("--sd-surface-tertiary", s3);
    theme.set_token_scheme_default("--sd-surface-elevated", s1);
    theme.set_token_scheme_default("--sd-surface-0", s0);
    theme.set_token_scheme_default("--sd-surface-1", s1);
    theme.set_token_scheme_default("--sd-surface-2", s2);
    theme.set_token_scheme_default("--sd-surface-3", s3);
    theme.set_token_scheme_default("--sd-text-primary", text_primary);
    theme.set_token_scheme_default("--sd-text-secondary", text_secondary);
    theme.set_token_scheme_default("--sd-text-muted", text_muted);
    theme.set_token_scheme_default("--sd-text-inverse", text_inverse);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_color_scheme_preserves_customized_tokens() {
        let mut t = DynamicTheme::empty();
        t.set_token("--sd-surface-primary", "#123456");
        t.set_token("--sd-text-primary", "#654321");
        set_color_scheme(&mut t, ColorScheme::Light);
        // Customized tokens survive the scheme switch...
        assert_eq!(t.tokens["--sd-surface-primary"], "#123456");
        assert_eq!(t.tokens["--sd-text-primary"], "#654321");
        // ...while untouched tokens receive the scheme defaults.
        assert_eq!(t.tokens["--sd-surface-void"], "#f4f4f6");
        assert_eq!(t.tokens["--sd-text-secondary"], "#52525b");
    }

    #[test]
    fn set_surface_scale_is_protected_from_scheme_switch() {
        let mut t = DynamicTheme::empty();
        set_surface_scale(&mut t, "#010101", "#020202", "#030303", "#040404");
        set_color_scheme(&mut t, ColorScheme::Light);
        assert_eq!(t.tokens["--sd-surface-primary"], "#020202");
        assert_eq!(t.tokens["--sd-surface-tertiary"], "#040404");
    }

    #[test]
    fn shadow_base_surfaces_remain_scheme_switchable() {
        let mut t = DynamicTheme::shadow_base();
        // Baseline tokens are not marked customized...
        assert!(t.customized_tokens().is_empty());
        set_color_scheme(&mut t, ColorScheme::Light);
        // ...so a scheme switch still replaces them.
        assert_eq!(t.tokens["--sd-surface-primary"], "#ffffff");
        assert_eq!(t.tokens["--sd-text-primary"], "#09090b");
    }

    #[test]
    fn remove_token_clears_customized_flag() {
        let mut t = DynamicTheme::empty();
        t.set_token("--sd-surface-primary", "#111111");
        t.remove_token("--sd-surface-primary");
        assert!(t.customized_tokens().is_empty());
        set_color_scheme(&mut t, ColorScheme::Dark);
        assert_eq!(t.tokens["--sd-surface-primary"], "#09090d");
    }

    #[test]
    fn strict_namespace_enforcement_is_opt_in() {
        // Lenient by default: existing callers keep working (zero-config).
        let mut t = DynamicTheme::empty();
        assert!(!t.is_strict_namespace());
        t.set_token("--foreign-token", "red");
        assert!(t.tokens.contains_key("--foreign-token"));

        // Strict mode rejects out-of-namespace names on set and remove...
        let mut s = DynamicTheme::strict();
        assert!(s.is_strict_namespace());
        s.set_token("--foreign-token", "red");
        assert!(s.tokens.is_empty());
        // ...but accepts `--sd-*` and bare names (normalized to `--sd-*`).
        s.set_token("--sd-accent", "#ff8800");
        assert_eq!(s.tokens["--sd-accent"], "#ff8800");
        s.set_token("accent", "#00ff00");
        assert_eq!(s.tokens["--sd-accent"], "#00ff00");
        s.set_strict_namespace(false);
        s.set_token("--foreign-token", "red");
        assert!(s.tokens.contains_key("--foreign-token"));
        s.remove_token("--foreign-token");
        assert!(!s.tokens.contains_key("--foreign-token"));

        // Builder variant.
        let built = DynamicTheme::builder()
            .strict_namespace()
            .token("--foreign", "red")
            .token("--sd-ok", "1px")
            .build();
        // Strict mode drops the out-of-namespace token and keeps the
        // `--sd-*` one (round-2 finding N10: the previous pair of assertions
        // was mutually exclusive — `is_empty()` and a present key can never
        // both hold).
        assert!(!built.tokens.contains_key("--foreign"));
        assert_eq!(built.tokens["--sd-ok"], "1px");

        // Invalid names remain no-ops in both modes.
        let mut l = DynamicTheme::empty();
        l.set_token("--sd-a", "1px");
        l.remove_token("--sd-a");
        assert!(l.tokens.is_empty());
        l.remove_token("bad name");
        l.remove_token("--");
    }

    #[test]
    fn emit_blocks_url_var_and_comments() {
        let mut t = DynamicTheme::empty();
        t.tokens
            .insert("--sd-x".into(), "url(http://evil.example/a.png)".into());
        t.tokens.insert("--sd-y".into(), "var(--sd-accent)".into());
        t.tokens.insert("--sd-z".into(), "red /* hi */ blue".into());
        t.tokens.insert("--sd-z2".into(), "RED URL(x)".into());
        t.tokens.insert(
            "--sd-ok".into(),
            "color-mix(in srgb, red 50%, white)".into(),
        );
        let css = t.to_css_variables();
        assert!(!css.contains("url("));
        assert!(!css.contains("URL("));
        assert!(!css.contains("var("));
        assert!(!css.contains("/*"));
        assert!(css.contains("--sd-ok: color-mix(in srgb, red 50%, white);"));

        assert!(is_emit_safe_token_value("rgba(1, 2, 3, 0.4)"));
        assert!(is_emit_safe_token_value("14px"));
        assert!(!is_emit_safe_token_value("url(a)"));
        assert!(!is_emit_safe_token_value("var(--x)"));
        assert!(!is_emit_safe_token_value("a */ b"));
        assert!(!is_emit_safe_token_value("red; color: red"));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_roundtrip_keeps_customized_and_strict() {
        let mut t = DynamicTheme::strict();
        t.set_token("--sd-accent", "#ff8800");
        let json = serde_json::to_string(&t).unwrap();
        let back: DynamicTheme = serde_json::from_str(&json).unwrap();
        assert!(back.is_strict_namespace());
        assert_eq!(back.customized_tokens().len(), 1);
        // Old payloads without the new fields still deserialize.
        let old: DynamicTheme = serde_json::from_str(r#"{"color_scheme":"Light","tokens":{}}"#).unwrap();
        assert!(!old.is_strict_namespace());
        assert!(old.customized_tokens().is_empty());
    }
}
