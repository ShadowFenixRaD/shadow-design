# Issue #197 progress — canvas widgets: function exit marker

Branch: `graph/197-widget-fnexit` (from origin/shadow-canvas-showcase @ 4f40710)

## Status: COMPLETE (implemented, gates green, pushed)

## Design

New module `shadow_graph::fnexit` (pure logic, own module per the
module-per-widget rule; lib.rs/prelude get one-line additions only).

Findings from studying the existing layer:

- shadow-graph is headless pure logic; the DOM slot for the exit marker
  already exists in shadow-canvas (`FunctionCardView` renders
  `span.sd-node__exit`, issue #130) and `_node.scss` already carries a
  rule for `.sd-node__exit` — so NO new SCSS is needed (nothing new is
  emitted by this crate; shadow-graph renders no DOM).
- `EdgeStyle::Relief` and `EdgeStyle::Error` already exist in the edge
  model and map 1:1 onto `ArcStyle::Relief`/`ArcStyle::Error`.
- `project_edge` already routes port-to-port arcs with obstacles; the
  marker projection reuses `route` + `arc_path` and the `RoutedEdge`
  output type.

### API surface (planned)

- `ExitMarker { id, node, anchor, dir, scss_class }` — projected marker
  of a function card; `id` = `fnexit-{node_id}` (mirrors `edge-{id}`),
  `scss_class` = `"sd-node__exit"` (the existing slot class).
- `exit_marker_anchor(node) -> Option<(f64, f64)>` — bottom-edge center
  of the card for `NodeKind::Function`, `None` for every other kind.
- `project_exit_marker(node) -> Option<ExitMarker>`.
- `can_target_marker(style) -> bool` — true for `Error` and `Relief`
  only (the issue: error/relief arcs can target the marker).
- `marker_edges(graph, node) -> Vec<EdgeId>` — edges into the node whose
  style may target the marker, ascending id order.
- `project_edge_to_marker(graph, edge) -> Option<RoutedEdge>` — routes
  the edge's source port onto the marker anchor with `Dir::Down`,
  detouring around other nodes (same machinery as `project_edge`).

### Library neutrality

All functionality is additive in a new module; existing projections
(`project_card`, `project_edge`, model, layout) are untouched, so
zero-config usage reproduces prior behavior exactly. No options with
consumer-specific semantics are introduced (everything is opt-in simply
by calling the new functions).

## Acceptance mapping

| Acceptance criterion | Where addressed |
| --- | --- |
| exit marker appears on fn cards | `project_exit_marker` returns a marker for `NodeKind::Function` only; renders on the existing `sd-node__exit` slot of the fn card (#130) |
| error/relief arcs can target it | `can_target_marker` (Error/Relief), `marker_edges`, `project_edge_to_marker` routes an arc onto the marker anchor |
| unit tests for the pure part | tests in `shadow-graph/src/fnexit.rs` (geometry, targeting rules, routing, serde round trip) |
| library neutrality | new module only; zero-config reproduces prior behavior |

## Test counts

- `cargo test -p shadow-graph`: 34 passed, 0 failed (10 new fnexit tests;
  the remaining 24 are pre-existing).
- `cargo test -p shadow-graph --features serde`: 36 passed, 0 failed
  (adds the two pre-existing serde_tests; `ExitMarker` itself carries no
  serde derives — same as `RoutedEdge` — because the `&'static str`
  `scss_class` field does not survive a borrowed deserialization round
  trip).

## Gate results

- `cargo test -p shadow-graph` — exit code 0.
- `cargo clippy -p shadow-graph --all-targets -- -D warnings` — exit code
  0, zero warnings.
- `cargo check --workspace` — exit code 0.
- No new SCSS emitted: shadow-graph renders no DOM, and the `sd-node__exit`
  slot class already has a rule in `shadow-canvas/scss/_node.scss`.

## Uncertainty

- World-coordinate anchor of the marker: the DOM slot sits at the end of
  the ports row; the pure projection uses the deterministic bottom-edge
  center as the arc landing point (documented in the module). A future
  slice that measures the real DOM slot position may want to refine the
  anchor; nothing in the API assumes the exact value.