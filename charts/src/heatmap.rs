use shadow_a11y::locale::use_locale; // issue #314: locale lives in the foundation crate, facade keeps a re-export shim at shadow_design::locale
use dioxus::prelude::*;

use super::primitives::{ChartAxisLabels, ChartAxisTick, ChartFrame, ChartTooltipData};

/// Singola cella di una matrice o mappa di calore.
#[derive(Clone, PartialEq, Debug)]
pub struct HeatmapCell {
    pub x: usize,
    pub y: usize,
    pub value: f64,
    pub label: Option<String>,
    pub date: Option<String>,
}

impl HeatmapCell {
    #[must_use]
    pub fn new(x: usize, y: usize, value: f64) -> Self {
        Self {
            x,
            y,
            value,
            label: None,
            date: None,
        }
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_date(mut self, date: impl Into<String>) -> Self {
        self.date = Some(date.into());
        self
    }
}

/// Largest cell value used as the heatmap color-scale divisor, with a safe
/// fallback of 1.0 for empty / all-zero / all-negative data so cell fractions
/// never divide by zero.
///
/// Extracted verbatim from the `Heatmap` render loop (issue #300) so the scale
/// math is unit-testable without rendering.
#[must_use]
fn heatmap_scale_max(data: &[HeatmapCell]) -> f64 {
    data.iter()
        .map(|c| c.value)
        .reduce(f64::max)
        .filter(|&v| v > 0.0)
        .unwrap_or(1.0)
}

/// Matrix vector heatmap for frequency intensity or workloads.
#[component]
pub fn Heatmap(
    #[props(default)] data: Vec<HeatmapCell>,
    #[props(default)] color_scale: Vec<String>,
    #[props(default = 14)] cell_size: u32,
    #[props(default = 3)] cell_gap: u32,
    #[props(default = 2)] cell_radius: u32,
    #[props(default)] x_labels: Vec<String>,
    #[props(default)] y_labels: Vec<String>,
    #[props(default = true)] with_tooltip: bool,
    #[props(default = 220)] height: u32,
    #[props(default)] class: String,
) -> Element {
    let mut hover_cell = use_signal(|| None::<usize>);
    let locale = use_locale();

    let max_x = data.iter().map(|c| c.x).max().unwrap_or(0);
    let max_y = data.iter().map(|c| c.y).max().unwrap_or(0);
    let max_val = heatmap_scale_max(&data);

    let default_palette = [
        "#18181b", // Zinc 900 (nearly off)
        "#3b0764", // Dark violet
        "#6b21a8", // Medium violet
        "#a855f7", // Neon violet
        "#d8b4fe", // Bright violet
    ];

    let step = (cell_size + cell_gap) as f64;
    let pad_left = if y_labels.is_empty() { 20.0 } else { 45.0 };
    let pad_top = 20.0;

    let svg_w = pad_left + (max_x + 1) as f64 * step + 20.0;
    let svg_h = pad_top + (max_y + 1) as f64 * step + 30.0;

    let tooltip_data = if with_tooltip {
        hover_cell().and_then(|idx| {
            let cell = data.get(idx)?;
            let title = cell
                .label
                .clone()
                .or_else(|| cell.date.clone())
                // Localized fallback title (#114) instead of the hardcoded "Cella (x, y)".
                .unwrap_or_else(|| locale.format_chart_cell(cell.x, cell.y));

            let entries = vec![(
                locale.chart_value.clone(),
                format!("{:.1}", cell.value),
                "#a855f7".to_string(),
            )];
            let cx = pad_left + cell.x as f64 * step + (cell_size as f64 / 2.0);
            let cy = pad_top + cell.y as f64 * step + (cell_size as f64 / 2.0);
            Some(ChartTooltipData::from_svg(
                title, entries, cx, cy, svg_w, svg_h, 60.0,
            ))
        })
    } else {
        None
    };

    let mut ticks = Vec::with_capacity(y_labels.len() + x_labels.len());
    for (yi, yl) in y_labels.iter().enumerate() {
        let y_pos = pad_top + yi as f64 * step + (cell_size as f64 / 2.0) + 4.0;
        ticks.push(
            ChartAxisTick::new(pad_left - 8.0, y_pos, yl.clone())
                .with_anchor("end")
                .with_fill("rgba(255, 255, 255, 0.4)")
                .with_font_size("10"),
        );
    }
    let x_lbl_y = pad_top + (max_y + 1) as f64 * step + 16.0;
    for (xi, xl) in x_labels.iter().enumerate() {
        let x_pos = pad_left + xi as f64 * step + (cell_size as f64 / 2.0);
        ticks.push(
            ChartAxisTick::new(x_pos, x_lbl_y, xl.clone())
                .with_fill("rgba(255, 255, 255, 0.4)")
                .with_font_size("10"),
        );
    }

    let pal_len = if color_scale.is_empty() {
        default_palette.len()
    } else {
        color_scale.len()
    };

    rsx! {
        ChartFrame {
            view_box: format!("0 0 {svg_w} {svg_h}"),
            height: height,
            class: class,
            outer_class: "w-full flex flex-col items-center".to_string(),
            inner_class: "overflow-visible".to_string(),
            inner_style: format!("max-width: {svg_w}px;"),
            svg_width: svg_w,
            svg_height: svg_h,
            on_clear_hover: move |_| hover_cell.set(None),
            tooltip: tooltip_data,

            for (i, cell) in data.iter().enumerate() {
                {
                    let bx = pad_left + cell.x as f64 * step;
                    let by = pad_top + cell.y as f64 * step;

                    let frac = if max_val > 0.0 { (cell.value / max_val).clamp(0.0, 1.0) } else { 0.0 };
                    let pal_idx = ((frac * (pal_len - 1) as f64).round() as usize).min(pal_len - 1);
                    let color = if color_scale.is_empty() {
                        default_palette[pal_idx]
                    } else {
                        color_scale[pal_idx].as_str()
                    };

                    let is_h = hover_cell() == Some(i);

                    rsx! {
                        rect {
                            key: "cell-{i}",
                            x: "{bx}",
                            y: "{by}",
                            width: "{cell_size}",
                            height: "{cell_size}",
                            rx: "{cell_radius}",
                            ry: "{cell_radius}",
                            fill: "{color}",
                            stroke: if is_h { "#ffffff" } else { "rgba(255, 255, 255, 0.08)" },
                            stroke_width: if is_h { "2" } else { "1" },
                            class: "cursor-pointer transition-all duration-150",
                            style: "pointer-events: all;",
                            onmouseenter: move |_| hover_cell.set(Some(i)),
                            onmouseleave: move |_| hover_cell.set(None),
                            onpointerleave: move |_| hover_cell.set(None),
                        }
                    }
                }
            }

            ChartAxisLabels { ticks: ticks }
        }
    }
}

/// Activity calendar chart (Forgejo / GitHub commit graph style).
#[component]
pub fn CalendarHeatmap(
    #[props(default)] data: Vec<HeatmapCell>,
    #[props(default)] color_scale: Vec<String>,
    #[props(default = 11)] cell_size: u32,
    #[props(default = 3)] cell_gap: u32,
    #[props(default = 140)] height: u32,
    #[props(default)] class: String,
) -> Element {
    let y_days = vec![
        "Mon".to_string(),
        "".to_string(),
        "Wed".to_string(),
        "".to_string(),
        "Fri".to_string(),
        "".to_string(),
        "".to_string(),
    ];

    rsx! {
        Heatmap {
            data: data,
            color_scale: color_scale,
            cell_size: cell_size,
            cell_gap: cell_gap,
            cell_radius: 2,
            y_labels: y_days,
            height: height,
            class: class,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Regression for #104 (issue #300): empty and all-zero data fall back to a
    // safe divisor instead of producing NaN / division by zero.
    #[test]
    fn test_heatmap_scale_max_fallbacks() {
        // Empty data -> safe fallback.
        assert_eq!(heatmap_scale_max(&[]), 1.0);
        // All-zero cells also fall back (the > 0 filter rejects the max).
        let zeros = vec![HeatmapCell::new(0, 0, 0.0), HeatmapCell::new(1, 0, 0.0)];
        assert_eq!(heatmap_scale_max(&zeros), 1.0);
        // All-negative values fall back too (never a negative divisor).
        let negs = vec![HeatmapCell::new(0, 0, -5.0), HeatmapCell::new(1, 0, -2.0)];
        assert_eq!(heatmap_scale_max(&negs), 1.0);
        // Normal data keeps the true maximum.
        let data = vec![
            HeatmapCell::new(0, 0, 1.5),
            HeatmapCell::new(1, 1, 9.25),
            HeatmapCell::new(2, 0, 3.0),
        ];
        assert_eq!(heatmap_scale_max(&data), 9.25);
    }
}
