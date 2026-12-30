use dioxus::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

use super::primitives::{
    filter_active_series, get_series_color, ChartAxisLabels, ChartAxisTick, ChartDot,
    ChartDotMarkers, ChartFrame, ChartPolarGrid, ChartSeries, ChartTooltipData,
};

/// Singolo punto o asse di valutazione per grafico radar polare.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct RadarDataPoint {
    pub axis: String,
    pub values: BTreeMap<String, f64>,
}

impl RadarDataPoint {
    #[must_use]
    pub fn new(axis: impl Into<String>) -> Self {
        Self {
            axis: axis.into(),
            values: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn with_value(mut self, key: impl Into<String>, val: f64) -> Self {
        self.values.insert(key.into(), val);
        self
    }
}

/// Largest positive value across all data points for the active series, with a
/// safe fallback of 1.0 for empty / all-zero / all-negative inputs so radial
/// scaling never divides by zero.
///
/// Extracted verbatim from the `RadarChart` render loop (issue #300) so the
/// scale math is unit-testable without rendering.
#[must_use]
fn radar_scale_max(data: &[RadarDataPoint], active_series: &[(usize, &ChartSeries)]) -> f64 {
    let mut max_val: Option<f64> = None;
    for pt in data {
        for (_, s) in active_series {
            if let Some(&v) = pt.values.get(&s.name) {
                max_val = Some(match max_val {
                    Some(cur) => cur.max(v),
                    None => v,
                });
            }
        }
    }
    max_val.filter(|&v| v > 0.0).unwrap_or(1.0)
}

/// Radial distance of a single radar vertex: negative values clamp to the
/// center (radius 0) instead of rendering inside-out.
#[must_use]
fn radar_point_radius(value: f64, max_val: f64, max_radius: f64) -> f64 {
    (value.max(0.0) / max_val) * max_radius
}

/// Grafico radar polare per benchmarking multi-dimensionale ad alta precisione.
#[allow(clippy::type_complexity)]
#[component]
pub fn RadarChart(
    #[props(default)] data: Vec<RadarDataPoint>,
    #[props(default)] series: Vec<ChartSeries>,
    #[props(default = 4)] levels: usize,
    #[props(default = true)] with_dots: bool,
    #[props(default = true)] with_legend: bool,
    #[props(default = true)] with_tooltip: bool,
    #[props(default = 320)] height: u32,
    #[props(default)] class: String,
) -> Element {
    let hidden_series = use_signal(BTreeSet::<String>::new);
    let mut hover_axis = use_signal(|| None::<usize>);

    let svg_w = 400.0;
    let svg_h = 320.0;
    let center_x = svg_w / 2.0;
    let center_y = svg_h / 2.0 - 10.0;
    let max_radius = 110.0;

    let num_axes = data.len();
    if num_axes < 3 {
        return rsx! {
            div { class: "p-4 text-center text-xs text-zinc-500 font-mono",
                "RadarChart requires at least 3 data axes."
            }
        };
    }

    let active_series = filter_active_series(&series, &hidden_series());

    let max_val = radar_scale_max(&data, &active_series);

    let angle_step = (2.0 * PI) / num_axes as f64;

    let grid_polygons: Vec<String> = (1..=levels)
        .map(|lvl| {
            let r = (lvl as f64 / levels as f64) * max_radius;
            (0..num_axes)
                .map(|i| {
                    let angle = -PI / 2.0 + i as f64 * angle_step;
                    format!(
                        "{:.2},{:.2}",
                        center_x + r * angle.cos(),
                        center_y + r * angle.sin()
                    )
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();

    let mut axis_lines = Vec::with_capacity(num_axes);
    let mut axis_ticks = Vec::with_capacity(num_axes);
    for (i, pt) in data.iter().enumerate() {
        let angle = -PI / 2.0 + i as f64 * angle_step;
        axis_lines.push((
            center_x + max_radius * angle.cos(),
            center_y + max_radius * angle.sin(),
        ));

        let is_h = hover_axis() == Some(i);
        axis_ticks.push(
            ChartAxisTick::new(
                center_x + (max_radius + 20.0) * angle.cos(),
                center_y + (max_radius + 15.0) * angle.sin(),
                pt.axis.clone(),
            )
            .with_baseline("middle")
            .with_font_size("10.5")
            .with_fill(if is_h {
                "#ffffff"
            } else {
                "rgba(255, 255, 255, 0.55)"
            })
            .with_bold(is_h)
            .with_hover_index(i),
        );
    }

    let series_polygons: Vec<(usize, String, String, Vec<(f64, f64)>)> = active_series
        .iter()
        .map(|&(orig_idx, s)| {
            let color = get_series_color(orig_idx, s.color.as_deref());
            let mut pts_str = Vec::with_capacity(num_axes);
            let mut coords = Vec::with_capacity(num_axes);

            for (i, pt) in data.iter().enumerate() {
                let val = pt.values.get(&s.name).copied().unwrap_or(0.0);
                let r = radar_point_radius(val, max_val, max_radius);
                let angle = -PI / 2.0 + i as f64 * angle_step;
                let px = center_x + r * angle.cos();
                let py = center_y + r * angle.sin();
                pts_str.push(format!("{px:.2},{py:.2}"));
                coords.push((px, py));
            }

            (orig_idx, color, pts_str.join(" "), coords)
        })
        .collect();

    let tooltip_data = if with_tooltip {
        hover_axis().and_then(|idx| {
            let pt = data.get(idx)?;
            let mut entries = Vec::new();
            for &(orig_idx, s) in &active_series {
                if let Some(&v) = pt.values.get(&s.name) {
                    let col = get_series_color(orig_idx, s.color.as_deref());
                    entries.push((s.display_label().to_string(), format!("{v:.1}"), col));
                }
            }
            let angle = -PI / 2.0 + idx as f64 * angle_step;
            let cx = center_x + (max_radius * 0.75) * angle.cos();
            let cy = center_y + (max_radius * 0.75) * angle.sin();
            Some(ChartTooltipData::from_svg(
                pt.axis.clone(),
                entries,
                cx,
                cy,
                svg_w,
                svg_h,
                50.0,
            ))
        })
    } else {
        None
    };

    let dots: Vec<ChartDot> = if with_dots {
        series_polygons
            .iter()
            .flat_map(|(_, color, _, coords)| {
                coords
                    .iter()
                    .enumerate()
                    .map(|(pt_idx, &(cx, cy))| ChartDot {
                        x: cx,
                        y: cy,
                        color: color.clone(),
                        index: pt_idx,
                    })
            })
            .collect()
    } else {
        Vec::new()
    };

    rsx! {
        ChartFrame {
            view_box: format!("0 0 {svg_w} {svg_h}"),
            height: height,
            class: class,
            outer_class: "w-full flex flex-col items-center".to_string(),
            inner_class: "max-w-md".to_string(),
            svg_width: svg_w,
            svg_height: svg_h,
            on_clear_hover: move |_| hover_axis.set(None),
            tooltip: tooltip_data,
            legend_series: with_legend.then(|| series.clone()),
            hidden_series: hidden_series,

            ChartPolarGrid {
                center_x: center_x,
                center_y: center_y,
                polygons: grid_polygons,
                axes: axis_lines,
            }

            for (orig_idx, color, poly_pts, _) in &series_polygons {
                polygon {
                    key: "series-radar-{orig_idx}",
                    points: "{poly_pts}",
                    fill: "{color}",
                    fill_opacity: "0.25",
                    stroke: "{color}",
                    stroke_width: "2",
                    style: "filter: drop-shadow(0 0 6px {color}66);",
                    pointer_events: "none",
                }
            }

            if with_dots {
                ChartDotMarkers {
                    dots: dots,
                    hovered_index: hover_axis(),
                    hit_signal: hover_axis,
                }
            }

            ChartAxisLabels {
                ticks: axis_ticks,
                on_hover: hover_axis,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(axis: &str, vals: &[(&str, f64)]) -> RadarDataPoint {
        let mut p = RadarDataPoint::new(axis);
        for (k, v) in vals {
            p = p.with_value(*k, *v);
        }
        p
    }

    // Regression for #104 (issue #300): empty and all-zero data fall back to a
    // safe divisor instead of producing NaN / division by zero.
    #[test]
    fn test_radar_scale_max_fallbacks() {
        let series = ChartSeries::new("a");
        let active = vec![(0, &series)];
        // No data at all -> safe fallback.
        assert_eq!(radar_scale_max(&[], &active), 1.0);
        // All-zero values fail the > 0 filter -> fallback.
        let zeros = vec![pt("x", &[("a", 0.0)]), pt("y", &[("a", 0.0)])];
        assert_eq!(radar_scale_max(&zeros, &active), 1.0);
        // All-negative values also fall back.
        let negs = vec![pt("x", &[("a", -5.0)])];
        assert_eq!(radar_scale_max(&negs, &active), 1.0);
        // Normal case: the true maximum is kept.
        let data = vec![pt("x", &[("a", 12.0)]), pt("y", &[("a", 40.0)])];
        assert_eq!(radar_scale_max(&data, &active), 40.0);
    }

    // Regression for #104 (issue #300): negative radii clamp to the center.
    #[test]
    fn test_radar_point_radius_clamps_negatives() {
        assert_eq!(radar_point_radius(-7.5, 40.0, 110.0), 0.0);
        assert_eq!(radar_point_radius(0.0, 40.0, 110.0), 0.0);
        assert_eq!(radar_point_radius(20.0, 40.0, 110.0), 55.0);
        assert_eq!(radar_point_radius(40.0, 40.0, 110.0), 110.0);
    }
}
