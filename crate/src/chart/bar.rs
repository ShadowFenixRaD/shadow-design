use dioxus::prelude::*;
use std::collections::BTreeSet;

use super::primitives::{
    filter_active_series, get_series_color, ChartAxisLabels, ChartAxisTick, ChartDataPoint,
    ChartFrame, ChartHoverZones, ChartOrientation, ChartPlotMetrics, ChartSeries, ChartTooltipData,
};

/// Bar calculation and layout mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BarChartType {
    #[default]
    Default,
    Stacked,
    Percent,
}

/// SVG vector bar chart supporting vertical/horizontal and grouped/stacked layouts.
#[component]
pub fn BarChart(
    #[props(default)] data: Vec<ChartDataPoint>,
    #[props(default)] series: Vec<ChartSeries>,
    #[props(default)] orientation: ChartOrientation,
    #[props(default)] chart_type: BarChartType,
    #[props(default = 4)] bar_radius: u32,
    #[props(default = true)] with_grid: bool,
    #[props(default = true)] with_tooltip: bool,
    #[props(default = true)] with_legend: bool,
    #[props(default = 300)] height: u32,
    #[props(default)] class: String,
) -> Element {
    let hidden_series = use_signal(BTreeSet::<String>::new);
    let mut hover_index = use_signal(|| None::<usize>);

    let m = ChartPlotMetrics::cartesian();
    let active_series = filter_active_series(&series, &hidden_series());

    let max_val = match chart_type {
        BarChartType::Percent => 100.0,
        BarChartType::Stacked => {
            let mut max_sum = 1.0f64;
            for p in &data {
                let sum: f64 = active_series.iter().filter_map(|(_, s)| p.get(&s.name)).sum();
                if sum > max_sum {
                    max_sum = sum;
                }
            }
            max_sum
        }
        BarChartType::Default => {
            let mut max = 1.0f64;
            for p in &data {
                for (_, s) in &active_series {
                    if let Some(v) = p.get(&s.name) {
                        if v > max {
                            max = v;
                        }
                    }
                }
            }
            max
        }
    };

    let n = data.len();
    let group_w = if n > 0 { m.plot_w / n as f64 } else { m.plot_w };
    let group_inner_w = group_w * 0.75;
    let group_offset_x = (group_w - group_inner_w) / 2.0;

    let num_active = active_series.len().max(1);
    let bar_w = group_inner_w / num_active as f64;

    let tooltip_data = if with_tooltip {
        hover_index().and_then(|idx| {
            let pt = data.get(idx)?;
            let cx = m.pad_left + idx as f64 * group_w + group_w / 2.0;
            Some(ChartTooltipData::from_series_point(
                pt,
                &active_series,
                cx,
                m.svg_h * 0.35,
                m.svg_w,
                m.svg_h,
            ))
        })
    } else {
        None
    };

    let ticks: Vec<ChartAxisTick> = data
        .iter()
        .enumerate()
        .map(|(i, pt)| {
            let group_x = m.pad_left + i as f64 * group_w + group_offset_x;
            let fill = if hover_index() == Some(i) {
                "rgba(255, 255, 255, 0.95)"
            } else {
                "rgba(255, 255, 255, 0.45)"
            };
            ChartAxisTick::new(
                group_x + group_inner_w / 2.0,
                m.baseline_y + 20.0,
                pt.label.clone(),
            )
            .with_fill(fill)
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

            for (i, pt) in data.iter().enumerate() {
                {
                    let is_hovered = hover_index() == Some(i);
                    let group_x = m.pad_left + i as f64 * group_w + group_offset_x;
                    let opacity_val = if hover_index().is_some() && !is_hovered { "0.55" } else { "1.0" };

                    rsx! {
                        g { key: "bar-group-{i}",
                            if chart_type == BarChartType::Default {
                                for (sub_idx, &(orig_idx, s)) in active_series.iter().enumerate() {
                                    {
                                        let val = pt.get(&s.name).unwrap_or(0.0);
                                        let bh = ((val / max_val) * m.plot_h).max(0.0);
                                        let bx = group_x + sub_idx as f64 * bar_w;
                                        let by = m.baseline_y - bh;
                                        let color = get_series_color(orig_idx, s.color.as_deref());

                                        rsx! {
                                            rect {
                                                key: "bar-{i}-{sub_idx}",
                                                x: "{bx + 1.0}",
                                                y: "{by}",
                                                width: "{(bar_w - 2.0).max(1.0)}",
                                                height: "{bh}",
                                                rx: "{bar_radius}",
                                                ry: "{bar_radius}",
                                                fill: "{color}",
                                                stroke: if is_hovered { "#ffffff" } else { "none" },
                                                stroke_width: if is_hovered { "1.5" } else { "0" },
                                                opacity: "{opacity_val}",
                                                class: "transition-all duration-150",
                                                pointer_events: "none",
                                            }
                                        }
                                    }
                                }
                            } else {
                                {
                                    let total: f64 = active_series.iter().filter_map(|(_, s)| pt.get(&s.name)).sum();
                                    let mut current_bottom = m.baseline_y;
                                    // Track the topmost positive segment so only it gets
                                    // rounded corners; internal seams stay square.
                                    let mut topmost_at: Option<usize> = None;
                                    for (j, &(_, s)) in active_series.iter().enumerate() {
                                        if pt.get(&s.name).is_some_and(|v| v > 0.0) {
                                            topmost_at = Some(j);
                                        }
                                    }
                                    let mut seg_idx = 0usize;

                                    rsx! {
                                        for &(orig_idx, s) in &active_series {
                                            {
                                                let val = pt.get(&s.name).unwrap_or(0.0);
                                                let norm_val = if chart_type == BarChartType::Percent {
                                                    if total > 0.0 { (val / total) * 100.0 } else { 0.0 }
                                                } else {
                                                    val
                                                };
                                                let bh = ((norm_val / max_val) * m.plot_h).max(0.0);
                                                let by = current_bottom - bh;
                                                let color = get_series_color(orig_idx, s.color.as_deref());
                                                current_bottom = by;
                                                let is_top = topmost_at == Some(seg_idx);
                                                seg_idx += 1;

                                                rsx! {
                                                    rect {
                                                        key: "stack-bar-{i}-{orig_idx}",
                                                        x: "{group_x}",
                                                        y: "{by}",
                                                        width: "{group_inner_w}",
                                                        height: "{bh}",
                                                        rx: if is_top { bar_radius } else { 0 },
                                                        ry: if is_top { bar_radius } else { 0 },
                                                        fill: "{color}",
                                                        stroke: if is_hovered { "#ffffff" } else { "none" },
                                                        stroke_width: if is_hovered { "1.5" } else { "0" },
                                                        opacity: "{opacity_val}",
                                                        class: "transition-all duration-150",
                                                        pointer_events: "none",
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            ChartAxisLabels { ticks: ticks }

            ChartHoverZones {
                count: n,
                pad_left: m.pad_left,
                step: group_w,
                svg_w: m.svg_w,
                svg_h: m.svg_h,
                centered: false,
                hover_index: hover_index,
            }
        }
    }
}
