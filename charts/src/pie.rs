use shadow_a11y::locale::use_locale; // issue #314: locale lives in the foundation crate, facade keeps a re-export shim at shadow_design::locale
use dioxus::prelude::*;
use std::f64::consts::PI;

use super::primitives::{
    get_series_color, ChartAxisLabels, ChartAxisTick, ChartFrame, ChartSeries, ChartTooltipData,
};

/// Singolo spicchio di dati per grafico a torta o ciambella.
#[derive(Clone, PartialEq, Debug)]
pub struct PieSegment {
    pub name: String,
    pub value: f64,
    pub color: Option<String>,
}

impl PieSegment {
    #[must_use]
    pub fn new(name: impl Into<String>, value: f64) -> Self {
        Self {
            name: name.into(),
            value,
            color: None,
        }
    }

    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// Grafico a torta vettoriale SVG con supporto per hover dinamico ed etichette percentuali.
#[component]
pub fn PieChart(
    #[props(default)] data: Vec<PieSegment>,
    #[props(default = true)] with_tooltip: bool,
    #[props(default = false)] with_labels: bool,
    #[props(default)] inner_radius: Option<f64>,
    #[props(default = 2.0)] stroke_width: f64,
    #[props(default)] center_label: Option<String>,
    #[props(default)] center_sublabel: Option<String>,
    #[props(default = 300)] height: u32,
    #[props(default)] class: String,
) -> Element {
    let mut hover_index = use_signal(|| None::<usize>);
    let locale = use_locale();

    let svg_w = 400.0;
    let svg_h = 300.0;
    let center_x = svg_w / 2.0;
    let center_y = svg_h / 2.0;
    let outer_radius = 110.0;
    let inner_r = inner_radius.unwrap_or(0.0);

    // Negative segment values are meaningless for pie geometry; clamp to 0 so
    // they render as empty slices instead of distorting the other angles.
    let total: f64 = data.iter().map(|s| s.value.max(0.0)).sum();

    let mut current_angle = -PI / 2.0;
    let mut slices = Vec::with_capacity(data.len());
    let mut legend_series = Vec::with_capacity(data.len());

    for (i, seg) in data.iter().enumerate() {
        let fraction = if total > 0.0 {
            seg.value.max(0.0) / total
        } else {
            0.0
        };
        let start_angle = current_angle;
        let end_angle = current_angle + fraction * 2.0 * PI;
        current_angle = end_angle;

        let color = get_series_color(i, seg.color.as_deref());
        slices.push((
            i,
            seg.name.clone(),
            seg.value,
            fraction,
            color,
            start_angle,
            end_angle,
        ));
        legend_series.push(ChartSeries {
            name: seg.name.clone(),
            label: None,
            color: seg.color.clone(),
            dashed: false,
        });
    }

    let tooltip_data = if with_tooltip {
        hover_index().and_then(|idx| {
            let item = slices.iter().find(|s| s.0 == idx)?;
            let (_, ref name, val, frac, ref col, start_a, end_a) = *item;
            let entries = vec![
                (name.clone(), format!("{val:.1}"), col.clone()),
                (
                    locale.chart_percentage.clone(),
                    format!("{:.1}%", frac * 100.0),
                    col.clone(),
                ),
            ];
            let mid_a = (start_a + end_a) / 2.0;
            let r_mid = (inner_r + outer_radius) / 2.0;
            let cx = center_x + r_mid * mid_a.cos();
            let cy = center_y + r_mid * mid_a.sin();
            Some(ChartTooltipData::from_svg(
                name.clone(),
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

    let mut center_ticks = Vec::new();
    if inner_r > 30.0 {
        if let Some(lbl) = &center_label {
            let y = if center_sublabel.is_some() {
                center_y - 4.0
            } else {
                center_y + 6.0
            };
            center_ticks.push(
                ChartAxisTick::new(center_x, y, lbl.clone())
                    .with_fill("#ffffff")
                    .with_font_size("18")
                    .with_bold(true),
            );
        }
        if let Some(sub) = &center_sublabel {
            center_ticks.push(
                ChartAxisTick::new(center_x, center_y + 16.0, sub.clone()).with_font_size("11"),
            );
        }
    }

    rsx! {
        ChartFrame {
            view_box: format!("0 0 {svg_w} {svg_h}"),
            height: height,
            class: class,
            outer_class: "w-full flex flex-col items-center".to_string(),
            inner_class: "max-w-md".to_string(),
            svg_width: svg_w,
            svg_height: svg_h,
            on_clear_hover: move |_| hover_index.set(None),
            tooltip: tooltip_data,
            legend_series: legend_series,
            hovered_legend_index: hover_index,
            legend_interactive_toggle: false,
            legend_class: "mt-2".to_string(),

            for (idx, _name, _, _, color, start_a, end_a) in &slices {
                {
                    let is_hovered = hover_index() == Some(*idx);
                    let r_out = if is_hovered { outer_radius + 6.0 } else { outer_radius };
                    let r_in = inner_r;

                    let x1_out = center_x + r_out * start_a.cos();
                    let y1_out = center_y + r_out * start_a.sin();
                    let x2_out = center_x + r_out * end_a.cos();
                    let y2_out = center_y + r_out * end_a.sin();

                    let sweep = end_a - start_a;
                    let is_full_circle = sweep >= 2.0 * PI - 0.0001;
                    let large_arc = if sweep > PI { 1 } else { 0 };

                    let path_d = if is_full_circle {
                        if r_in > 0.0 {
                            format!(
                                "M {:.2} {:.2} A {:.2} {:.2} 0 1 1 {:.2} {:.2} A {:.2} {:.2} 0 1 1 {:.2} {:.2} M {:.2} {:.2} A {:.2} {:.2} 0 1 0 {:.2} {:.2} A {:.2} {:.2} 0 1 0 {:.2} {:.2} Z",
                                center_x, center_y - r_out, r_out, r_out, center_x, center_y + r_out, r_out, r_out, center_x, center_y - r_out,
                                center_x, center_y - r_in, r_in, r_in, center_x, center_y + r_in, r_in, r_in, center_x, center_y - r_in
                            )
                        } else {
                            format!(
                                "M {:.2} {:.2} A {:.2} {:.2} 0 1 1 {:.2} {:.2} A {:.2} {:.2} 0 1 1 {:.2} {:.2} Z",
                                center_x, center_y - r_out, r_out, r_out, center_x, center_y + r_out, r_out, r_out, center_x, center_y - r_out
                            )
                        }
                    } else if r_in > 0.0 {
                        let x1_in = center_x + r_in * end_a.cos();
                        let y1_in = center_y + r_in * end_a.sin();
                        let x2_in = center_x + r_in * start_a.cos();
                        let y2_in = center_y + r_in * start_a.sin();

                        format!(
                            "M {:.2} {:.2} A {:.2} {:.2} 0 {} 1 {:.2} {:.2} L {:.2} {:.2} A {:.2} {:.2} 0 {} 0 {:.2} {:.2} Z",
                            x1_out, y1_out, r_out, r_out, large_arc, x2_out, y2_out,
                            x1_in, y1_in, r_in, r_in, large_arc, x2_in, y2_in
                        )
                    } else {
                        format!(
                            "M {:.2} {:.2} L {:.2} {:.2} A {:.2} {:.2} 0 {} 1 {:.2} {:.2} Z",
                            center_x, center_y, x1_out, y1_out, r_out, r_out, large_arc, x2_out, y2_out
                        )
                    };

                    let n_idx = *idx;
                    rsx! {
                        path {
                            key: "slice-{idx}",
                            d: "{path_d}",
                            fill: "{color}",
                            fill_rule: "evenodd",
                            stroke: if is_hovered { "#ffffff" } else { "#09090b" },
                            stroke_width: if is_hovered { "2.5" } else { "{stroke_width}" },
                            opacity: if hover_index().is_some() && !is_hovered { "0.6" } else { "1.0" },
                            style: "cursor: pointer;",
                            class: "transition-all duration-150",
                            onmouseenter: move |_| hover_index.set(Some(n_idx)),
                            onmouseleave: move |_| hover_index.set(None),
                            onpointerleave: move |_| hover_index.set(None),
                        }
                    }
                }
            }

            if !center_ticks.is_empty() {
                ChartAxisLabels { ticks: center_ticks }
            }

            if with_labels {
                for (idx, _name, _val, frac, _color, start_a, end_a) in &slices {
                    if *frac > 0.0 {
                        {
                            let mid_a = (start_a + end_a) / 2.0;
                            let r_mid = (inner_r + outer_radius) / 2.0;
                            let lx = center_x + r_mid * mid_a.cos();
                            let ly = center_y + r_mid * mid_a.sin();
                            rsx! {
                                ChartAxisLabels {
                                    key: "slice-label-{idx}",
                                    ticks: vec![
                                        ChartAxisTick::new(lx, ly + 4.0, format!("{:.0}%", frac * 100.0))
                                            .with_fill("#ffffff")
                                            .with_font_size("12")
                                            .with_bold(true),
                                    ],
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Grafico a ciambella vettoriale SVG (variante di `PieChart` con raggio interno preconfigurato).
#[component]
pub fn DonutChart(
    #[props(default)] data: Vec<PieSegment>,
    #[props(default = true)] with_tooltip: bool,
    #[props(default = false)] with_labels: bool,
    #[props(default = 65.0)] inner_radius: f64,
    #[props(default = 2.0)] stroke_width: f64,
    #[props(default)] center_label: Option<String>,
    #[props(default)] center_sublabel: Option<String>,
    #[props(default = 300)] height: u32,
    #[props(default)] class: String,
) -> Element {
    rsx! {
        PieChart {
            data: data,
            with_tooltip: with_tooltip,
            with_labels: with_labels,
            inner_radius: Some(inner_radius),
            stroke_width: stroke_width,
            center_label: center_label,
            center_sublabel: center_sublabel,
            height: height,
            class: class,
        }
    }
}
