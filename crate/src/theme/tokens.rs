//! Pure theme tokens, scales, and color math helpers.

/// Global color scheme (`Dark` or `Light`).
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
    pub fn attr_value(&self) -> &'static str {
        match self {
            ColorScheme::Dark => "dark",
            ColorScheme::Light => "light",
        }
    }
}

/// Border radius preset.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RadiusPreset {
    Sharp,
    #[default]
    Medium,
    Soft,
}

impl RadiusPreset {
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            RadiusPreset::Sharp => "Sharp",
            RadiusPreset::Medium => "Medium",
            RadiusPreset::Soft => "Soft",
        }
    }

    #[must_use]
    pub fn css_values(&self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self {
            RadiusPreset::Sharp => ("2px", "2px", "2px", "2px"),
            RadiusPreset::Medium => ("4px", "8px", "12px", "16px"),
            RadiusPreset::Soft => ("8px", "12px", "16px", "24px"),
        }
    }
}

/// Optical glow intensity preset.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GlowLevel {
    Off,
    #[default]
    Subtle,
    Expressive,
}

impl GlowLevel {
    #[must_use]
    pub fn strength(&self) -> &'static str {
        match self {
            GlowLevel::Off => "0",
            GlowLevel::Subtle => "0.5",
            GlowLevel::Expressive => "1.0",
        }
    }
}

/// Validates a `#RGB` or `#RRGGBB` hex color string.
#[must_use]
pub fn is_valid_hex_color(hex: &str) -> bool {
    let bytes = hex.as_bytes();
    if bytes.first() != Some(&b'#') {
        return false;
    }
    let len = bytes.len();
    (len == 4 || len == 7) && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

/// Parses a `#RGB` or `#RRGGBB` hex color into `(r, g, b)`.
#[must_use]
pub fn hex_to_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    if !is_valid_hex_color(hex) {
        return None;
    }
    let h = &hex[1..];
    if h.len() == 3 {
        let r = u8::from_str_radix(&h[0..1], 16).ok()? * 17;
        let g = u8::from_str_radix(&h[1..2], 16).ok()? * 17;
        let b = u8::from_str_radix(&h[2..3], 16).ok()? * 17;
        Some((r, g, b))
    } else {
        let r = u8::from_str_radix(&h[0..2], 16).ok()?;
        let g = u8::from_str_radix(&h[2..4], 16).ok()?;
        let b = u8::from_str_radix(&h[4..6], 16).ok()?;
        Some((r, g, b))
    }
}

/// Returns `#000000` or `#ffffff` for readable foreground contrast against `rgb`.
#[must_use]
pub fn contrast_fg(r: u8, g: u8, b: u8) -> &'static str {
    let lum = 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
    if lum > 186.0 {
        "#000000"
    } else {
        "#ffffff"
    }
}
