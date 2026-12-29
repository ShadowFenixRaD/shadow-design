use dioxus::prelude::*;
use std::collections::BTreeSet;

use super::primitives::{
    compute_min_max, filter_active_series, generate_stacked_area_band_path, generate_svg_area_path,
    generate_svg_path, get_series_color, safe_range, ChartAxisLabels, ChartAxisTick,
    ChartDataPoint, ChartDot, ChartDotMarkers, ChartFrame, ChartGradient, ChartGradientDefs,
    ChartHoverZones, ChartPlotMetrics, ChartSeries, ChartTooltipData, CurveType,
};

/// Grafico ad area vettoriale SVG con supporto per serie sovrapposte/impilate (Stacked Area), gradienti sfumati e tooltip interattivo.
#[allow(clippy::type_complexity)]
#[component]
pub fn AreaChart(
    #[props(default)] data: Vec<ChartDataPoint>,
    #[props(default)] series: Vec<ChartSeries>,
    #[props(default)] curve_type: CurveType,
    #[props(default = true)] stacked: bool,
    #[props(default = true)] with_gradient: bool,
    #[props(default = true)] with_dots: bool,
    #[props(default = true)] with_grid: bool,
    #[props(default = true)] with_tooltip: bool,
    #[props(default = true)] with_legend: bool,
    #[props(default = 300)] height: u32,
    #[props(default)] class: String,
) -> Element {
    let hidden_series = use_signal(BTreeSet::<String>::new);
    let mut hover_index = use_signal(|| None::<usize>);
    let chart_uid = shadow_a11y::a11y::use_unique_id("area-chart", None);

    let m = ChartPlotMetrics::cartesian();
    let active_series = filter_active_series(&series, &hidden_series());

    let n = data.len();
    let x_step = m.x_step(n);

    // Compute scales and coordinates (Stacked or Normal)
    let (series_renders, min_val, range) = if stacked {
        let mut max_sum = 1.0f64;
        for pt in &data {
            let sum: f64 = active_series
                .iter()
                .filter_map(|(_, s)| pt.get(&s.name))
                .sum();
            if sum > max_sum {
                max_sum = sum;
            }
        }

        let mut renders = Vec::new();
        let mut prev_top_coords: Vec<(f64, f64)> = (0..n)
            .map(|i| (m.point_x(i, x_step), m.baseline_y))
            .collect();
        let mut cumulative_values = vec![0.0f64; n];

        for &(orig_idx, s) in &active_series {
            let color = get_series_color(orig_idx, s.color.as_deref());
            let mut top_coords = Vec::with_capacity(n);
            let mut bottom_coords = Vec::with_capacity(n);

            for (i, pt) in data.iter().enumerate() {
                let val = pt.get(&s.name).unwrap_or(0.0).max(0.0);
                let cx = m.point_x(i, x_step);
                let bot_y = prev_top_coords[i].1;
                cumulative_values[i] += val;
                let top_y = m.value_y(cumulative_values[i], 0.0, max_sum);
                top_coords.push((cx, top_y));
                bottom_coords.push((cx, bot_y));
            }

            prev_top_coords = top_coords.clone();
            renders.push((orig_idx, color, top_coords, bottom_coords));
        }

        (renders, 0.0, max_sum)
    } else {
        let active_series_refs: Vec<ChartSeries> =
            active_series.iter().map(|&(_, s)| (*s).clone()).collect();
        let (min_val, max_val) = compute_min_max(&data, &active_series_refs);
        let range = safe_range(min_val, max_val);

        let renders = active_series
            .iter()
            .map(|&(orig_idx, s)| {
                let color = get_series_color(orig_idx, s.color.as_deref());
                let top_coords: Vec<(f64, f64)> = data
                    .iter()
                    .enumerate()
                    .map(|(i, pt)| {
                        let v = pt.get(&s.name).unwrap_or(0.0);
                        (m.point_x(i, x_step), m.value_y(v, min_val, range))
                    })
                    .collect();
                let bottom_coords: Vec<(f64, f64)> = (0..n)
                    .map(|i| (m.point_x(i, x_step), m.baseline_y))
                    .collect();
                (orig_idx, color, top_coords, bottom_coords)
            })
            .collect();

        (renders, min_val, range)
    };

    // Value rendered at the top of the plot (y = pad_top), used for the axis top tick.
    let top_of_scale = min_val + range;

    let tooltip_data = if with_tooltip {
        hover_index().and_then(|idx| {
            let pt = data.get(idx)?;
            let cx = m.point_x(idx, x_step);
            // Anchor the tooltip at the topmost visible series at the hovered
            // index (highest y is baseline, so pick the minimum y).
            let cy = series_renders
                .iter()
                .filter_map(|s| s.2.get(idx).map(|p| p.1))
                .fold(f64::INFINITY, f64::min)
                .max(m.pad_top);
            Some(ChartTooltipData::from_series_point(
                pt,
                &active_series,
                cx,
                cy,
                m.svg_w,
                m.svg_h,
            ))
        })
    } else {
        None
    };

    let gradients: Vec<ChartGradient> = series_renders
        .iter()
        .map(|(orig_idx, color, _, _)| ChartGradient {
            id: format!("{chart_uid}-grad-{orig_idx}"),
            color: color.clone(),
            top_opacity: "0.55",
            bottom_opacity: "0.05",
        })
        .collect();

    let dots: Vec<ChartDot> = if with_dots {
        series_renders
            .iter()
            .flat_map(|(_, color, top_coords, _)| {
                top_coords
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

    let mut ticks: Vec<ChartAxisTick> = data
        .iter()
        .enumerate()
        .map(|(i, pt)| {
            ChartAxisTick::new(m.point_x(i, x_step), m.baseline_y + 20.0, pt.label.clone())
        })
        .collect();
    ticks.push(
        ChartAxisTick::new(
            m.pad_left - 8.0,
            m.pad_top + 6.0,
            format!("{top_of_scale:.0}"),
        )
        .with_anchor("end")
        .with_fill("rgba(255, 255, 255, 0.40)")
        .with_font_size("10"),
    );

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

            ChartGradientDefs { gradients: gradients }

            for (orig_idx, color, top_coords, bottom_coords) in &series_renders {
                {
                    let area_d = if stacked {
                        generate_stacked_area_band_path(top_coords, bottom_coords, curve_type)
                    } else {
                        generate_svg_area_path(top_coords, m.baseline_y, curve_type)
                    };
                    let line_d = generate_svg_path(top_coords, curve_type);
                    rsx! {
                        if with_gradient {
                            path {
                                d: "{area_d}",
                                fill: "url(#{chart_uid}-grad-{orig_idx})",
                                pointer_events: "none",
                            }
                        }
                        path {
                            d: "{line_d}",
                            fill: "none",
                            stroke: "{color}",
                            stroke_width: "2.5",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            style: "filter: drop-shadow(0 0 6px {color}88);",
                            pointer_events: "none",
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
