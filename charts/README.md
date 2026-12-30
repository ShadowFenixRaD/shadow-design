# shadow-charts

Native SVG data-visualization chart suite for Dioxus 0.7: stacked/smooth area
charts, grouped/stacked bar charts, multi-series line charts with curves and
point markers, pie/donut charts with interactive slices, radar/spider charts,
scatter/bubble plots, inline sparklines, radial gauges, and matrix heatmaps —
all rendered as reactive native SVG with zero external JavaScript. Extracted
from the `shadow-design` facade into its own crate (issue #314). See the
[workspace overview](https://source.shadowfenix.net/development/shadow-design)
for the full set map.

## Install

Directly, opting in per chart type (the crate defaults to OFF):

```sh
cargo add shadow-charts --features chart_sparkline
```

Or through the `shadow-design` facade with the historical feature names — the
facade forwards one-to-one onto this crate and re-exports the suite at
`shadow_design::chart::*`. Chart features are deliberately **not** part of the
facade's `default`/`all`:

```toml
[dependencies]
shadow-design = { version = "1", features = ["charts"] }        # umbrella, or:
# shadow-design = { version = "1", features = ["chart_line"] }  # single chart type
```

## Quick start

```rust
use dioxus::prelude::*;
use shadow_charts::{Sparkline, STYLES};

#[component]
fn Telemetry() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: STYLES }
        Sparkline { data: vec![3.0, 5.0, 2.0, 8.0, 6.0, 9.0] }
    }
}
```

Load this asset next to the host app's stylesheet when rendering charts;
facade consumers reach the same constant via `shadow_design::CHART_STYLES`.

## Feature matrix

Feature names mirror the facade's historical in-crate names. Dependency
direction follows policy #313/#314: main facade → this crate only; this crate
never depends on `shadow-design`.

| Feature | Pulls |
| :--- | :--- |
| *(default)* | nothing — no chart implementation compiles |
| `chart_core` | the crate without any chart implementation (infrastructure only) |
| `chart_primitives` | implies `chart_core`; shared axes, tooltips, legends, path generators (`ChartContainer`, `ChartFrame`, …) |
| `chart_area` / `chart_bar` / `chart_line` / `chart_pie` / `chart_radar` / `chart_scatter` / `chart_sparkline` / `chart_gauge` / `chart_heatmap` | each implies `chart_primitives` and enables exactly one chart module |
| `charts` | umbrella: `chart_primitives` + all nine chart modules |

Facade composition: each facade `chart_*` feature forwards to the matching
`shadow-charts/chart_*`; the facade `serde` feature does not touch this crate.

## Theming

Component styles moved with the crate into `scss/main.scss` (exposed as
`STYLES`) and stay inside the `sd-components` cascade layer. They consume only
the shared `--sd-*` design tokens; unlike `shadow-canvas`, chart styles rely on
the host page providing those tokens (no per-declaration fallbacks), so render
charts inside a `shadow-design` app with its stylesheet loaded for full theming
consistency.

## API overview

- Chart components: `AreaChart`, `BarChart`, `LineChart`, `PieChart`,
  `DonutChart`, `RadarChart`, `ScatterChart`, `Sparkline`, `GaugeChart`,
  `RadialBar`, `Heatmap`, `CalendarHeatmap`.
- Shared primitives (behind `chart_primitives`): `ChartContainer`,
  `ChartFrame`, `ChartSeries`, `ChartDataPoint`, tooltip/grid/legend config,
  and path generators (`generate_svg_path`, `compute_min_max`, …).
- Localized strings are read via `shadow_a11y::locale::use_locale`; the shared
  controllable-signal helper comes from `shadow_hooks::util`.

## Relationship to siblings

- **Depends on:** `dioxus`, `shadow-a11y`, `shadow-hooks` — foundation crates
  only; never the facade.
- **Depended on by:** the `shadow-design` facade (optional dependency behind
  the forwarding `chart*` features) and the showcase app.

## License

Dual-licensed under `MIT OR Apache-2.0`.

Repository: <https://source.shadowfenix.net/development/shadow-design>
