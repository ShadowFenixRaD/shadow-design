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

/// Bounds `(lo, hi)` for Default-mode bars: zero baseline always included and
/// a degenerate range (`hi == lo`) widened by 1.0 so scaling never divides by zero.
///
/// Extracted verbatim from the `BarChart` render loop (issue #300) so the scale
/// math is unit-testable without rendering.
#[must_use]
fn default_bar_bounds(
    data: &[ChartDataPoint],
    active_series: &[(usize, &ChartSeries)],
) -> (f64, f64) {
    let mut min_v: Option<f64> = None;
    let mut max_v: Option<f64> = None;
    for p in data {
        for (_, s) in active_series {
            if let Some(v) = p.get(&s.name) {
                min_v = Some(min_v.map_or(v, |m| m.min(v)));
                max_v = Some(max_v.map_or(v, |m| m.max(v)));
            }
        }
    }
    let lo = min_v.unwrap_or(0.0).min(0.0);
    let hi = max_v.unwrap_or(0.0).max(0.0);
    if (hi - lo).abs() < f64::EPSILON {
        (lo, lo + 1.0)
    } else {
        (lo, hi)
    }
}

/// Bounds `(lo, hi)` for Stacked-mode bars from per-point positive/negative sums:
/// zero baseline always included and a degenerate range (`hi == lo`) widened by 1.0.
///
/// Extracted verbatim from the `BarChart` render loop (issue #300) so the scale
/// math is unit-testable without rendering.
#[must_use]
fn stacked_bar_bounds(
    data: &[ChartDataPoint],
    active_series: &[(usize, &ChartSeries)],
) -> (f64, f64) {
    let mut min_sum: Option<f64> = None;
    let mut max_sum: Option<f64> = None;
    for p in data {
        let mut pos = 0.0f64;
        let mut neg = 0.0f64;
        for (_, s) in active_series {
            if let Some(v) = p.get(&s.name) {
                if v >= 0.0 {
                    pos += v;
                } else {
                    neg += v;
                }
            }
        }
        min_sum = Some(min_sum.map_or(neg, |m| m.min(neg)));
        max_sum = Some(max_sum.map_or(pos, |m| m.max(pos)));
    }
    let lo = min_sum.unwrap_or(0.0).min(0.0);
    let hi = max_sum.unwrap_or(0.0).max(0.0);
    if (hi - lo).abs() < f64::EPSILON {
        (lo, lo + 1.0)
    } else {
        (lo, hi)
    }
}

/// Length of a single bar rectangle along one axis for a raw value:
/// absolute-magnitude scaled by `range`, never negative.
#[must_use]
fn bar_value_length(val: f64, range: f64, axis_len: f64) -> f64 {
    ((val.abs() / range) * axis_len).max(0.0)
}

/// Distance from the plot top to the shared zero baseline for bounds
/// `(min_val, max_val)` over `axis_len` — positive bars stack above it and
/// negative values render below it.
#[must_use]
fn zero_baseline_offset(min_val: f64, max_val: f64, axis_len: f64) -> f64 {
    (max_val / (max_val - min_val)) * axis_len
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

    let (min_val, max_val) = match chart_type {
        BarChartType::Percent => (0.0, 100.0),
        BarChartType::Stacked => stacked_bar_bounds(&data, &active_series),
        BarChartType::Default => default_bar_bounds(&data, &active_series),
    };
    let range = max_val - min_val;
    let is_horizontal = orientation == ChartOrientation::Horizontal;

    let n = data.len();
    let group_w = if n > 0 { m.plot_w / n as f64 } else { m.plot_w };
    let group_inner_w = group_w * 0.75;
    let group_offset_x = (group_w - group_inner_w) / 2.0;

    let group_h = if n > 0 { m.plot_h / n as f64 } else { m.plot_h };
    let group_inner_h = group_h * 0.75;
    let group_offset_y = (group_h - group_inner_h) / 2.0;

    let num_active = active_series.len().max(1);
    let bar_w = group_inner_w / num_active as f64;
    let bar_h = group_inner_h / num_active as f64;

    let zero_y = m.pad_top + zero_baseline_offset(min_val, max_val, m.plot_h);
    let zero_x = m.pad_left + (-min_val / range) * m.plot_w;

    let tooltip_data = if with_tooltip {
        hover_index().and_then(|idx| {
            let pt = data.get(idx)?;
            let (cx, cy) = if is_horizontal {
                (
                    m.svg_w * 0.5,
                    m.pad_top + idx as f64 * group_h + group_h / 2.0,
                )
            } else {
                (
                    m.pad_left + idx as f64 * group_w + group_w / 2.0,
                    m.svg_h * 0.35,
                )
            };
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

    let ticks: Vec<ChartAxisTick> = data
        .iter()
        .enumerate()
        .map(|(i, pt)| {
            let fill = if hover_index() == Some(i) {
                "rgba(255, 255, 255, 0.95)"
            } else {
                "rgba(255, 255, 255, 0.45)"
            };
            if is_horizontal {
                let group_y = m.pad_top + i as f64 * group_h + group_offset_y;
                ChartAxisTick::new(
                    m.pad_left - 8.0,
                    group_y + group_inner_h / 2.0,
                    pt.label.clone(),
                )
                .with_anchor("end")
                .with_baseline("middle")
                .with_fill(fill)
            } else {
                let group_x = m.pad_left + i as f64 * group_w + group_offset_x;
                ChartAxisTick::new(
                    group_x + group_inner_w / 2.0,
                    m.baseline_y + 20.0,
                    pt.label.clone(),
                )
                .with_fill(fill)
            }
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
            grid: with_grid.then(|| m.grid_config(4, 5, is_horizontal)),
            tooltip: tooltip_data,
            legend_series: with_legend.then(|| series.clone()),
            hidden_series: hidden_series,

            if min_val < 0.0 {
                if is_horizontal {
                    line {
                        x1: "{zero_x}",
                        y1: "{m.pad_top}",
                        x2: "{zero_x}",
                        y2: "{m.baseline_y}",
                        stroke: "rgba(255, 255, 255, 0.25)",
                        stroke_width: "1",
                        pointer_events: "none",
                    }
                } else {
                    line {
                        x1: "{m.pad_left}",
                        y1: "{zero_y}",
                        x2: "{m.pad_left + m.plot_w}",
                        y2: "{zero_y}",
                        stroke: "rgba(255, 255, 255, 0.25)",
                        stroke_width: "1",
                        pointer_events: "none",
                    }
                }
            }

            for (i, pt) in data.iter().enumerate() {
                {
                    let is_hovered = hover_index() == Some(i);
                    let group_x = m.pad_left + i as f64 * group_w + group_offset_x;
                    let group_y = m.pad_top + i as f64 * group_h + group_offset_y;
                    let opacity_val = if hover_index().is_some() && !is_hovered { "0.55" } else { "1.0" };

                    rsx! {
                        g { key: "bar-group-{i}",
                            if chart_type == BarChartType::Default {
                                for (sub_idx, &(orig_idx, s)) in active_series.iter().enumerate() {
                                    {
                                        let val = pt.get(&s.name).unwrap_or(0.0);
                                        let color = get_series_color(orig_idx, s.color.as_deref());
                                        let (rx_x, rx_y, rx_w, rx_h) = if is_horizontal {
                                            let bw = bar_value_length(val, range, m.plot_w);
                                            let bx = if val >= 0.0 { zero_x } else { zero_x - bw };
                                            let by = group_y + sub_idx as f64 * bar_h + 1.0;
                                            (bx, by, bw, (bar_h - 2.0).max(1.0))
                                        } else {
                                            let bh = bar_value_length(val, range, m.plot_h);
                                            let bx = group_x + sub_idx as f64 * bar_w + 1.0;
                                            let by = if val >= 0.0 { zero_y - bh } else { zero_y };
                                            (bx, by, (bar_w - 2.0).max(1.0), bh)
                                        };

                                        rsx! {
                                            rect {
                                                key: "bar-{i}-{sub_idx}",
                                                x: "{rx_x}",
                                                y: "{rx_y}",
                                                width: "{rx_w}",
                                                height: "{rx_h}",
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
                                    let pos_total: f64 = active_series
                                        .iter()
                                        .filter_map(|(_, s)| pt.get(&s.name))
                                        .filter(|&v| v > 0.0)
                                        .sum();
                                    let mut pos_cursor = if is_horizontal { zero_x } else { zero_y };
                                    let mut neg_cursor = if is_horizontal { zero_x } else { zero_y };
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
                                                    if pos_total > 0.0 && val > 0.0 {
                                                        (val / pos_total) * 100.0
                                                    } else {
                                                        0.0
                                                    }
                                                } else {
                                                    val
                                                };
                                                let color = get_series_color(orig_idx, s.color.as_deref());
                                                let (rx_x, rx_y, rx_w, rx_h) = if is_horizontal {
                                                    let bw = bar_value_length(norm_val, range, m.plot_w);
                                                    let bx = if norm_val >= 0.0 {
                                                        let x = pos_cursor;
                                                        pos_cursor += bw;
                                                        x
                                                    } else {
                                                        neg_cursor -= bw;
                                                        neg_cursor
                                                    };
                                                    (bx, group_y, bw, group_inner_h)
                                                } else {
                                                    let bh = bar_value_length(norm_val, range, m.plot_h);
                                                    let by = if norm_val >= 0.0 {
                                                        pos_cursor -= bh;
                                                        pos_cursor
                                                    } else {
                                                        let y = neg_cursor;
                                                        neg_cursor += bh;
                                                        y
                                                    };
                                                    (group_x, by, group_inner_w, bh)
                                                };
                                                let is_top = topmost_at == Some(seg_idx);
                                                seg_idx += 1;

                                                rsx! {
                                                    rect {
                                                        key: "stack-bar-{i}-{orig_idx}",
                                                        x: "{rx_x}",
                                                        y: "{rx_y}",
                                                        width: "{rx_w}",
                                                        height: "{rx_h}",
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

            if is_horizontal {
                for i in 0..n {
                    {
                        let zy = m.pad_top + i as f64 * group_h;
                        rsx! {
                            rect {
                                key: "hover-h-{i}",
                                x: "0",
                                y: "{zy}",
                                width: "{m.svg_w}",
                                height: "{group_h.max(1.0)}",
                                fill: "rgba(0, 0, 0, 0.001)",
                                style: "pointer-events: all;",
                                onmouseenter: move |_| hover_index.set(Some(i)),
                                onmouseleave: move |_| hover_index.set(None),
                                onpointerleave: move |_| hover_index.set(None),
                            }
                        }
                    }
                }
            } else {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn active_one() -> Vec<(usize, ChartSeries)> {
        vec![(0, ChartSeries::new("s"))]
    }

    fn refs(active: &[(usize, ChartSeries)]) -> Vec<(usize, &ChartSeries)> {
        active.iter().map(|(i, s)| (*i, s)).collect()
    }

    // Regression for #104 (issue #300): sub-1.0 positive data scales to full
    // height — the high bound is NOT floored at 1.0.
    #[test]
    fn test_default_bar_bounds_subunit_data_has_no_unit_floor() {
        let data = vec![
            ChartDataPoint::new("a").with_value("s", 0.25),
            ChartDataPoint::new("b").with_value("s", 0.75),
        ];
        let active = active_one();
        let (lo, hi) = default_bar_bounds(&data, &refs(&active));
        assert_eq!((lo, hi), (0.0, 0.75));
        // Largest value fills the whole axis instead of being capped at 75%.
        assert_eq!(bar_value_length(0.75, hi - lo, 100.0), 100.0);
    }

    // Regression for #104 (issue #300): negative values keep headroom below
    // the zero baseline and get a non-zero bar length drawn downward from it.
    #[test]
    fn test_default_bar_bounds_negatives_map_below_zero_baseline() {
        let data = vec![
            ChartDataPoint::new("a").with_value("s", -2.0),
            ChartDataPoint::new("b").with_value("s", 3.0),
        ];
        let active = active_one();
        let (lo, hi) = default_bar_bounds(&data, &refs(&active));
        assert_eq!((lo, hi), (-2.0, 3.0));
        // Zero baseline sits strictly above the plot bottom: 3/(3-(-2)) of the axis.
        assert_eq!(zero_baseline_offset(lo, hi, 100.0), 60.0);
        // All-positive data puts the baseline exactly at the plot bottom.
        let pos = vec![ChartDataPoint::new("a").with_value("s", 5.0)];
        let (plo, phi) = default_bar_bounds(&pos, &refs(&active));
        assert_eq!((plo, phi), (0.0, 5.0));
        assert_eq!(zero_baseline_offset(plo, phi, 100.0), 100.0);
        // A negative value has the same magnitude as its positive twin.
        assert_eq!(bar_value_length(-2.0, hi - lo, 100.0), 40.0);
    }

    // Regression for #104 (issue #300): degenerate ranges (hi == lo) stay
    // guarded so scaling never divides by zero.
    #[test]
    fn test_default_bar_bounds_degenerate_range_guard() {
        let active = active_one();
        let empty: Vec<ChartDataPoint> = vec![];
        assert_eq!(default_bar_bounds(&empty, &refs(&active)), (0.0, 1.0));

        let zeros = vec![
            ChartDataPoint::new("a").with_value("s", 0.0),
            ChartDataPoint::new("b").with_value("s", 0.0),
        ];
        assert_eq!(default_bar_bounds(&zeros, &refs(&active)), (0.0, 1.0));

        // Constant positive data anchors the baseline at zero, no guard needed.
        let flat = vec![ChartDataPoint::new("a").with_value("s", 5.0)];
        assert_eq!(default_bar_bounds(&flat, &refs(&active)), (0.0, 5.0));
    }

    #[test]
    fn test_stacked_bar_bounds_sums_and_guard() {
        let active = vec![(0, ChartSeries::new("p")), (1, ChartSeries::new("n"))];
        let arefs = refs(&active);
        let data = vec![
            ChartDataPoint::point("a", [("p", 4.0), ("n", -1.0)]),
            ChartDataPoint::point("b", [("p", 2.0), ("n", -3.0)]),
        ];
        // Point a: pos=4, neg=-1; point b: pos=2, neg=-3 -> lo=-3, hi=4.
        assert_eq!(stacked_bar_bounds(&data, &arefs), (-3.0, 4.0));

        let empty: Vec<ChartDataPoint> = vec![];
        assert_eq!(stacked_bar_bounds(&empty, &arefs), (0.0, 1.0));

        let zeros = vec![ChartDataPoint::point("a", [("p", 0.0), ("n", 0.0)])];
        assert_eq!(stacked_bar_bounds(&zeros, &arefs), (0.0, 1.0));
    }

    #[test]
    fn test_bar_value_length_abs_and_guarded() {
        // Negatives get the same magnitude as positives (drawn below baseline).
        assert_eq!(bar_value_length(-4.0, 8.0, 100.0), 50.0);
        assert_eq!(bar_value_length(4.0, 8.0, 100.0), 50.0);
        assert_eq!(bar_value_length(0.0, 8.0, 100.0), 0.0);
    }
}
