use dioxus::prelude::*;

use super::primitives::{
    generate_svg_area_path, generate_svg_path, ChartContainer, ChartGradient, ChartGradientDefs,
    ChartTooltip, CurveType,
};

/// Trend direction for automatic coloring.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TrendDirection {
    #[default]
    Auto,
    Positive,
    Negative,
    Neutral,
}

/// Compact axis-free vector micro-chart optimized for metric cards and financial dashboards.
#[component]
pub fn Sparkline(
    #[props(default)] data: Vec<f64>,
    #[props(default)] trend: TrendDirection,
    #[props(default = true)] with_fill: bool,
    #[props(default)] curve_type: CurveType,
    #[props(default = 2.0)] stroke_width: f64,
    #[props(default = 120)] width: u32,
    #[props(default = 36)] height: u32,
    #[props(default)] color: Option<String>,
    #[props(default)] class: String,
) -> Element {
    let grad_id = shadow_a11y::a11y::use_unique_id("spark-grad", None);
    let mut hover_index = use_signal(|| None::<usize>);

    if data.is_empty() {
        return rsx! {
            div { class: "inline-block {class}", style: "width: {width}px; height: {height}px;" }
        };
    }

    let min_val = data.iter().copied().fold(f64::INFINITY, f64::min);
    let max_val = data.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    // Normalize to [0, 1] even for flat ranges so `range` can never be 0 or NaN.
    // A flat (non-finite-span) series renders as a centered line instead of
    // pinning to the bottom edge.
    let range = (max_val - min_val).max(f64::EPSILON);
    let flat = (max_val - min_val) <= 0.0 || !max_val.is_finite() || !min_val.is_finite();

    let w = width as f64;
    let h = height as f64;
    let pad_y = stroke_width + 1.0;
    let plot_h = (h - pad_y * 2.0).max(1.0);

    let n = data.len();
    let x_step = if n > 1 { w / (n - 1) as f64 } else { w };

    let coords: Vec<(f64, f64)> = data
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let cx = i as f64 * x_step;
            let cy = if flat {
                pad_y + plot_h / 2.0
            } else {
                pad_y + plot_h - ((v - min_val) / range) * plot_h
            };
            (cx, cy)
        })
        .collect();

    let resolved_color = color.unwrap_or_else(|| match trend {
        TrendDirection::Positive => "#00ff9d".to_string(),
        TrendDirection::Negative => "#ff1744".to_string(),
        TrendDirection::Neutral => "#a1a1aa".to_string(),
        TrendDirection::Auto => {
            let first = data.first().copied().unwrap_or(0.0);
            let last = data.last().copied().unwrap_or(0.0);
            if last > first {
                "#00ff9d".to_string()
            } else if last < first {
                "#ff1744".to_string()
            } else {
                "#a855f7".to_string()
            }
        }
    });

    let line_path = generate_svg_path(&coords, curve_type);
    let area_path = generate_svg_area_path(&coords, h, curve_type);
    let active_point =
        hover_index().and_then(|idx| Some((idx, coords.get(idx).copied()?, *data.get(idx)?)));

    rsx! {
        ChartContainer {
            view_box: format!("0 0 {width} {height}"),
            height: height,
            container_class: format!("relative inline-block select-none shrink-0 {class}"),
            container_style: format!("width: {width}px; height: {height}px;"),
            onmousemove: move |evt: MouseEvent| {
                let c = evt.element_coordinates();
                if c.x < 0.0 || c.x > w || c.y < -5.0 || c.y > h + 5.0 {
                    hover_index.set(None);
                    return;
                }
                let ratio = (c.x / w).clamp(0.0, 1.0);
                let idx = (ratio * (n - 1) as f64).round() as usize;
                hover_index.set(Some(idx.min(n - 1)));
            },
            onmouseleave: move |_| hover_index.set(None),
            onpointerleave: move |_| hover_index.set(None),
            overlay: active_point.map(|(_, (cx, cy), val)| {
                rsx! {
                    ChartTooltip {
                        title: format!("{val:.2}"),
                        x: cx,
                        y: cy,
                        align_right: cx > w / 2.0,
                        compact: true,
                        visible: true,
                    }
                }
            }),

            ChartGradientDefs {
                gradients: vec![ChartGradient {
                    id: grad_id.clone(),
                    color: resolved_color.clone(),
                    top_opacity: "0.35",
                    bottom_opacity: "0.0",
                }],
            }
            if with_fill {
                path {
                    d: "{area_path}",
                    fill: "url(#{grad_id})",
                    pointer_events: "none",
                }
            }
            path {
                d: "{line_path}",
                fill: "none",
                stroke: "{resolved_color}",
                stroke_width: "{stroke_width}",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "filter: drop-shadow(0 0 4px {resolved_color}88);",
                pointer_events: "none",
            }
            if let Some((_, (cx, cy), _)) = active_point {
                circle {
                    cx: "{cx}",
                    cy: "{cy}",
                    r: "3.5",
                    fill: "{resolved_color}",
                    stroke: "#ffffff",
                    stroke_width: "1.5",
                    pointer_events: "none",
                }
            }
        }
    }
}
