//! Modular Theme Engine: `Shadow` (built-in dark default) + `Dynamic` (programmatic Rust).

pub mod dynamic;
pub mod provider;
pub mod shadow;
pub mod tokens;

pub use dynamic::{
    apply_accent_color, apply_dynamic_overrides, is_emit_safe_token_value, is_valid_token_name,
    is_valid_token_value, set_color_scheme, set_glow_level, set_radius_preset, set_surface_scale,
    DynamicTheme, DynamicThemeBuilder,
};
pub use provider::{use_theme, ThemeManager, ThemeProvider, ThemeState};
pub use shadow::ThemeKind;
pub use tokens::{
    contrast_fg, hex_to_rgb, is_valid_hex_color, ColorScheme, GlowLevel, RadiusPreset,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shadow_default_state() {
        let state = ThemeState::shadow();
        assert_eq!(state.kind, ThemeKind::Shadow);
        assert_eq!(state.color_scheme, ColorScheme::Dark);
        assert!(state.dynamic.tokens.is_empty());
    }

    #[test]
    fn test_dynamic_theme_builder_and_functions() {
        let mut dyn_theme = DynamicTheme::empty();
        apply_accent_color(&mut dyn_theme, "#ff8800");
        set_radius_preset(&mut dyn_theme, RadiusPreset::Soft);
        set_glow_level(&mut dyn_theme, GlowLevel::Expressive);
        set_color_scheme(&mut dyn_theme, ColorScheme::Light);

        let css = dyn_theme.to_inline_css_variables();
        assert!(css.contains("--sd-accent: #ff8800;"));
        assert!(css.contains("--sd-accent-strong: color-mix(in srgb, #ff8800 80%, black)"));
        assert!(css.contains("--sd-radius-lg: 24px;"));
        assert!(css.contains("--sd-glow-strength: 1.0;"));
        assert!(css.contains("--sd-surface-void: #f4f4f6;"));
    }

    #[test]
    fn test_accent_scheme_order_independent() {
        // accent -> scheme
        let mut a = DynamicTheme::empty();
        apply_accent_color(&mut a, "#ff8800");
        set_color_scheme(&mut a, ColorScheme::Light);
        // scheme -> accent
        let mut b = DynamicTheme::empty();
        set_color_scheme(&mut b, ColorScheme::Light);
        apply_accent_color(&mut b, "#ff8800");
        assert_eq!(a.to_inline_css_variables(), b.to_inline_css_variables());
        assert!(a
            .to_inline_css_variables()
            .contains("--sd-accent-strong: color-mix(in srgb, #ff8800 80%, black)"));
    }

    #[test]
    fn test_token_validation() {
        assert!(is_valid_token_name("--sd-accent"));
        assert!(!is_valid_token_name("--sd accent"));
        assert!(!is_valid_token_name("sd-accent"));
        assert!(!is_valid_token_name("--"));
        assert!(is_valid_token_value("#a855f7"));
        assert!(is_valid_token_value("14px"));
        assert!(is_valid_token_value("color-mix(in srgb, red 80%, white)"));
        assert!(!is_valid_token_value("red; color: red"));
        assert!(!is_valid_token_value("red; body{display:none}"));
        assert!(!is_valid_token_value(""));

        let mut t = DynamicTheme::empty();
        t.set_token("--sd-accent", "#ff8800; color: red");
        assert!(t.tokens.is_empty());
        t.set_token("bad name", "14px");
        assert!(t.tokens.is_empty());
    }

    #[test]
    fn test_deserialized_invalid_tokens_skipped_on_emit() {
        let mut t = DynamicTheme::empty();
        t.tokens
            .insert("--sd-accent".into(), "red; body { display: none }".into());
        let css = t.to_inline_css_variables();
        assert!(!css.contains("display"));
        assert!(css.contains("--sd-accent-strong: color-mix(in srgb, #a855f7 80%, white)"));
    }
}
