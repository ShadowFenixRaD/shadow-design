use shadow_a11y::locale::use_locale; // issue #314: locale lives in the foundation crate, facade keeps a re-export shim at shadow_design::locale
use dioxus::prelude::*;

use super::primitives::{
    get_series_color, ChartAxisLabels, ChartAxisTick, ChartFrame, ChartPlotMetrics,
    ChartTooltipData,
};

/// Single cartesian point or bubble for scatter plots.
#[derive(Clone, PartialEq, Debug)]
pub struct ScatterPoint {
    pub x: f64,
    pub y: f64,
    pub z: Option<f64>,
    pub label: Option<String>,
    pub series: Option<String>,
    pub color: Option<String>,
}

impl ScatterPoint {
    #[must_use]
    pub fn new(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            z: None,
            label: None,
            series: None,
            color: None,
        }
    }

    #[must_use]
    pub fn with_z(mut self, z: f64) -> Self {
        self.z = Some(z);
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_series(mut self, series: impl Into<String>) -> Self {
        self.series = Some(series.into());
        self
    }

    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// Tipo di scala per assi cartesiani.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ScaleType {
    #[default]
    Linear,
    Log,
}

fn normalize_axis(val: f64, min_v: f64, max_v: f64, scale: ScaleType) -> f64 {
    let raw = match scale {
        ScaleType::Linear => (val - min_v) / (max_v - min_v),
        ScaleType::Log => {
            let safe_min = min_v.max(1e-6);
            let safe_max = max_v.max(safe_min + 1e-6);
            (val.max(safe_min).ln() - safe_min.ln()) / (safe_max.ln() - safe_min.ln())
        }
    };
    raw.clamp(0.0, 1.0)
}

/// Grafico a dispersione (Scatter) e a bolle (Bubble) vettoriale SVG.
#[component]
pub fn ScatterChart(
    #[props(default)] data: Vec<ScatterPoint>,
    #[props(default)] x_label: Option<String>,
    #[props(default)] y_label: Option<String>,
    #[props(default)] x_scale: ScaleType,
    #[props(default)] y_scale: ScaleType,
    #[props(default = true)] with_grid: bool,
    #[props(default = true)] with_tooltip: bool,
    #[props(default = 300)] height: u32,
    #[props(default)] class: String,
) -> Element {
    let mut hover_index = use_signal(|| None::<usize>);
    let locale = use_locale();
    let m = ChartPlotMetrics::new(600.0, 260.0, 60.0, 30.0, 20.0, 40.0);

    let (mut min_x, mut max_x) = (0.0f64, 1.0f64);
    let (mut min_y, mut max_y) = (0.0f64, 1.0f64);
    let mut min_z: Option<f64> = None;
    let mut max_z: Option<f64> = None;

    if let Some(first) = data.first() {
        min_x = first.x;
        max_x = first.x;
        min_y = first.y;
        max_y = first.y;
        for p in &data {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
            if let Some(z) = p.z {
                min_z = Some(min_z.map_or(z, |m| m.min(z)));
                max_z = Some(max_z.map_or(z, |m| m.max(z)));
            }
        }
    }

    let min_z = min_z.unwrap_or(0.0);
    let mut max_z = max_z.unwrap_or(min_z + 1.0);

    if (max_x - min_x).abs() < f64::EPSILON {
        max_x = min_x + 1.0;
    }
    if (max_y - min_y).abs() < f64::EPSILON {
        max_y = min_y + 1.0;
    }
    if (max_z - min_z).abs() < f64::EPSILON {
        max_z = min_z + 1.0;
    }

    let mut series_order: Vec<&str> = Vec::new();
    for pt in &data {
        if let Some(s) = pt.series.as_deref() {
            if !series_order.contains(&s) {
                series_order.push(s);
            }
        }
    }

    let mapped_points: Vec<(usize, f64, f64, f64, String, &ScatterPoint)> = data
        .iter()
        .enumerate()
        .map(|(i, pt)| {
            let norm_x = normalize_axis(pt.x, min_x, max_x, x_scale);
            let norm_y = normalize_axis(pt.y, min_y, max_y, y_scale);
            let cx = m.pad_left + norm_x * m.plot_w;
            let cy = m.pad_top + m.plot_h - norm_y * m.plot_h;

            let radius =
                pt.z.map(|z| (4.0 + ((z - min_z) / (max_z - min_z)) * 18.0).clamp(4.0, 22.0))
                    .unwrap_or(5.0);
            let color = pt.color.clone().unwrap_or_else(|| {
                let color_idx = pt
                    .series
                    .as_deref()
                    .and_then(|s| series_order.iter().position(|&name| name == s))
                    .unwrap_or(i);
                get_series_color(color_idx, None)
            });
            (i, cx, cy, radius, color, pt)
        })
        .collect();

    let tooltip_data = if with_tooltip {
        hover_index().and_then(|idx| {
            let (_, cx, cy, _, ref col, pt) = *mapped_points.get(idx)?;
            // Localized fallback title (#114) instead of the hardcoded "Punto #N".
            let title = pt
                .label
                .clone()
                .unwrap_or_else(|| locale.format_chart_point(idx + 1));
            let mut entries = vec![
                ("X".to_string(), format!("{:.1}", pt.x), col.clone()),
                ("Y".to_string(), format!("{:.1}", pt.y), col.clone()),
            ];
            if let Some(z) = pt.z {
                entries.push((
                    locale.chart_z_weight.clone(),
                    format!("{z:.1}"),
                    col.clone(),
                ));
            }
            Some(ChartTooltipData::from_svg(
                title, entries, cx, cy, m.svg_w, m.svg_h, 60.0,
            ))
        })
    } else {
        None
    };

    let ticks = {
        let mut t = vec![
            ChartAxisTick::new(m.pad_left, m.baseline_y + 18.0, format!("{min_x:.1}"))
                .with_anchor("start")
                .with_font_size("10.5"),
            ChartAxisTick::new(
                m.pad_left + m.plot_w,
                m.baseline_y + 18.0,
                format!("{max_x:.1}"),
            )
            .with_anchor("end")
            .with_font_size("10.5"),
            ChartAxisTick::new(m.pad_left - 8.0, m.baseline_y, format!("{min_y:.1}"))
                .with_anchor("end")
                .with_baseline("middle")
                .with_font_size("10.5"),
            ChartAxisTick::new(m.pad_left - 8.0, m.pad_top, format!("{max_y:.1}"))
                .with_anchor("end")
                .with_baseline("middle")
                .with_font_size("10.5"),
        ];
        if let Some(lbl) = &x_label {
            t.push(
                ChartAxisTick::new(
                    m.pad_left + m.plot_w / 2.0,
                    m.baseline_y + 34.0,
                    lbl.clone(),
                )
                .with_font_size("11"),
            );
        }
        if let Some(lbl) = &y_label {
            t.push(
                ChartAxisTick::new(14.0, m.pad_top + m.plot_h / 2.0, lbl.clone())
                    .with_baseline("middle")
                    .with_font_size("11"),
            );
        }
        t
    };

    rsx! {
        ChartFrame {
            view_box: m.view_box(),
            height: height,
            class: class,
            svg_width: m.svg_w,
            svg_height: m.svg_h,
            on_clear_hover: move |_| hover_index.set(None),
            grid: with_grid.then(|| m.grid_config(4, 5, true)),
            tooltip: tooltip_data,

            for (idx, cx, cy, radius, color, _) in &mapped_points {
                {
                    let is_h = hover_index() == Some(*idx);
                    let r_draw = if is_h { radius + 3.0 } else { *radius };
                    let n_idx = *idx;

                    rsx! {
                        circle {
                            key: "scatter-{idx}",
                            cx: "{cx}",
                            cy: "{cy}",
                            r: "{r_draw}",
                            fill: "{color}",
                            fill_opacity: if is_h { "1.0" } else { "0.7" },
                            stroke: if is_h { "#ffffff" } else { "{color}" },
                            stroke_width: if is_h { "2.5" } else { "1.5" },
                            class: "cursor-pointer transition-all duration-150",
                            onmouseenter: move |_| hover_index.set(Some(n_idx)),
                            onmouseleave: move |_| hover_index.set(None),
                            onpointerleave: move |_| hover_index.set(None),
                        }
                    }
                }
            }

            ChartAxisLabels { ticks: ticks }
        }
    }
}

/// Bubble chart (variant with variable radius derived from the Z coordinate).
#[component]
pub fn BubbleChart(
    #[props(default)] data: Vec<ScatterPoint>,
    #[props(default)] x_label: Option<String>,
    #[props(default)] y_label: Option<String>,
    #[props(default = 300)] height: u32,
    #[props(default)] class: String,
) -> Element {
    rsx! {
        ScatterChart {
            data: data,
            x_label: x_label,
            y_label: y_label,
            height: height,
            class: class,
        }
    }
}
