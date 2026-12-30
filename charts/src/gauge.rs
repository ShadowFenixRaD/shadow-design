use dioxus::prelude::*;
use std::f64::consts::PI;

use super::primitives::{clamp_fraction, ChartAxisLabels, ChartAxisTick, ChartFrame};

/// Grafico a tachimetro (Gauge) ad arco o barra radiale circolare per metriche di completamento.
#[component]
pub fn GaugeChart(
    #[props(default)] value: f64,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 14)] thickness: u32,
    #[props(default)] label: Option<String>,
    #[props(default)] sublabel: Option<String>,
    #[props(default)] color: Option<String>,
    #[props(default)] thresholds: Vec<(f64, String)>,
    #[props(default = 220)] height: u32,
    #[props(default)] class: String,
) -> Element {
    let (clamped_val, fraction) = clamp_fraction(value, min, max);

    let svg_w = 260.0;
    let svg_h = 200.0;
    let center_x = svg_w / 2.0;
    let center_y = 135.0;
    let radius = 85.0;

    // Arc from 150° to 390° (240-degree sweep)
    let start_angle = 150.0 * (PI / 180.0);
    let total_sweep = 240.0 * (PI / 180.0);
    let current_sweep = fraction * total_sweep;
    let end_angle = start_angle + total_sweep;
    let value_angle = start_angle + current_sweep;

    let resolved_color = color.unwrap_or_else(|| {
        let mut chosen = "#a855f7".to_string();
        // Pick the color of the highest matching threshold regardless of input order.
        let mut best: Option<(f64, &str)> = None;
        for (thresh, col) in &thresholds {
            if clamped_val >= *thresh && best.is_none_or(|(b, _)| *thresh >= b) {
                best = Some((*thresh, col.as_str()));
            }
        }
        if let Some((_, col)) = best {
            chosen = col.to_string();
        }
        chosen
    });

    let bg_x1 = center_x + radius * start_angle.cos();
    let bg_y1 = center_y + radius * start_angle.sin();
    let bg_x2 = center_x + radius * end_angle.cos();
    let bg_y2 = center_y + radius * end_angle.sin();

    let bg_arc_d = format!(
        "M {:.2} {:.2} A {:.2} {:.2} 0 1 1 {:.2} {:.2}",
        bg_x1, bg_y1, radius, radius, bg_x2, bg_y2
    );

    let val_x2 = center_x + radius * value_angle.cos();
    let val_y2 = center_y + radius * value_angle.sin();
    let large_arc = if current_sweep > PI { 1 } else { 0 };

    let val_arc_d = format!(
        "M {:.2} {:.2} A {:.2} {:.2} 0 {} 1 {:.2} {:.2}",
        bg_x1, bg_y1, radius, radius, large_arc, val_x2, val_y2
    );

    let mut ticks = vec![
        ChartAxisTick::new(center_x, center_y - 8.0, format!("{clamped_val:.1}"))
            .with_fill("#ffffff")
            .with_font_size("28")
            .with_bold(true),
        ChartAxisTick::new(bg_x1 - 4.0, bg_y1 + 16.0, format!("{min:.0}"))
            .with_fill("rgba(255, 255, 255, 0.35)")
            .with_font_size("10"),
        ChartAxisTick::new(bg_x2 + 4.0, bg_y2 + 16.0, format!("{max:.0}"))
            .with_fill("rgba(255, 255, 255, 0.35)")
            .with_font_size("10"),
    ];
    if let Some(lbl) = label {
        ticks.push(
            ChartAxisTick::new(center_x, center_y + 14.0, lbl)
                .with_fill("rgba(255, 255, 255, 0.7)")
                .with_font_size("12"),
        );
    }
    if let Some(sub) = sublabel {
        ticks.push(
            ChartAxisTick::new(center_x, center_y + 30.0, sub)
                .with_fill("rgba(255, 255, 255, 0.4)")
                .with_font_size("10.5"),
        );
    }

    rsx! {
        ChartFrame {
            view_box: format!("0 0 {svg_w} {svg_h}"),
            height: height,
            class: class,
            outer_class: "flex flex-col items-center select-none".to_string(),

            path {
                d: "{bg_arc_d}",
                fill: "none",
                stroke: "rgba(255, 255, 255, 0.08)",
                stroke_width: "{thickness}",
                stroke_linecap: "round",
            }

            if fraction > 0.001 {
                path {
                    d: "{val_arc_d}",
                    fill: "none",
                    stroke: "{resolved_color}",
                    stroke_width: "{thickness}",
                    stroke_linecap: "round",
                    style: "filter: drop-shadow(0 0 8px {resolved_color}aa);",
                }
            }

            ChartAxisLabels { ticks: ticks }
        }
    }
}

/// Barra di progresso circolare radiale (RadialBar a 360°).
#[component]
pub fn RadialBar(
    #[props(default)] value: f64,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 10)] thickness: u32,
    #[props(default = 60.0)] radius: f64,
    #[props(default)] color: Option<String>,
    #[props(default)] label: Option<String>,
    #[props(default = 160)] height: u32,
    #[props(default)] class: String,
) -> Element {
    let (_, fraction) = clamp_fraction(value, min, max);
    let circumference = 2.0 * PI * radius;
    let stroke_offset = circumference * (1.0 - fraction);

    let resolved_color = color.unwrap_or_else(|| "#00f0ff".to_string());
    let size = (radius * 2.0 + thickness as f64 * 2.0 + 20.0).max(120.0);
    let center = size / 2.0;

    let pct_y = if label.is_some() {
        center - 2.0
    } else {
        center + 5.0
    };
    let mut ticks = vec![
        ChartAxisTick::new(center, pct_y, format!("{:.0}%", fraction * 100.0))
            .with_fill("#ffffff")
            .with_font_size("18")
            .with_bold(true),
    ];
    if let Some(lbl) = label {
        ticks.push(ChartAxisTick::new(center, center + 14.0, lbl).with_font_size("10.5"));
    }

    rsx! {
        ChartFrame {
            view_box: format!("0 0 {size} {size}"),
            height: height,
            class: class,
            outer_class: "flex flex-col items-center select-none".to_string(),

            circle {
                cx: "{center}",
                cy: "{center}",
                r: "{radius}",
                fill: "none",
                stroke: "rgba(255, 255, 255, 0.08)",
                stroke_width: "{thickness}",
            }

            circle {
                cx: "{center}",
                cy: "{center}",
                r: "{radius}",
                fill: "none",
                stroke: "{resolved_color}",
                stroke_width: "{thickness}",
                stroke_dasharray: "{circumference}",
                stroke_dashoffset: "{stroke_offset}",
                stroke_linecap: "round",
                transform: "rotate(-90 {center} {center})",
                style: "filter: drop-shadow(0 0 6px {resolved_color}aa); transition: stroke-dashoffset 0.3s ease;",
            }

            ChartAxisLabels { ticks: ticks }
        }
    }
}
