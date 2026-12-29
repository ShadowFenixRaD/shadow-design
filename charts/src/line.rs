use dioxus::prelude::*;
use std::collections::BTreeSet;

use super::primitives::{
    compute_min_max, filter_active_series, generate_svg_path, get_series_color, safe_range,
    ChartAxisLabels, ChartAxisTick, ChartDataPoint, ChartDot, ChartDotMarkers, ChartFrame,
    ChartHoverZones, ChartPlotMetrics, ChartSeries, ChartTooltipData, CurveType,
};

/// Grafico a linee vettoriale SVG multi-serie con snodi interattivi e curve bezier continue.
#[allow(clippy::type_complexity)]
#[component]
pub fn LineChart(
    #[props(default)] data: Vec<ChartDataPoint>,
    #[props(default)] series: Vec<ChartSeries>,
    #[props(default)] curve_type: CurveType,
    #[props(default = true)] with_dots: bool,
    #[props(default = true)] with_grid: bool,
    #[props(default = 2.5)] stroke_width: f64,
    #[props(default = true)] connect_nulls: bool,
    #[props(default = true)] with_tooltip: bool,
    #[props(default = true)] with_legend: bool,
    #[props(default = 300)] height: u32,
    #[props(default)] class: String,
) -> Element {
    let hidden_series = use_signal(BTreeSet::<String>::new);
    let mut hover_index = use_signal(|| None::<usize>);

    let m = ChartPlotMetrics::cartesian();
    let active_series = filter_active_series(&series, &hidden_series());

    let active_series_refs: Vec<ChartSeries> =
        active_series.iter().map(|&(_, s)| (*s).clone()).collect();
    let (min_val, max_val) = compute_min_max(&data, &active_series_refs);
    let range = safe_range(min_val, max_val);

    let n = data.len();
    let x_step = m.x_step(n);

    // Coordinate segments for each series (points keep their original data index
    // so hover highlighting works when segments are split by null values).
    let series_lines: Vec<(String, bool, Vec<Vec<(usize, f64, f64)>>)> = active_series
        .iter()
        .map(|&(orig_idx, s)| {
            let color = get_series_color(orig_idx, s.color.as_deref());
            let mut segments: Vec<Vec<(usize, f64, f64)>> = Vec::new();
            let mut current_segment: Vec<(usize, f64, f64)> = Vec::new();

            for (i, pt) in data.iter().enumerate() {
                let cx = m.point_x(i, x_step);
                if let Some(v) = pt.get(&s.name) {
                    current_segment.push((i, cx, m.value_y(v, min_val, range)));
                } else if !connect_nulls && !current_segment.is_empty() {
                    segments.push(std::mem::take(&mut current_segment));
                }
            }
            if !current_segment.is_empty() {
                segments.push(current_segment);
            }

            (color, s.dashed, segments)
        })
        .collect();

    let tooltip_data = if with_tooltip {
        hover_index().and_then(|idx| {
            let pt = data.get(idx)?;
            Some(ChartTooltipData::from_series_point(
                pt,
                &active_series,
                m.point_x(idx, x_step),
                m.pad_top + m.plot_h / 2.0,
                m.svg_w,
                m.svg_h,
            ))
        })
    } else {
        None
    };

    let dots: Vec<ChartDot> = if with_dots {
        series_lines
            .iter()
            .flat_map(|(color, _, segments)| {
                segments.iter().flat_map(|seg| {
                    seg.iter().map(|&(data_idx, cx, cy)| ChartDot {
                        x: cx,
                        y: cy,
                        color: color.clone(),
                        index: data_idx,
                    })
                })
            })
            .collect()
    } else {
        Vec::new()
    };

    let ticks: Vec<ChartAxisTick> = data
        .iter()
        .enumerate()
        .map(|(i, pt)| {
            ChartAxisTick::new(m.point_x(i, x_step), m.baseline_y + 20.0, pt.label.clone())
        })
        .collect();

    rsx! {
        ChartFrame {
            view_box: m.view_box(),
            height: height,
            class: class,
            svg_width: m.svg_w,
            svg_height: m.svg_h,
            on_clear_hover: move |_| hover_index.set(None),
            grid: with_grid.then(|| m.grid_config(4, 5, false)),
            tooltip: tooltip_data,
            legend_series: with_legend.then(|| series.clone()),
            hidden_series: hidden_series,

            for (line_idx, (color, dashed, segments)) in series_lines.iter().enumerate() {
                for (seg_idx, seg) in segments.iter().enumerate() {
                    {
                        let path_d =
                            generate_svg_path(&seg.iter().map(|&(_, x, y)| (x, y)).collect::<Vec<_>>(), curve_type);
                        rsx! {
                            path {
                                key: "line-{line_idx}-{seg_idx}",
                                d: "{path_d}",
                                fill: "none",
                                stroke: "{color}",
                                stroke_width: "{stroke_width}",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                stroke_dasharray: if *dashed { "6 4" } else { "none" },
                                style: "filter: drop-shadow(0 0 6px {color}88);",
                                pointer_events: "none",
                            }
                        }
                    }
                }
            }

            if with_dots {
                ChartDotMarkers {
                    dots: dots,
                    hovered_index: hover_index(),
                }
            }

            ChartAxisLabels { ticks: ticks }

            ChartHoverZones {
                count: n,
                pad_left: m.pad_left,
                step: x_step,
                svg_w: m.svg_w,
                svg_h: m.svg_h,
                centered: true,
                cursor_x: hover_index().map(|idx| m.point_x(idx, x_step)),
                cursor_top: m.pad_top,
                cursor_bottom: m.baseline_y,
                hover_index: hover_index,
            }
        }
    }
}
