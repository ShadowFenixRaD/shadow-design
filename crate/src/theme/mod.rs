//! Modular Theme Engine: `Shadow` (built-in dark default) + `Dynamic` (programmatic Rust).

pub mod dynamic;
pub mod provider;
pub mod shadow;
pub mod tokens;

pub use dynamic::{
    apply_accent_color, apply_dynamic_overrides, set_color_scheme, set_glow_level,
    set_radius_preset, set_surface_scale, DynamicTheme, DynamicThemeBuilder,
};
pub use provider::{use_theme, ThemeManager, ThemeProvider, ThemeState};
pub use shadow::ThemeKind;
pub use tokens::{contrast_fg, hex_to_rgb, is_valid_hex_color, ColorScheme, GlowLevel, RadiusPreset};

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
        assert!(css.contains("--sd-radius-lg: 24px;"));
        assert!(css.contains("--sd-glow-strength: 1.0;"));
        assert!(css.contains("--sd-surface-void: #f4f4f6;"));
    }
}
