use dioxus::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

/// Interpolation curve type between data points.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CurveType {
    #[default]
    Monotone,
    Linear,
    Step,
}

/// Orientation of a cartesian or bar chart.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ChartOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// Single cartesian data point with axis label and values across multiple series.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct ChartDataPoint {
    pub label: String,
    pub values: BTreeMap<String, Option<f64>>,
}

impl ChartDataPoint {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            values: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn with_value(mut self, key: impl Into<String>, val: f64) -> Self {
        self.values.insert(key.into(), Some(val));
        self
    }

    #[must_use]
    pub fn with_optional_value(mut self, key: impl Into<String>, val: Option<f64>) -> Self {
        self.values.insert(key.into(), val);
        self
    }

    #[must_use]
    pub fn point<I, K>(label: impl Into<String>, items: I) -> Self
    where
        I: IntoIterator<Item = (K, f64)>,
        K: Into<String>,
    {
        let mut p = Self::new(label);
        for (k, v) in items {
            p.values.insert(k.into(), Some(v));
        }
        p
    }

    #[must_use]
    pub fn get(&self, key: &str) -> Option<f64> {
        self.values.get(key).copied().flatten()
    }
}

/// Definizione di una serie di dati all'interno del grafico.
#[derive(Clone, PartialEq, Debug)]
pub struct ChartSeries {
    pub name: String,
    pub label: Option<String>,
    pub color: Option<String>,
    pub dashed: bool,
}

impl ChartSeries {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            label: None,
            color: None,
            dashed: false,
        }
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    #[must_use]
    pub fn with_dashed(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self
    }

    #[must_use]
    pub fn display_label(&self) -> &str {
        self.label.as_deref().unwrap_or(&self.name)
    }
}

/// Default color palette for Shadow chart series.
pub const DEFAULT_CHART_COLORS: &[&str] = &[
    "#a855f7", // Neon violet (ultraviolet primary)
    "#00f0ff", // Cyber cyan
    "#00ff9d", // Emerald matrix
    "#ff1744", // Crimson fire
    "#f59e0b", // Amber glow
    "#3b82f6", // Electric blue
    "#ec4899", // Neon pink
    "#8b5cf6", // Indigo
];

#[must_use]
pub fn get_series_color(index: usize, custom: Option<&str>) -> String {
    if let Some(c) = custom {
        c.to_string()
    } else {
        DEFAULT_CHART_COLORS[index % DEFAULT_CHART_COLORS.len()].to_string()
    }
}

/// Computes the min and max bounds of a series of optional values.
///
/// Keeps the original public signature (`&[ChartSeries]`) for backward
/// compatibility; callers holding `&(usize, &ChartSeries)` pairs (as returned
/// by `filter_active_series`) should map to `&[&ChartSeries]` refs first.
#[must_use]
pub fn compute_min_max(points: &[ChartDataPoint], series: &[ChartSeries]) -> (f64, f64) {
    let mut min_val = 0.0f64;
    let mut max_val = 1.0f64;
    let mut initialized = false;

    for p in points {
        for s in series {
            if let Some(v) = p.get(&s.name) {
                if !initialized {
                    min_val = v;
                    max_val = v;
                    initialized = true;
                } else {
                    if v < min_val {
                        min_val = v;
                    }
                    if v > max_val {
                        max_val = v;
                    }
                }
            }
        }
    }

    if min_val > 0.0 {
        min_val = 0.0;
    }
    if (max_val - min_val).abs() < f64::EPSILON {
        max_val = min_val + 10.0;
    }

    (min_val, max_val)
}

/// Genera il path SVG interpolato per una serie di punti cartesiani (x, y).
#[must_use]
pub fn generate_svg_path(coords: &[(f64, f64)], curve: CurveType) -> String {
    if coords.is_empty() {
        return String::new();
    }
    if coords.len() == 1 {
        return format!("M {:.2} {:.2}", coords[0].0, coords[0].1);
    }

    match curve {
        CurveType::Linear => {
            let mut d = format!("M {:.2} {:.2}", coords[0].0, coords[0].1);
            for pt in &coords[1..] {
                d.push_str(&format!(" L {:.2} {:.2}", pt.0, pt.1));
            }
            d
        }
        CurveType::Step => {
            let mut d = format!("M {:.2} {:.2}", coords[0].0, coords[0].1);
            for pt in &coords[1..] {
                d.push_str(&format!(" H {:.2} V {:.2}", pt.0, pt.1));
            }
            d
        }
        CurveType::Monotone => {
            let mut d = format!("M {:.2} {:.2}", coords[0].0, coords[0].1);
            let n = coords.len();
            if n == 2 {
                d.push_str(&format!(" L {:.2} {:.2}", coords[1].0, coords[1].1));
                return d;
            }

            // Fritsch-Carlson monotone cubic Hermite interpolation to prevent overshoot.
            let mut dx = Vec::with_capacity(n - 1);
            let mut slopes = Vec::with_capacity(n - 1);
            for i in 0..n - 1 {
                let dxi = coords[i + 1].0 - coords[i].0;
                let dyi = coords[i + 1].1 - coords[i].1;
                dx.push(dxi);
                slopes.push(if dxi.abs() > f64::EPSILON {
                    dyi / dxi
                } else {
                    0.0
                });
            }

            let mut tangents = vec![0.0f64; n];
            tangents[0] = slopes[0];
            tangents[n - 1] = slopes[n - 2];
            for i in 1..n - 1 {
                let m0 = slopes[i - 1];
                let m1 = slopes[i];
                if m0 * m1 > 0.0 {
                    tangents[i] = 0.5 * (m0 + m1);
                }
            }

            for i in 0..n - 1 {
                let mi = slopes[i];
                if mi.abs() <= f64::EPSILON {
                    tangents[i] = 0.0;
                    tangents[i + 1] = 0.0;
                } else {
                    let a = tangents[i] / mi;
                    let b = tangents[i + 1] / mi;
                    let s = a * a + b * b;
                    if s > 9.0 {
                        let tau = 3.0 / s.sqrt();
                        tangents[i] = tau * a * mi;
                        tangents[i + 1] = tau * b * mi;
                    }
                }
            }

            for i in 0..n - 1 {
                let p1 = coords[i];
                let p2 = coords[i + 1];
                let dxi = dx[i];
                let cp1x = p1.0 + dxi / 3.0;
                let cp1y = p1.1 + tangents[i] * dxi / 3.0;
                let cp2x = p2.0 - dxi / 3.0;
                let cp2y = p2.1 - tangents[i + 1] * dxi / 3.0;

                d.push_str(&format!(
                    " C {:.2} {:.2}, {:.2} {:.2}, {:.2} {:.2}",
                    cp1x, cp1y, cp2x, cp2y, p2.0, p2.1
                ));
            }
            d
        }
    }
}

/// Genera un path chiuso per il gradiente sottostante (Area).
#[must_use]
pub fn generate_svg_area_path(coords: &[(f64, f64)], baseline_y: f64, curve: CurveType) -> String {
    if coords.is_empty() {
        return String::new();
    }
    let line_path = generate_svg_path(coords, curve);
    let last = coords.last().unwrap();
    let first = coords.first().unwrap();

    format!(
        "{} L {:.2} {:.2} L {:.2} {:.2} Z",
        line_path, last.0, baseline_y, first.0, baseline_y
    )
}

/// Genera un path chiuso per un'area impilata tra due curve (top e bottom).
#[must_use]
pub fn generate_stacked_area_band_path(
    top: &[(f64, f64)],
    bottom: &[(f64, f64)],
    curve: CurveType,
) -> String {
    if top.is_empty() || bottom.is_empty() {
        return String::new();
    }
    let top_path = generate_svg_path(top, curve);
    let rev_bottom: Vec<(f64, f64)> = bottom.iter().rev().copied().collect();
    let bottom_path = generate_svg_path(&rev_bottom, curve);

    let bottom_segment = if let Some(stripped) = bottom_path.strip_prefix('M') {
        format!("L{stripped}")
    } else {
        bottom_path
    };

    format!("{top_path} {bottom_segment} Z")
}

/// Returns a non-zero positive span for axis normalization.
#[must_use]
pub fn safe_range(min: f64, max: f64) -> f64 {
    let diff = max - min;
    if diff.abs() < f64::EPSILON {
        1.0
    } else {
        diff
    }
}

/// Clamps `value` to `[min, max]` and returns `(clamped_value, normalized_fraction)`.
#[must_use]
pub fn clamp_fraction(value: f64, min: f64, max: f64) -> (f64, f64) {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let clamped = value.clamp(lo, hi);
    let fraction = (clamped - lo) / safe_range(lo, hi);
    (clamped, fraction)
}

/// Filters visible chart series while preserving their original palette indices.
#[must_use]
pub fn filter_active_series<'a>(
    series: &'a [ChartSeries],
    hidden: &BTreeSet<String>,
) -> Vec<(usize, &'a ChartSeries)> {
    series
        .iter()
        .enumerate()
        .filter(|(_, s)| !hidden.contains(&s.name))
        .collect()
}

/// Computes `(x, width)` for contiguous gapless hover bands in SVG coordinates.
#[must_use]
pub fn hover_zone_bounds(
    i: usize,
    n: usize,
    pad_left: f64,
    step: f64,
    svg_w: f64,
    centered: bool,
) -> (f64, f64) {
    if n <= 1 {
        return (0.0, svg_w);
    }
    let offset = if centered { 0.5 } else { 0.0 };
    if i == 0 {
        (0.0, pad_left + step * (1.0 - offset))
    } else if i == n - 1 {
        let zx = pad_left + (i as f64 - offset) * step;
        (zx, (svg_w - zx).max(1.0))
    } else {
        (pad_left + (i as f64 - offset) * step, step)
    }
}

/// Shared SVG viewBox and plot padding metrics for cartesian charts.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ChartPlotMetrics {
    pub svg_w: f64,
    pub svg_h: f64,
    pub pad_left: f64,
    pub pad_right: f64,
    pub pad_top: f64,
    pub pad_bottom: f64,
    pub plot_w: f64,
    pub plot_h: f64,
    pub baseline_y: f64,
}

impl ChartPlotMetrics {
    #[must_use]
    pub fn new(
        svg_w: f64,
        svg_h: f64,
        pad_left: f64,
        pad_right: f64,
        pad_top: f64,
        pad_bottom: f64,
    ) -> Self {
        let plot_w = svg_w - pad_left - pad_right;
        let plot_h = svg_h - pad_top - pad_bottom;
        Self {
            svg_w,
            svg_h,
            pad_left,
            pad_right,
            pad_top,
            pad_bottom,
            plot_w,
            plot_h,
            baseline_y: pad_top + plot_h,
        }
    }

    #[must_use]
    pub fn cartesian() -> Self {
        Self::new(600.0, 260.0, 50.0, 20.0, 20.0, 40.0)
    }

    #[must_use]
    pub fn view_box(&self) -> String {
        format!("0 0 {} {}", self.svg_w, self.svg_h)
    }

    #[must_use]
    pub fn x_step(&self, n: usize) -> f64 {
        if n > 1 {
            self.plot_w / (n - 1) as f64
        } else {
            self.plot_w
        }
    }

    #[must_use]
    pub fn point_x(&self, i: usize, x_step: f64) -> f64 {
        self.pad_left + i as f64 * x_step
    }

    #[must_use]
    pub fn value_y(&self, val: f64, min_val: f64, range: f64) -> f64 {
        self.pad_top + self.plot_h - ((val - min_val) / range) * self.plot_h
    }

    #[must_use]
    pub fn grid_config(&self, y_ticks: usize, x_ticks: usize, vertical: bool) -> ChartGridConfig {
        ChartGridConfig {
            x: self.pad_left,
            y: self.pad_top,
            width: self.plot_w,
            height: self.plot_h,
            y_ticks,
            x_ticks,
            horizontal: true,
            vertical,
        }
    }
}

/// Grid configuration passed to [`ChartFrame`].
#[derive(Clone, PartialEq, Debug)]
pub struct ChartGridConfig {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub y_ticks: usize,
    pub x_ticks: usize,
    pub horizontal: bool,
    pub vertical: bool,
}

/// Tooltip payload positioned in SVG percentage coordinates.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct ChartTooltipData {
    pub title: String,
    pub entries: Vec<(String, String, String)>,
    pub x_percent: f64,
    pub y_percent: f64,
    pub align_right: bool,
}

impl ChartTooltipData {
    #[must_use]
    pub fn from_svg(
        title: impl Into<String>,
        entries: Vec<(String, String, String)>,
        cx: f64,
        cy: f64,
        svg_w: f64,
        svg_h: f64,
        right_threshold_pct: f64,
    ) -> Self {
        let x_percent = (cx / svg_w) * 100.0;
        let y_percent = (cy / svg_h) * 100.0;
        Self {
            title: title.into(),
            entries,
            x_percent,
            y_percent,
            align_right: x_percent > right_threshold_pct,
        }
    }

    #[must_use]
    pub fn from_series_point(
        pt: &ChartDataPoint,
        active_series: &[(usize, &ChartSeries)],
        cx: f64,
        cy: f64,
        svg_w: f64,
        svg_h: f64,
    ) -> Self {
        let mut entries = Vec::new();
        for &(orig_idx, s) in active_series {
            if let Some(v) = pt.get(&s.name) {
                let col = get_series_color(orig_idx, s.color.as_deref());
                entries.push((s.display_label().to_string(), format!("{v:.1}"), col));
            }
        }
        Self::from_svg(pt.label.clone(), entries, cx, cy, svg_w, svg_h, 60.0)
    }
}

/// Single SVG axis tick or text label rendered by [`ChartAxisLabels`].
#[derive(Clone, PartialEq, Debug)]
pub struct ChartAxisTick {
    pub x: f64,
    pub y: f64,
    pub text: String,
    pub anchor: &'static str,
    pub baseline: &'static str,
    pub fill: &'static str,
    pub font_size: &'static str,
    pub bold: bool,
    pub hover_index: Option<usize>,
}

impl ChartAxisTick {
    #[must_use]
    pub fn new(x: f64, y: f64, text: impl Into<String>) -> Self {
        Self {
            x,
            y,
            text: text.into(),
            anchor: "middle",
            baseline: "auto",
            fill: "rgba(255, 255, 255, 0.45)",
            font_size: "11",
            bold: false,
            hover_index: None,
        }
    }

    #[must_use]
    pub fn with_anchor(mut self, anchor: &'static str) -> Self {
        self.anchor = anchor;
        self
    }

    #[must_use]
    pub fn with_baseline(mut self, baseline: &'static str) -> Self {
        self.baseline = baseline;
        self
    }

    #[must_use]
    pub fn with_fill(mut self, fill: &'static str) -> Self {
        self.fill = fill;
        self
    }

    #[must_use]
    pub fn with_font_size(mut self, font_size: &'static str) -> Self {
        self.font_size = font_size;
        self
    }

    #[must_use]
    pub fn with_bold(mut self, bold: bool) -> Self {
        self.bold = bold;
        self
    }

    #[must_use]
    pub fn with_hover_index(mut self, idx: usize) -> Self {
        self.hover_index = Some(idx);
        self
    }
}

/// Linear SVG vertical gradient descriptor rendered by [`ChartGradientDefs`].
#[derive(Clone, PartialEq, Debug)]
pub struct ChartGradient {
    pub id: String,
    pub color: String,
    pub top_opacity: &'static str,
    pub bottom_opacity: &'static str,
}

/// Point marker descriptor rendered by [`ChartDotMarkers`].
#[derive(Clone, PartialEq, Debug)]
pub struct ChartDot {
    pub x: f64,
    pub y: f64,
    pub color: String,
    pub index: usize,
}

/// Responsive SVG container for Shadow vector charts.
#[component]
pub fn ChartContainer(
    #[props(default = "0 0 600 300".to_string())] view_box: String,
    #[props(default = 300)] height: u32,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(optional)] container_class: Option<String>,
    #[props(optional)] container_style: Option<String>,
    #[props(default = "xMidYMid meet".to_string())] preserve_aspect_ratio: String,
    #[props(default)] onmousemove: Option<EventHandler<MouseEvent>>,
    #[props(default)] onmouseleave: Option<EventHandler<MouseEvent>>,
    #[props(default)] onpointerleave: Option<EventHandler<PointerEvent>>,
    #[props(optional)] overlay: Option<Element>,
    #[props(default)] children: Element,
) -> Element {
    let root_class =
        container_class.unwrap_or_else(|| format!("sd-chart w-full relative select-none {class}"));
    let root_style = container_style.unwrap_or_else(|| format!("min-height: {height}px; {style}"));
    rsx! {
        div {
            class: "{root_class}",
            style: "{root_style}",
            onmousemove: move |evt| {
                if let Some(handler) = &onmousemove {
                    handler.call(evt);
                }
            },
            onmouseleave: move |evt| {
                if let Some(handler) = &onmouseleave {
                    handler.call(evt);
                }
            },
            onpointerleave: move |evt| {
                if let Some(handler) = &onpointerleave {
                    handler.call(evt);
                }
            },
            svg {
                class: "sd-chart__svg w-full h-full overflow-visible",
                view_box: "{view_box}",
                preserve_aspect_ratio: "{preserve_aspect_ratio}",
                onmouseleave: move |evt| {
                    if let Some(handler) = &onmouseleave {
                        handler.call(evt);
                    }
                },
                onpointerleave: move |evt| {
                    if let Some(handler) = &onpointerleave {
                        handler.call(evt);
                    }
                },
                {children}
            }
            if let Some(ov) = overlay {
                {ov}
            }
        }
    }
}

/// Shared outer shell uniting container/viewBox, hover reset, gridlines, tooltip overlay, and legend bar.
#[component]
pub fn ChartFrame(
    #[props(default = "0 0 600 260".to_string())] view_box: String,
    #[props(default = 300)] height: u32,
    #[props(default = "xMidYMid meet".to_string())] preserve_aspect_ratio: String,
    #[props(default)] class: String,
    #[props(default = "w-full flex flex-col".to_string())] outer_class: String,
    #[props(default)] inner_class: String,
    #[props(default)] inner_style: String,
    #[props(optional)] svg_width: Option<f64>,
    #[props(optional)] svg_height: Option<f64>,
    #[props(optional)] on_clear_hover: Option<EventHandler<()>>,
    #[props(optional)] grid: Option<ChartGridConfig>,
    #[props(optional)] tooltip: Option<ChartTooltipData>,
    #[props(optional)] legend_series: Option<Vec<ChartSeries>>,
    #[props(optional)] hidden_series: Option<Signal<BTreeSet<String>>>,
    #[props(optional)] hovered_legend_index: Option<Signal<Option<usize>>>,
    #[props(default = true)] legend_interactive_toggle: bool,
    #[props(default)] legend_class: String,
    #[props(default)] children: Element,
) -> Element {
    rsx! {
        div { class: "{outer_class} {class}",
            ChartContainer {
                view_box: view_box,
                height: height,
                class: inner_class,
                style: inner_style,
                preserve_aspect_ratio: preserve_aspect_ratio,
                onmouseleave: move |_| {
                    if let Some(clear) = &on_clear_hover {
                        clear.call(());
                    }
                },
                onpointerleave: move |_| {
                    if let Some(clear) = &on_clear_hover {
                        clear.call(());
                    }
                },
                overlay: tooltip.map(|tip| {
                    rsx! {
                        ChartTooltip {
                            title: tip.title,
                            entries: tip.entries,
                            x_percent: tip.x_percent,
                            y_percent: tip.y_percent,
                            align_right: tip.align_right,
                            visible: true,
                        }
                    }
                }),
                if let (Some(sw), Some(sh), Some(clear)) = (svg_width, svg_height, on_clear_hover) {
                    rect {
                        x: "0",
                        y: "0",
                        width: "{sw}",
                        height: "{sh}",
                        fill: "rgba(0, 0, 0, 0.001)",
                        style: "pointer-events: all;",
                        onmouseenter: move |_| clear.call(()),
                    }
                }
                if let Some(g) = grid {
                    ChartGrid {
                        x: g.x,
                        y: g.y,
                        width: g.width,
                        height: g.height,
                        y_ticks: g.y_ticks,
                        horizontal: g.horizontal,
                        vertical: g.vertical,
                        x_ticks: g.x_ticks,
                    }
                }
                {children}
            }

            if let Some(series) = legend_series {
                ChartLegend {
                    series: series,
                    hidden_series: hidden_series,
                    hovered_index: hovered_legend_index,
                    interactive_toggle: legend_interactive_toggle,
                    class: legend_class,
                }
            }
        }
    }
}

/// Cartesian grid with low-opacity guidelines.
#[component]
pub fn ChartGrid(
    #[props(default)] x: f64,
    #[props(default)] y: f64,
    #[props(default = 530.0)] width: f64,
    #[props(default = 200.0)] height: f64,
    #[props(default = 4)] y_ticks: usize,
    #[props(default = true)] horizontal: bool,
    #[props(default = false)] vertical: bool,
    #[props(default = 5)] x_ticks: usize,
) -> Element {
    rsx! {
        g { class: "sd-chart__grid",
            if horizontal {
                for i in 0..=y_ticks.max(1) {
                    {
                        let line_y = y + (height / y_ticks.max(1) as f64) * i as f64;
                        rsx! {
                            line {
                                key: "h-{i}",
                                x1: "{x}",
                                y1: "{line_y}",
                                x2: "{x + width}",
                                y2: "{line_y}",
                                stroke: "rgba(255, 255, 255, 0.08)",
                                stroke_width: "1",
                                stroke_dasharray: "3 3",
                            }
                        }
                    }
                }
            }
            if vertical {
                for i in 0..=x_ticks.max(1) {
                    {
                        let line_x = x + (width / x_ticks.max(1) as f64) * i as f64;
                        rsx! {
                            line {
                                key: "v-{i}",
                                x1: "{line_x}",
                                y1: "{y}",
                                x2: "{line_x}",
                                y2: "{y + height}",
                                stroke: "rgba(255, 255, 255, 0.08)",
                                stroke_width: "1",
                                stroke_dasharray: "3 3",
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Polar concentric polygon and radial axis gridlines for radar charts.
#[component]
pub fn ChartPolarGrid(
    #[props(default)] center_x: f64,
    #[props(default)] center_y: f64,
    #[props(default)] polygons: Vec<String>,
    #[props(default)] axes: Vec<(f64, f64)>,
) -> Element {
    rsx! {
        g { class: "sd-chart__grid",
            for (lvl_idx, poly_pts) in polygons.into_iter().enumerate() {
                polygon {
                    key: "grid-poly-{lvl_idx}",
                    points: "{poly_pts}",
                    fill: "none",
                    stroke: "rgba(255, 255, 255, 0.08)",
                    stroke_width: "1",
                    pointer_events: "none",
                }
            }
            for (i, (px, py)) in axes.into_iter().enumerate() {
                line {
                    key: "axis-line-{i}",
                    x1: "{center_x}",
                    y1: "{center_y}",
                    x2: "{px}",
                    y2: "{py}",
                    stroke: "rgba(255, 255, 255, 0.10)",
                    stroke_width: "1",
                    pointer_events: "none",
                }
            }
        }
    }
}

/// Shared SVG `<text>` axis ticks and labels renderer.
#[component]
pub fn ChartAxisLabels(
    #[props(default)] ticks: Vec<ChartAxisTick>,
    #[props(optional)] on_hover: Option<Signal<Option<usize>>>,
) -> Element {
    rsx! {
        for (i, tick) in ticks.into_iter().enumerate() {
            {
                let interactive = on_hover.is_some() && tick.hover_index.is_some();
                let hover_idx = tick.hover_index;
                rsx! {
                    text {
                        key: "tick-{i}",
                        x: "{tick.x}",
                        y: "{tick.y}",
                        text_anchor: "{tick.anchor}",
                        dominant_baseline: "{tick.baseline}",
                        fill: "{tick.fill}",
                        font_size: "{tick.font_size}",
                        font_family: "monospace",
                        font_weight: if tick.bold { "bold" } else { "normal" },
                        pointer_events: if interactive { "all" } else { "none" },
                        class: if interactive { "cursor-pointer transition-colors" } else { "" },
                        onmouseenter: move |_| {
                            if let (Some(mut sig), Some(idx)) = (on_hover, hover_idx) {
                                sig.set(Some(idx));
                            }
                        },
                        onmouseleave: move |_| {
                            if interactive {
                                if let Some(mut sig) = on_hover {
                                    sig.set(None);
                                }
                            }
                        },
                        onpointerleave: move |_| {
                            if interactive {
                                if let Some(mut sig) = on_hover {
                                    sig.set(None);
                                }
                            }
                        },
                        "{tick.text}"
                    }
                }
            }
        }
    }
}

/// Shared SVG `<defs><linearGradient>` renderer for area and sparkline fills.
#[component]
pub fn ChartGradientDefs(#[props(default)] gradients: Vec<ChartGradient>) -> Element {
    rsx! {
        defs {
            for grad in gradients {
                linearGradient {
                    key: "{grad.id}",
                    id: "{grad.id}",
                    x1: "0",
                    y1: "0",
                    x2: "0",
                    y2: "1",
                    stop {
                        offset: "0%",
                        stop_color: "{grad.color}",
                        stop_opacity: "{grad.top_opacity}",
                    }
                    stop {
                        offset: "100%",
                        stop_color: "{grad.color}",
                        stop_opacity: "{grad.bottom_opacity}",
                    }
                }
            }
        }
    }
}

/// Shared data-point marker circles with optional hit-target circles.
#[component]
pub fn ChartDotMarkers(
    #[props(default)] dots: Vec<ChartDot>,
    #[props(default)] hovered_index: Option<usize>,
    #[props(optional)] hit_signal: Option<Signal<Option<usize>>>,
) -> Element {
    rsx! {
        for (i, dot) in dots.into_iter().enumerate() {
            {
                let is_h = hovered_index == Some(dot.index);
                let dot_r = if is_h { "5.5" } else { "3.5" };
                let stroke = if is_h { "#ffffff" } else { dot.color.as_str() };
                let stroke_w = if is_h { "2.5" } else { "2" };
                let pt_idx = dot.index;
                rsx! {
                    circle {
                        key: "dot-{i}",
                        cx: "{dot.x}",
                        cy: "{dot.y}",
                        r: "{dot_r}",
                        fill: "#09090b",
                        stroke: "{stroke}",
                        stroke_width: "{stroke_w}",
                        class: "transition-all duration-150",
                        pointer_events: "none",
                    }
                    if let Some(mut sig) = hit_signal {
                        circle {
                            key: "dot-hit-{i}",
                            cx: "{dot.x}",
                            cy: "{dot.y}",
                            r: "12",
                            fill: "transparent",
                            style: "cursor: pointer;",
                            onmouseenter: move |_| sig.set(Some(pt_idx)),
                        }
                    }
                }
            }
        }
    }
}

/// Shared vertical hover cursor line and gapless SVG hover zones.
#[component]
pub fn ChartHoverZones(
    #[props(default)] count: usize,
    #[props(default)] pad_left: f64,
    #[props(default)] step: f64,
    #[props(default)] svg_w: f64,
    #[props(default)] svg_h: f64,
    #[props(default = true)] centered: bool,
    #[props(optional)] cursor_x: Option<f64>,
    #[props(default)] cursor_top: f64,
    #[props(default)] cursor_bottom: f64,
    hover_index: Signal<Option<usize>>,
) -> Element {
    rsx! {
        if let Some(cx) = cursor_x {
            line {
                x1: "{cx}",
                y1: "{cursor_top}",
                x2: "{cx}",
                y2: "{cursor_bottom}",
                stroke: "rgba(255, 255, 255, 0.25)",
                stroke_width: "1.5",
                stroke_dasharray: "3 3",
                pointer_events: "none",
            }
        }
        for i in 0..count {
            {
                let (zone_x, zone_w) = hover_zone_bounds(i, count, pad_left, step, svg_w, centered);
                rsx! {
                    rect {
                        key: "hover-zone-{i}",
                        x: "{zone_x}",
                        y: "0",
                        width: "{zone_w}",
                        height: "{svg_h}",
                        fill: "rgba(0, 0, 0, 0.001)",
                        style: "pointer-events: all;",
                        class: "cursor-pointer",
                        onmouseenter: move |_| hover_index.set(Some(i)),
                        onmouseleave: move |_| hover_index.set(None),
                        onpointerleave: move |_| hover_index.set(None),
                    }
                }
            }
        }
    }
}

/// Interactive legend with series visibility toggles or hover highlighting.
#[component]
pub fn ChartLegend(
    #[props(default)] series: Vec<ChartSeries>,
    #[props(optional)] hidden_series: Option<Signal<BTreeSet<String>>>,
    #[props(optional)] hovered_index: Option<Signal<Option<usize>>>,
    #[props(default = true)] interactive_toggle: bool,
    #[props(default)] class: String,
) -> Element {
    let mut hidden_series = shadow_hooks::util::use_controllable_signal(hidden_series, BTreeSet::new); // issue #314: util moved to shadow-hooks (issue #81)
    rsx! {
        div { class: "sd-chart__legend flex flex-wrap items-center justify-center gap-4 mt-3 text-xs font-mono {class}",
            for (idx, s) in series.into_iter().enumerate() {
                {
                    let name = s.name.clone();
                    let color = get_series_color(idx, s.color.as_deref());
                    let is_hidden = interactive_toggle && hidden_series().contains(&name);
                    let is_hovered = hovered_index.is_some_and(|h| h() == Some(idx));
                    let display = s.display_label().to_string();
                    let state_class = if !interactive_toggle {
                        if is_hovered {
                            "opacity-100 font-bold border-white/20 bg-white/[0.06] text-white"
                        } else {
                            "opacity-70 border-transparent text-zinc-300"
                        }
                    } else if is_hidden {
                        "opacity-40 border-transparent text-zinc-500"
                    } else {
                        "opacity-100 border-white/[0.06] bg-white/[0.02] text-zinc-200 hover:border-white/[0.12]"
                    };

                    rsx! {
                        button {
                            key: "{idx}-{name}",
                            r#type: "button",
                            class: "flex items-center gap-2 px-2.5 py-1 rounded-md transition-all cursor-pointer border {state_class}",
                            onclick: {
                                let n = name.clone();
                                move |_| {
                                    if !interactive_toggle {
                                        return;
                                    }
                                    let mut set = hidden_series();
                                    if set.contains(&n) {
                                        set.remove(&n);
                                    } else {
                                        set.insert(n.clone());
                                    }
                                    hidden_series.set(set);
                                }
                            },
                            onmouseenter: move |_| {
                                if let Some(mut h) = hovered_index {
                                    h.set(Some(idx));
                                }
                            },
                            onmouseleave: move |_| {
                                if let Some(mut h) = hovered_index {
                                    h.set(None);
                                }
                            },
                            span {
                                class: "w-2.5 h-2.5 rounded-full shrink-0 shadow-sm",
                                style: "background-color: {color}; box-shadow: 0 0 6px {color}66;",
                            }
                            span { "{display}" }
                        }
                    }
                }
            }
        }
    }
}

/// Chart tooltip popover displaying coordinates and values aligned to the mouse position.
#[component]
pub fn ChartTooltip(
    #[props(default)] title: String,
    #[props(default)] entries: Vec<(String, String, String)>,
    #[props(default = 0.0)] x: f64,
    #[props(default = 0.0)] y: f64,
    #[props(default = 0.0)] x_percent: f64,
    #[props(default = 0.0)] y_percent: f64,
    #[props(default)] align_right: bool,
    #[props(default = true)] visible: bool,
    #[props(default)] compact: bool,
) -> Element {
    if !visible || (compact && title.is_empty()) || (!compact && entries.is_empty()) {
        return rsx! {};
    }

    let pos_style = if x_percent > 0.0 || y_percent > 0.0 {
        let xp = x_percent.clamp(0.0, 100.0);
        let yp = y_percent.clamp(0.0, 100.0);
        format!("left: {xp:.2}%; top: {yp:.2}%;")
    } else {
        let px = if compact { x } else { x.clamp(16.0, 584.0) };
        format!("left: {px}px; top: {y}px;")
    };

    let offset_px = if compact { 8 } else { 14 };
    let transform = if align_right {
        format!("transform: translate(-100%, -50%); margin-left: -{offset_px}px;")
    } else {
        format!("transform: translateY(-50%); margin-left: {offset_px}px;")
    };

    if compact {
        return rsx! {
            div {
                class: "sd-chart__tooltip pointer-events-none absolute z-[1000] px-2 py-0.5 rounded-md bg-zinc-950/95 border border-white/20 text-[11px] font-mono font-bold text-white shadow-xl backdrop-blur-md whitespace-nowrap",
                style: "{pos_style} {transform} pointer-events: none !important;",
                "{title}"
            }
        };
    }

    rsx! {
        div {
            class: "sd-chart__tooltip pointer-events-none absolute z-[1000] px-3.5 py-2.5 rounded-lg bg-zinc-950/95 border border-white/15 shadow-2xl backdrop-blur-md text-xs font-mono transition-all duration-75 whitespace-nowrap min-w-max",
            style: "{pos_style} {transform} pointer-events: none !important;",
            div { class: "font-semibold text-zinc-100 mb-1.5 pb-1 border-b border-white/[0.08] whitespace-nowrap",
                "{title}"
            }
            div { class: "flex flex-col gap-1.5",
                for (lbl, val, col) in entries {
                    div { key: "{lbl}", class: "flex items-center justify-between gap-5 min-w-[130px] whitespace-nowrap",
                        div { class: "flex items-center gap-2 whitespace-nowrap",
                            span {
                                class: "w-2 h-2 rounded-full shrink-0 shadow-sm",
                                style: "background-color: {col};",
                            }
                            span { class: "text-zinc-400 whitespace-nowrap", "{lbl}:" }
                        }
                        span { class: "font-bold text-zinc-100 whitespace-nowrap", "{val}" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_builder() {
        let pt = ChartDataPoint::point("Gen", [("rev", 100.0), ("exp", 80.0)]);
        assert_eq!(pt.label, "Gen");
        assert_eq!(pt.get("rev"), Some(100.0));
        assert_eq!(pt.get("exp"), Some(80.0));
        assert_eq!(pt.get("missing"), None);
    }

    #[test]
    fn test_generate_svg_path_linear() {
        let coords = vec![(0.0, 100.0), (50.0, 50.0), (100.0, 0.0)];
        let path = generate_svg_path(&coords, CurveType::Linear);
        assert_eq!(path, "M 0.00 100.00 L 50.00 50.00 L 100.00 0.00");
    }

    #[test]
    fn test_generate_svg_area_path() {
        let coords = vec![(0.0, 100.0), (100.0, 50.0)];
        let area = generate_svg_area_path(&coords, 200.0, CurveType::Linear);
        assert_eq!(
            area,
            "M 0.00 100.00 L 100.00 50.00 L 100.00 200.00 L 0.00 200.00 Z"
        );
    }

    // ---------------------------------------------------------------------
    // Regression tests for the chart scale/interpolation fixes of #104 (PR
    // #270), requested in issue #300.
    // ---------------------------------------------------------------------

    /// Parses the cubic-segment control numbers out of a monotone path:
    /// skips the leading `M x y` pair, then groups the remaining tokens in
    /// sixes matching `C cp1x cp1y, cp2x cp2y, x y`.
    fn parse_c_segments(path: &str) -> Vec<[f64; 6]> {
        // Single pass instead of consecutive `str::replace` calls: both
        // separators map to the same replacement (" "), which contains no
        // further targets, so one char mapping is exactly equivalent.
        let cleaned: String = path
            .chars()
            .map(|c| if c == 'C' || c == ',' { ' ' } else { c })
            .collect();
        let nums: Vec<f64> = cleaned
            .split_whitespace()
            .filter_map(|t| t.parse::<f64>().ok())
            .collect();
        assert!(nums.len() >= 2, "path must start with M x y: {path}");
        // `array_chunks` yields the same full sixes and drops any trailing
        // partial group exactly like `chunks_exact(6)` did, but without the
        // constant-size-chunks + fallible `try_into` round trip.
        nums[2..]
            .array_chunks::<6>()
            .map(|c| *c)
            .collect::<Vec<[f64; 6]>>()
    }

    /// Asserts every cubic control point of a monotone path stays within the
    /// y-bounds of its own segment (no overshoot past the data points).
    fn assert_monotone_no_overshoot(coords: &[(f64, f64)], path: &str) {
        let segs = parse_c_segments(path);
        assert_eq!(segs.len(), coords.len() - 1);
        // Output is formatted with two decimals; allow half a rounding step.
        let tol = 0.01;
        for (seg, win) in segs.iter().zip(coords.windows(2)) {
            let lo = win[0].1.min(win[1].1);
            let hi = win[0].1.max(win[1].1);
            // Control-point y values sit at indices 1 and 3 of the sextuple.
            for cy in [seg[1], seg[3]] {
                assert!(
                    cy >= lo - tol && cy <= hi + tol,
                    "overshoot: control y {cy} outside [{lo}, {hi}] in {path}"
                );
            }
        }
    }

    #[test]
    fn test_clamp_fraction_normal_range() {
        assert_eq!(clamp_fraction(5.0, 0.0, 10.0), (5.0, 0.5));
        // Below min and above max clamp to the bounds with fractions in [0, 1].
        assert_eq!(clamp_fraction(-3.0, 0.0, 10.0), (0.0, 0.0));
        assert_eq!(clamp_fraction(12.0, 0.0, 10.0), (10.0, 1.0));
    }

    // Regression for #104: inverted bounds (min > max) must still return a
    // forward fraction in [0, 1]; reversed ranges agree with the normal ones.
    #[test]
    fn test_clamp_fraction_inverted_bounds_match_forward() {
        for v in [-5.0, -0.5, 0.0, 2.5, 7.0, 15.0] {
            let (c_fwd, f_fwd) = clamp_fraction(v, 0.0, 10.0);
            let (c_rev, f_rev) = clamp_fraction(v, 10.0, 0.0);
            assert_eq!(c_fwd, c_rev);
            assert_eq!(f_fwd, f_rev);
            assert!(
                (0.0..=1.0).contains(&f_fwd),
                "fraction {f_fwd} out of [0, 1] for value {v}"
            );
        }
    }

    #[test]
    fn test_clamp_fraction_degenerate_range() {
        // min == max: safe_range keeps the denominator non-zero.
        let (c, f) = clamp_fraction(3.0, 2.0, 2.0);
        assert_eq!(c, 2.0);
        assert_eq!(f, 0.0);
    }

    #[test]
    fn test_compute_min_max_guards() {
        let series = vec![ChartSeries::new("s")];
        // Empty input keeps the safe defaults.
        assert_eq!(compute_min_max(&[], &series), (0.0, 1.0));
        // All-positive data anchors min at zero.
        let pos = vec![
            ChartDataPoint::new("a").with_value("s", 5.0),
            ChartDataPoint::new("b").with_value("s", 8.0),
        ];
        assert_eq!(compute_min_max(&pos, &series), (0.0, 8.0));
        // Degenerate span is widened so callers never divide by zero.
        let flat = vec![ChartDataPoint::new("a").with_value("s", 0.0)];
        assert_eq!(compute_min_max(&flat, &series), (0.0, 10.0));
    }

    // Regression for #104: with two points Monotone must degrade to a plain
    // straight line — identical output to Linear, no cubic segments.
    #[test]
    fn test_monotone_two_points_is_straight_line() {
        let coords = vec![(0.0, 0.0), (100.0, 50.0)];
        let mono = generate_svg_path(&coords, CurveType::Monotone);
        let lin = generate_svg_path(&coords, CurveType::Linear);
        assert_eq!(mono, "M 0.00 0.00 L 100.00 50.00");
        assert_eq!(mono, lin);
        assert!(!mono.contains('C'));
    }

    // Regression for #104: Fritsch-Carlson limiting keeps the monotone cubic
    // inside each segment's y-bounds even with extreme slope changes.
    #[test]
    fn test_monotone_no_overshoot_with_slope_jumps() {
        let coords = vec![(0.0, 0.0), (10.0, 90.0), (20.0, 90.4)];
        let path = generate_svg_path(&coords, CurveType::Monotone);
        assert_monotone_no_overshoot(&coords, &path);
    }

    #[test]
    fn test_monotone_no_overshoot_zigzag() {
        let coords = vec![(0.0, 0.0), (30.0, 60.0), (60.0, 30.0), (90.0, 80.0)];
        let path = generate_svg_path(&coords, CurveType::Monotone);
        assert_monotone_no_overshoot(&coords, &path);
    }

    // Regression for #104: at a local extremum (sign change of the secant
    // slope) the tangent is flat — the adjacent control points sit level with
    // the extremum itself.
    #[test]
    fn test_monotone_flat_tangent_at_local_extremum() {
        let coords = vec![(0.0, 0.0), (30.0, 60.0), (60.0, 30.0), (90.0, 80.0)];
        let path = generate_svg_path(&coords, CurveType::Monotone);
        let segs = parse_c_segments(&path);
        assert_eq!(segs.len(), 3);
        // Local max at point index 1 (y = 60): segment 0's second control
        // point and segment 1's first control point must be level with it.
        let tol = 0.01;
        assert!(
            (segs[0][3] - 60.0).abs() < tol,
            "seg0 cp2y = {}",
            segs[0][3]
        );
        assert!(
            (segs[1][1] - 60.0).abs() < tol,
            "seg1 cp1y = {}",
            segs[1][1]
        );
    }
}
