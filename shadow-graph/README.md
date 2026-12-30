# shadow-graph

Pure graph model and deterministic layered layout for the Shadow Design graph
stack. It models Unfold-shaped graphs (nodes, ports, typed edges), lays them
out deterministically (Sugiyama-lite), and projects the result onto
`shadow-canvas` render inputs. Like `shadow-canvas` it is an *integration*
crate: optional by design, never part of the facade's `default`/`all`. See the
[workspace overview](https://source.shadowfenix.net/development/shadow-design)
for the full set map.

The crate sits in the middle of the fixed layering (decision D14):

```text
shadow-canvas  ->  shadow-graph  ->  future shadow-board
```

## Install

Directly:

```sh
cargo add shadow-graph
```

Or through the `shadow-design` facade with the manual opt-in `graph` feature —
deliberately **not** part of `default`/`all`. The `graph` feature forwards the
`canvas` feature, so enabling `graph` alone delivers the working graph+canvas
stack with exactly one `shadow-canvas` dependency edge:

```toml
[dependencies]
shadow-design = { version = "1", features = ["graph"] }
```

The facade re-exports the crate prelude at `shadow_design::graph::*`.

### Features of this crate

| Feature | Effect | Composition with the facade |
| :--- | :--- | :--- |
| *(default)* | No optional dependencies. | — |
| `serde` | Serializes the model structs; also forwards `shadow-canvas/serde`. | Enabled transitively (the facade does not forward into this crate directly). |

## Quick start

The model, layout, and bridge modules are pure logic — usable headlessly:

```rust
use shadow_graph::{
    edge::EdgeStyle,
    layout::layout,
    model::{Graph, NodeKind},
    PortKind, PortSide,
};

let mut graph = Graph::new();
let main = graph.add_node(NodeKind::Function, "main");
let config = graph.add_node(NodeKind::Struct, "Config");

let out = graph.add_port(main, PortSide::Right, "out", PortKind::Connection);
let inp = graph.add_port(config, PortSide::Left, "in", PortKind::Connection);
if let (Some(out), Some(inp)) = (out, inp) {
    let _edge = graph.add_edge(out, inp, EdgeStyle::Value);
}

// Deterministic: the same input graph always produces identical coordinates.
layout(&mut graph);
```

To render, project the laid-out graph through `canvas_bridge` onto
`shadow-canvas` inputs (see `project_view` and the prelude).

## Feature matrix

| Feature | Pulls | Dependency direction (policy #313) |
| :--- | :--- | :--- |
| *(default)* | `dioxus` only | depends on `shadow-canvas` — never the reverse |
| `serde` | optional `serde` derives + forwards `shadow-canvas/serde` | same single edge, derive-only |

The dependency direction is strict: `shadow-graph` depends on `shadow-canvas`
only, never the reverse, and never on the facade or foundation crates.

## Theming

This crate ships no styles of its own. Its only Dioxus component
(`ProjectViewPanel`) renders through `shadow-canvas` components, so it inherits
their `--sd-*` token contract; load `shadow_canvas::STYLES` when rendering for
visuals. The model and layout layers are style-free by design.

## API overview

- **Determinism contract**: node/port/edge ids are allocated monotonically,
  queries return results in ascending id order (insertion order), and
  `layout` is a pure function of the graph.
- `model` — `Graph`, `GraphNode`, `GraphPort`, `NodeId`/`PortId`/`EdgeId`,
  `NodeKind`; mutation helpers (`add_node`, `add_port`, `connect`, `add_edge`,
  removal, queries).
- `layout` — deterministic layered layout (`COLUMN_PITCH`, `ROW_PITCH`).
- `canvas_bridge` / `project_view` — projection onto shadow-canvas render
  inputs and the tree-adapter view component.
- Domain widgets: guards, if/else blocks, let nodes, loop widgets, containers
  (collapse/expand), exit markers, panic markers, context menus, inspector.
- `shadow_graph::prelude` — the curated set re-exported by the facade. Basic
  canvas types (`ArcStyle`, `Rect`, `PortKind`, `PortSide`, `PortState`, `Dir`)
  are re-exported at the crate root so callers need not depend on both crates
  for the basics.

## Relationship to siblings

- **Depends on:** `shadow-canvas` (single mandatory edge).
- **Depended on by:** the `shadow-design` facade behind the opt-in `graph`
  feature; the future `shadow-board` crate will sit on top of both.

## License

Dual-licensed under `MIT OR Apache-2.0`.

Repository: <https://source.shadowfenix.net/development/shadow-design>
