# shadow-canvas

Canvas core for the Shadow Design graph stack: pure viewport transforms, hit
testing, and orthogonal routing logic, plus Dioxus components — a pan/zoom
`Canvas`, `Port` endpoints, styled arc/cable connectors, edge labels, Unfold
node cards (function, struct, enum, impl, call, match, closure), destructuring
blocks, the opaque-node fallback, and a non-blocking diagnostics overlay. It is
an *integration* crate: optional by design, never part of the facade's
`default`/`all`. See the [workspace overview](https://source.shadowfenix.net/development/shadow-design)
for the full set map.

## Install

Directly:

```sh
cargo add shadow-canvas
```

Or through the `shadow-design` facade with the manual opt-in `canvas` feature —
deliberately **not** part of `default`/`all`, so zero-config builds compile no
canvas code and the crate does not appear in the dependency tree:

```toml
[dependencies]
shadow-design = { version = "1", features = ["canvas"] }
```

The facade re-exports the crate prelude at `shadow_design::canvas::*`.

### Features of this crate

| Feature | Effect | Composition with the facade |
| :--- | :--- | :--- |
| *(default)* | No optional dependencies. | — |
| `serde` | Derives `Serialize`/`Deserialize` on the geometry/topology structs (`Arc`, cables, call topology, …). | Not forwarded by the facade's `serde`; enabled transitively via `shadow-graph/serde`. |

## Quick start

```rust
use dioxus::prelude::*;
use shadow_canvas::{canvas::{Canvas, CanvasNode}, hit::Rect, STYLES};

#[component]
fn Board() -> Element {
    let nodes = vec![CanvasNode {
        id: "n1".into(),
        rect: Rect { x: 40.0, y: 40.0, w: 220.0, h: 90.0 },
        z: 0,
    }];

    rsx! {
        document::Link { rel: "stylesheet", href: STYLES }
        Canvas { nodes }
    }
}
```

All `Canvas` props (`viewport`, `on_viewport`, `min_scale`, `max_scale`,
`on_node_move`, `on_node_context_menu`, …) are optional; the zero-config form
above gives a working pan/zoom surface.

## Feature matrix

| Feature | Pulls | Dependency direction (policy #313) |
| :--- | :--- | :--- |
| *(default)* | nothing beyond `dioxus` | leaf of the graph stack: depends on no other set crate |
| `serde` | optional `serde` derives | same edge, derive-only |

This crate never depends on `shadow-design`, `shadow-graph`, or any foundation
crate; it is a dependency *target* (of `shadow-graph`, and optionally of the
facade behind `canvas`/`graph`).

## Theming

Component styles ship with the crate as `shadow_canvas::STYLES` (a compiled
SCSS Dioxus asset) and live in the `sd-components` cascade layer. The SCSS
consumes only shared `--sd-*` tokens **with per-declaration fallbacks** (e.g.
`var(--sd-border-default, <fallback>)`), so the canvas themes correctly both
standalone and inside a `shadow-design` app whose `ThemeProvider` emits the
tokens. No raw z-index values; paint order is applied via DOM order.

## API overview

- Pure logic (no Dioxus required, headless-testable): `viewport`, `hit`,
  `routing`, `selection`, `a11y`, `minimap`, and the pure parts of `port`,
  `arc`, `cable`.
- Components: `Canvas`/`CanvasNode`, `Port`, `ArcView`, `CableView`,
  `EdgeLabelView`, node cards (`node`, `struct_card`, `enum_card`, `impl_card`,
  `call`, `closure`, `match_card`, `destructuring`, `opaque`),
  diagnostics overlay.
- `shadow_canvas::prelude` — the curated set re-exported by the facade.

## Relationship to siblings

- **Depends on:** nothing inside the set (bottom of the graph stack).
- **Depended on by:** `shadow-graph` (mandatory edge) and the `shadow-design`
  facade behind the opt-in `canvas` feature; the future `shadow-board` crate
  will sit above both.

## License

Dual-licensed under `MIT OR Apache-2.0`.

Repository: <https://source.shadowfenix.net/development/shadow-design>
