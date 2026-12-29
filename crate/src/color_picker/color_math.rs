use super::types::{ColorFormat, Hsla, Rgba};

fn parse_hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn parse_hex_pair(hi: u8, lo: u8) -> Option<u8> {
    Some((parse_hex_nibble(hi)? << 4) | parse_hex_nibble(lo)?)
}

fn parse_hex_rgba(input: &str) -> Option<(u8, u8, u8, f32)> {
    let raw = input.trim();
    let hex = raw.strip_prefix('#').unwrap_or(raw).as_bytes();
    match hex.len() {
        3 => {
            let r = parse_hex_nibble(hex[0])? * 17;
            let g = parse_hex_nibble(hex[1])? * 17;
            let b = parse_hex_nibble(hex[2])? * 17;
            Some((r, g, b, 1.0))
        }
        4 => {
            let r = parse_hex_nibble(hex[0])? * 17;
            let g = parse_hex_nibble(hex[1])? * 17;
            let b = parse_hex_nibble(hex[2])? * 17;
            let a = f32::from(parse_hex_nibble(hex[3])? * 17) / 255.0;
            Some((r, g, b, a))
        }
        6 => {
            let r = parse_hex_pair(hex[0], hex[1])?;
            let g = parse_hex_pair(hex[2], hex[3])?;
            let b = parse_hex_pair(hex[4], hex[5])?;
            Some((r, g, b, 1.0))
        }
        8 => {
            let r = parse_hex_pair(hex[0], hex[1])?;
            let g = parse_hex_pair(hex[2], hex[3])?;
            let b = parse_hex_pair(hex[4], hex[5])?;
            let a = f32::from(parse_hex_pair(hex[6], hex[7])?) / 255.0;
            Some((r, g, b, a))
        }
        _ => None,
    }
}

fn split_color_parts<'a>(input: &'a str, fn_a: &str, fn_b: &str) -> Option<Vec<&'a str>> {
    let clean = input.trim();
    let inner = if clean.starts_with(fn_a) && clean.ends_with(')') {
        &clean[fn_a.len()..clean.len() - 1]
    } else if clean.starts_with(fn_b) && clean.ends_with(')') {
        &clean[fn_b.len()..clean.len() - 1]
    } else {
        clean
    };
    let parts: Vec<&str> = if inner.contains(',') {
        inner.split(',').map(str::trim).collect()
    } else {
        inner.split_whitespace().collect()
    };
    if parts.len() < 3 {
        None
    } else {
        Some(parts)
    }
}

fn hue_chroma_to_rgba(h: f32, c: f32, m: f32, a: f32) -> Rgba {
    let h = (h % 360.0 + 360.0) % 360.0;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let (r_p, g_p, b_p) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    Rgba {
        r: ((r_p + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        g: ((g_p + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        b: ((b_p + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        a: a.clamp(0.0, 1.0),
    }
}

fn rgb_hue_degrees(r: f32, g: f32, b: f32, max: f32, delta: f32) -> f32 {
    let raw = if (max - r).abs() < f32::EPSILON {
        (g - b) / delta + if g < b { 6.0 } else { 0.0 }
    } else if (max - g).abs() < f32::EPSILON {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    (raw * 60.0).clamp(0.0, 360.0)
}

/// Parses a hex color string with or without leading `#`.
#[must_use]
pub fn parse_hex(input: &str) -> Option<Rgba> {
    let (r, g, b, a) = parse_hex_rgba(input)?;
    Some(Rgba { r, g, b, a })
}

/// Parses an RGB or RGBA string. Supports `rgb(...)`, `rgba(...)`, or raw `r, g, b` / `r g b`.
#[must_use]
pub fn parse_rgb(input: &str) -> Option<Rgba> {
    let parts = split_color_parts(input, "rgba(", "rgb(")?;
    let r = parts[0].parse::<u8>().ok()?;
    let g = parts[1].parse::<u8>().ok()?;
    let b = parts[2].parse::<u8>().ok()?;
    let a = if parts.len() >= 4 {
        parts[3].parse::<f32>().ok()?.clamp(0.0, 1.0)
    } else {
        1.0
    };
    Some(Rgba { r, g, b, a })
}

/// Parses an HSL or HSLA string. Supports `hsl(...)`, `hsla(...)`, or raw `h, s, l` / `h s l`.
#[must_use]
pub fn parse_hsl(input: &str) -> Option<Rgba> {
    let parts = split_color_parts(input, "hsla(", "hsl(")?;
    let h = parts[0].trim_end_matches("deg").parse::<f32>().ok()?;
    let s = parts[1].trim_end_matches('%').parse::<f32>().ok()?;
    let l = parts[2].trim_end_matches('%').parse::<f32>().ok()?;
    let a = if parts.len() >= 4 {
        let raw_alpha = parts[3];
        // Alpha may be given as a percentage (`50%`) or a fraction (`0.5`).
        let alpha = match raw_alpha.strip_suffix('%') {
            Some(pct) => pct.parse::<f32>().ok()? / 100.0,
            None => raw_alpha.parse::<f32>().ok()?,
        };
        alpha.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let hsla = Hsla {
        h: (h % 360.0 + 360.0) % 360.0,
        s: s.clamp(0.0, 100.0),
        l: l.clamp(0.0, 100.0),
        a,
    };
    Some(hsl_to_rgba(&hsla))
}

/// Flexible color parser trying Hex, RGB, and HSL.
/// Returns `None` for input that is not a valid color, so callers cannot
/// silently mistake invalid input for the default color.
#[must_use]
pub fn parse_color(input: &str) -> Option<Rgba> {
    parse_hex(input)
        .or_else(|| parse_rgb(input))
        .or_else(|| parse_hsl(input))
}

/// Converts RGBA to Hex string.
#[must_use]
pub fn rgba_to_hex(rgba: &Rgba, with_alpha: bool) -> String {
    if with_alpha {
        let alpha_byte = (rgba.a.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!(
            "#{:02x}{:02x}{:02x}{:02x}",
            rgba.r, rgba.g, rgba.b, alpha_byte
        )
    } else {
        format!("#{:02x}{:02x}{:02x}", rgba.r, rgba.g, rgba.b)
    }
}

/// Converts RGBA to HSL.
#[must_use]
pub fn rgba_to_hsl(rgba: &Rgba) -> Hsla {
    let r = f32::from(rgba.r) / 255.0;
    let g = f32::from(rgba.g) / 255.0;
    let b = f32::from(rgba.b) / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let l = (max + min) / 2.0;

    if delta == 0.0 {
        return Hsla {
            h: 0.0,
            s: 0.0,
            l: l * 100.0,
            a: rgba.a,
        };
    }

    let s = if l < 0.5 {
        delta / (max + min)
    } else {
        delta / (2.0 - max - min)
    };
    let h = rgb_hue_degrees(r, g, b, max, delta);

    Hsla {
        h,
        s: (s * 100.0).clamp(0.0, 100.0),
        l: (l * 100.0).clamp(0.0, 100.0),
        a: rgba.a,
    }
}

/// Converts HSLA to RGBA.
#[must_use]
pub fn hsl_to_rgba(hsla: &Hsla) -> Rgba {
    let s = hsla.s.clamp(0.0, 100.0) / 100.0;
    let l = hsla.l.clamp(0.0, 100.0) / 100.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let m = l - c / 2.0;
    hue_chroma_to_rgba(hsla.h, c, m, hsla.a)
}

/// Converts HSV to RGBA.
#[must_use]
pub fn hsv_to_rgb(h: f32, s: f32, v: f32, a: f32) -> Rgba {
    let s = s.clamp(0.0, 100.0) / 100.0;
    let v = v.clamp(0.0, 100.0) / 100.0;
    let c = v * s;
    let m = v - c;
    hue_chroma_to_rgba(h, c, m, a)
}

/// Converts RGBA to HSV/HSB (`h: 0..=360, s: 0..=100, v: 0..=100`).
#[must_use]
pub fn rgba_to_hsv(rgba: &Rgba) -> (f32, f32, f32) {
    let r = f32::from(rgba.r) / 255.0;
    let g = f32::from(rgba.g) / 255.0;
    let b = f32::from(rgba.b) / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let v = max * 100.0;
    let s = if max == 0.0 {
        0.0
    } else {
        (delta / max) * 100.0
    };

    if delta == 0.0 {
        return (0.0, 0.0, v);
    }

    let h = rgb_hue_degrees(r, g, b, max, delta);
    (h, s.clamp(0.0, 100.0), v.clamp(0.0, 100.0))
}

/// Formats a color according to the specified [`ColorFormat`].
#[must_use]
pub fn format_color(rgba: &Rgba, format: ColorFormat, with_alpha: bool) -> String {
    match format {
        ColorFormat::Hex => rgba_to_hex(rgba, with_alpha),
        ColorFormat::Rgb => {
            if with_alpha {
                format!("rgba({}, {}, {}, {:.2})", rgba.r, rgba.g, rgba.b, rgba.a)
            } else {
                format!("rgb({}, {}, {})", rgba.r, rgba.g, rgba.b)
            }
        }
        ColorFormat::Hsl => {
            let hsl = rgba_to_hsl(rgba);
            if with_alpha {
                format!(
                    "hsla({:.0}, {:.0}%, {:.0}%, {:.2})",
                    hsl.h, hsl.s, hsl.l, hsl.a
                )
            } else {
                format!("hsl({:.0}, {:.0}%, {:.0}%)", hsl.h, hsl.s, hsl.l)
            }
        }
    }
}
