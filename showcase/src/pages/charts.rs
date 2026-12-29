use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::demo::VariantGrid;
use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

const PROPS: &[PropRow] = &[
    PropRow {
        name: "data",
        r#type: "Vec<ChartDataPoint> | Vec<PieSegment> | ...",
        default: "-",
        description: "Collezione fortemente tipizzata di coordinate o metriche",
    },
    PropRow {
        name: "series",
        r#type: "Vec<ChartSeries>",
        default: "-",
        description: "Series definition with labels, colors, and optional dashed stroke",
    },
    PropRow {
        name: "with_tooltip",
        r#type: "bool",
        default: "true",
        description: "Enables hover popover with live formatted values",
    },
    PropRow {
        name: "with_legend",
        r#type: "bool",
        default: "true",
        description: "Enables interactive legend with series visibility toggle",
    },
    PropRow {
        name: "height",
        r#type: "u32",
        default: "300",
        description: "Altezza minima del grafico in pixel all'interno dell'SVG responsive",
    },
];

const CHART_TABS: &[(&str, &str)] = &[
    ("area", "Area"),
    ("bar", "Bar"),
    ("line", "Line"),
    ("pie", "Pie & Donut"),
    ("radar", "Radar"),
    ("scatter", "Scatter / Bubble"),
    ("sparkline", "Sparkline"),
    ("gauge", "Gauge & Radial"),
    ("heatmap", "Heatmap"),
];

const HEATMAP_MODES: &[(&str, &str)] = &[
    ("month", "Vista Mensile (12 Mesi x 5 Canali)"),
    (
        "day",
        "Vista Giornaliera (Calendar Heatmap 52 Settimane x 7 Giorni)",
    ),
];

#[component]
pub fn ChartsPage() -> Element {
    let mut selected_chart_tab = use_signal(|| "area");
    let mut heatmap_mode = use_signal(|| "month");

    let sample_points = vec![
        ChartDataPoint::point(
            "Gen",
            [("revenue", 120.0), ("costs", 80.0), ("profit", 40.0)],
        ),
        ChartDataPoint::point(
            "Feb",
            [("revenue", 150.0), ("costs", 90.0), ("profit", 60.0)],
        ),
        ChartDataPoint::point(
            "Mar",
            [("revenue", 180.0), ("costs", 95.0), ("profit", 85.0)],
        ),
        ChartDataPoint::point(
            "Apr",
            [("revenue", 220.0), ("costs", 110.0), ("profit", 110.0)],
        ),
        ChartDataPoint::point(
            "Mag",
            [("revenue", 210.0), ("costs", 105.0), ("profit", 105.0)],
        ),
        ChartDataPoint::point(
            "Giu",
            [("revenue", 260.0), ("costs", 120.0), ("profit", 140.0)],
        ),
    ];

    let sample_series = vec![
        ChartSeries::new("revenue")
            .with_label("Ricavi (€k)")
            .with_color("#a855f7"),
        ChartSeries::new("costs")
            .with_label("Costi (€k)")
            .with_color("#ff1744")
            .with_dashed(true),
        ChartSeries::new("profit")
            .with_label("Margine (€k)")
            .with_color("#00ff9d"),
    ];

    let sample_pie = vec![
        PieSegment::new("Direct", 45.0).with_color("#a855f7"),
        PieSegment::new("Referral", 25.0).with_color("#00f0ff"),
        PieSegment::new("Social", 20.0).with_color("#00ff9d"),
        PieSegment::new("Organic", 10.0).with_color("#f59e0b"),
    ];

    let sample_radar = vec![
        RadarDataPoint::new("Speed")
            .with_value("Prodotto A", 85.0)
            .with_value("Prodotto B", 65.0),
        RadarDataPoint::new("Reliability")
            .with_value("Prodotto A", 90.0)
            .with_value("Prodotto B", 80.0),
        RadarDataPoint::new("Comfort")
            .with_value("Prodotto A", 70.0)
            .with_value("Prodotto B", 95.0),
        RadarDataPoint::new("Security")
            .with_value("Prodotto A", 95.0)
            .with_value("Prodotto B", 85.0),
        RadarDataPoint::new("Design")
            .with_value("Prodotto A", 80.0)
            .with_value("Prodotto B", 75.0),
    ];
    let radar_series = vec![
        ChartSeries::new("Prodotto A").with_color("#a855f7"),
        ChartSeries::new("Prodotto B").with_color("#00f0ff"),
    ];

    let sample_scatter = vec![
        ScatterPoint::new(10.0, 20.0)
            .with_z(5.0)
            .with_label("Alpha"),
        ScatterPoint::new(25.0, 45.0)
            .with_z(12.0)
            .with_label("Beta"),
        ScatterPoint::new(40.0, 30.0)
            .with_z(8.0)
            .with_label("Gamma"),
        ScatterPoint::new(55.0, 75.0)
            .with_z(18.0)
            .with_label("Delta"),
        ScatterPoint::new(70.0, 60.0)
            .with_z(14.0)
            .with_label("Epsilon"),
        ScatterPoint::new(85.0, 90.0)
            .with_z(22.0)
            .with_label("Zeta"),
    ];

    let spark_up = vec![32.7, 33.5, 35.0, 34.2, 37.8, 38.5, 40.1, 42.0];
    let spark_down = vec![60.0, 56.0, 52.0, 48.0, 38.0, 32.0, 24.0, 18.0];

    let sample_heatmap: Vec<HeatmapCell> = (0..12)
        .flat_map(|x| {
            (0..5).map(move |y| {
                let v = ((x * 7 + y * 13) % 40) as f64;
                HeatmapCell::new(x, y, v).with_label(format!("Mese {}, Canale {}", x + 1, y + 1))
            })
        })
        .collect();

    let day_names = ["Lun", "Mar", "Mer", "Gio", "Ven", "Sab", "Dom"];
    let sample_daily_heatmap: Vec<HeatmapCell> = (0..52)
        .flat_map(|w| {
            (0..7).map(move |d| {
                let count = if (w * 7 + d * 13) % 4 == 0 {
                    ((w * 3 + d * 5) % 15) as f64
                } else if (w * 11 + d) % 3 == 0 {
                    ((w + d * 2) % 8) as f64
                } else {
                    0.0
                };
                HeatmapCell::new(w, d, count).with_label(format!(
                    "Settimana {}, {}: {} commit",
                    w + 1,
                    day_names[d],
                    count as usize
                ))
            })
        })
        .collect();

    let sparkline_cards = [
        (
            "CPU Load",
            "42.0%",
            "+28.4% (+9.3pt)",
            &spark_up,
            TrendDirection::Positive,
        ),
        (
            "Latency",
            "18 ms",
            "-42 ms (da 60 ms)",
            &spark_down,
            TrendDirection::Negative,
        ),
    ];

    rsx! {
        div { class: "max-w-5xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Charts & Data Visualization" }
                Text { dimmed: true, size: TextSize::Sm, "Complete suite of native Rust SVG vector charts for Dioxus 0.7: zero external JavaScript dependencies, reactive rendering, and theme-coordinated glow." }
            }

            FeatureBanner { feature_name: "charts" }

            div { class: "flex flex-wrap items-center gap-1.5 p-1.5 rounded-xl bg-zinc-950/80 border border-white/[0.08] backdrop-blur-md",
                for (tab_id, tab_label) in CHART_TABS.iter().copied() {
                    button {
                        key: "{tab_id}",
                        r#type: "button",
                        class: if selected_chart_tab() == tab_id {
                            "px-3.5 py-1.5 rounded-lg text-xs font-mono transition-all cursor-pointer sd-btn--primary-custom font-semibold shadow-md"
                        } else {
                            "px-3.5 py-1.5 rounded-lg text-xs font-mono transition-all cursor-pointer text-zinc-400 hover:text-white hover:bg-white/[0.04]"
                        },
                        onclick: move |_| selected_chart_tab.set(tab_id),
                        "{tab_label}"
                    }
                }
            }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "w-full p-6 rounded-2xl bg-zinc-950/80 border border-white/[0.08] shadow-inner flex flex-col items-center justify-center min-h-[360px]",
                        match selected_chart_tab() {
                            "area" => rsx! {
                                AreaChart {
                                    data: sample_points.clone(),
                                    series: sample_series.clone(),
                                    curve_type: CurveType::Monotone,
                                    with_gradient: true,
                                    with_dots: true,
                                    height: 320,
                                }
                            },
                            "bar" => rsx! {
                                BarChart {
                                    data: sample_points.clone(),
                                    series: sample_series.clone(),
                                    chart_type: BarChartType::Default,
                                    height: 320,
                                }
                            },
                            "line" => rsx! {
                                LineChart {
                                    data: sample_points.clone(),
                                    series: sample_series.clone(),
                                    curve_type: CurveType::Monotone,
                                    with_dots: true,
                                    height: 320,
                                }
                            },
                            "pie" => rsx! {
                                VariantGrid { class: "grid grid-cols-1 md:grid-cols-2 gap-8 w-full items-center",
                                    div { class: "flex flex-col items-center",
                                        span { class: "text-xs font-mono text-zinc-400 mb-2", "PieChart" }
                                        PieChart { data: sample_pie.clone(), height: 260 }
                                    }
                                    div { class: "flex flex-col items-center",
                                        span { class: "text-xs font-mono text-zinc-400 mb-2", "DonutChart (KPI)" }
                                        DonutChart {
                                            data: sample_pie.clone(),
                                            center_label: Some("100%".to_string()),
                                            center_sublabel: Some("Totale Conversioni".to_string()),
                                            height: 260,
                                        }
                                    }
                                }
                            },
                            "radar" => rsx! {
                                RadarChart { data: sample_radar.clone(), series: radar_series.clone(), height: 320 }
                            },
                            "scatter" => rsx! {
                                ScatterChart { data: sample_scatter.clone(), height: 320 }
                            },
                            "sparkline" => rsx! {
                                div { class: "flex flex-wrap items-center justify-center gap-8 py-8",
                                    for (title, val, delta, data, trend) in sparkline_cards {
                                        div { key: "{title}", class: "flex items-center gap-4 p-4 rounded-xl bg-zinc-900 border border-white/10 shadow-lg",
                                            div { class: "flex flex-col",
                                                span { class: "text-xs font-mono text-zinc-400", "{title}" }
                                                span { class: "text-lg font-bold text-white", "{val}" }
                                                span { class: "text-[11px] font-mono text-emerald-400", "{delta}" }
                                            }
                                            Sparkline { data: data.clone(), trend: trend }
                                        }
                                    }
                                }
                            },
                            "gauge" => rsx! {
                                VariantGrid { class: "grid grid-cols-1 sm:grid-cols-2 gap-8 w-full items-center",
                                    div { class: "flex flex-col items-center",
                                        span { class: "text-xs font-mono text-zinc-400 mb-2", "GaugeChart" }
                                        GaugeChart {
                                            value: 78.5,
                                            label: Some("Storage Usato".to_string()),
                                            sublabel: Some("785 GB / 1000 GB".to_string()),
                                            height: 220,
                                        }
                                    }
                                    div { class: "flex flex-col items-center",
                                        span { class: "text-xs font-mono text-zinc-400 mb-2", "RadialBar (360°)" }
                                        RadialBar {
                                            value: 84.0,
                                            label: Some("Battery".to_string()),
                                            height: 180,
                                        }
                                    }
                                }
                            },
                            _ => rsx! {
                                div { class: "flex flex-col items-center w-full gap-4",
                                    div { class: "flex items-center gap-2 p-1 rounded-lg bg-zinc-900 border border-white/10 self-start",
                                        for (mode, label) in HEATMAP_MODES.iter().copied() {
                                            button {
                                                key: "{mode}",
                                                r#type: "button",
                                                class: if heatmap_mode() == mode {
                                                    "px-3 py-1 text-xs font-medium rounded-md bg-white/[0.08] sd-text-accent-bright border sd-border-accent"
                                                } else {
                                                    "px-3 py-1 text-xs font-medium rounded-md text-zinc-400 hover:text-white"
                                                },
                                                onclick: move |_| heatmap_mode.set(mode),
                                                "{label}"
                                            }
                                        }
                                    }

                                    if heatmap_mode() == "month" {
                                        Heatmap {
                                            data: sample_heatmap.clone(),
                                            x_labels: ["G", "F", "M", "A", "M", "G", "L", "A", "S", "O", "N", "D"].into_iter().map(str::to_string).collect(),
                                            y_labels: ["S1", "S2", "S3", "S4", "S5"].into_iter().map(str::to_string).collect(),
                                            height: 220,
                                        }
                                    } else {
                                        div { class: "w-full overflow-x-auto py-2",
                                            CalendarHeatmap { data: sample_daily_heatmap.clone(), height: 150 }
                                        }
                                    }
                                }
                            },
                        }
                    }
                },
                snippet: "charts_1.rs",
                props: PROPS,
            }
        }
    }
}
