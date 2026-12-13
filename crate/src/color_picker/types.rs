/// Supported output formatting modes for colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ColorFormat {
    /// Standard hexadecimal string (e.g. `#8b5cf6` or `#8b5cf6ff`).
    #[default]
    Hex,
    /// Functional RGB/RGBA string (e.g. `rgb(139, 92, 246)` or `rgba(139, 92, 246, 0.8)`).
    Rgb,
    /// Functional HSL/HSLA string (e.g. `hsl(258, 90%, 66%)` or `hsla(258, 90%, 66%, 0.8)`).
    Hsl,
}

impl ColorFormat {
    /// Cycles to the next color format (`Hex` -> `Rgb` -> `Hsl` -> `Hex`).
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Hex => Self::Rgb,
            Self::Rgb => Self::Hsl,
            Self::Hsl => Self::Hex,
        }
    }

    /// Short uppercase label for the format toggle button.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsl => "HSL",
        }
    }

    /// Example placeholder string for this format.
    #[must_use]
    pub fn placeholder(self) -> &'static str {
        match self {
            Self::Hex => "#000000",
            Self::Rgb => "rgb(0, 0, 0)",
            Self::Hsl => "hsl(0, 0%, 0%)",
        }
    }
}

/// Representation of an RGBA color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

impl Default for Rgba {
    fn default() -> Self {
        Self {
            r: 139,
            g: 92,
            b: 246,
            a: 1.0,
        }
    }
}

/// Representation of an HSLA color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsla {
    /// Hue in degrees `0.0..=360.0`.
    pub h: f32,
    /// Saturation in percentage `0.0..=100.0`.
    pub s: f32,
    /// Lightness in percentage `0.0..=100.0`.
    pub l: f32,
    /// Alpha in fraction `0.0..=1.0`.
    pub a: f32,
}

impl Default for Hsla {
    fn default() -> Self {
        Self {
            h: 258.0,
            s: 90.0,
            l: 66.0,
            a: 1.0,
        }
    }
}

/// Default theme swatch colors matching Shadow Design palette.
#[must_use]
pub fn default_color_swatches() -> Vec<String> {
    vec![
        "#a855f7".to_string(),
        "#6366f1".to_string(),
        "#06b6d4".to_string(),
        "#10b981".to_string(),
        "#f43f5e".to_string(),
        "#f59e0b".to_string(),
        "#ec4899".to_string(),
        "#71717a".to_string(),
    ]
}
