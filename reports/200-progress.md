# Issue #200 progress — file/module container widget (Track B2)

Branch: graph/200-widget-container (from origin/shadow-canvas-showcase @ 4f40710)
Worktree: /root/.openclaw/workspace/coordinator/wt/issue-200-container

## Status: DONE — all gates green, committed and pushed on graph/200-widget-container

## API surface (new module `shadow-graph::container`, own module per rule)
- `set_container(graph, child, container) -> bool` — parent assignment with unknown-node, self, and cycle guards.
- `add_child_node(graph, container, kind, title) -> Option<NodeId>` — create-and-nest; `None` on unknown container, graph unchanged on failure.
- `container_of(graph, node) -> Option<NodeId>` — parent lookup (None = top-level/unknown).
- `children_of(graph, node) -> Vec<NodeId>` — direct children, ascending id order.
- `descendants_of(graph, node) -> Vec<NodeId>` — full subtree, ascending, dedup, cycle-safe.
- `is_collapsed(graph, node) -> bool` — collapse state; `None` default = expanded.
- `set_collapsed / collapse / expand(graph, node[, bool]) -> bool`.
- `visible_nodes(graph) -> Vec<&GraphNode>` — hides descendants of collapsed containers recursively; container itself stays visible (renderable as chip).

Model additions (minimal, in model.rs):
- `GraphNode.container: Option<NodeId>` and `GraphNode.collapsed: Option<bool>`, both `#[serde(default)]` — old-format JSON deserializes unchanged (zero-config reproduces prior behavior).
- `Graph::remove_node` now detaches children (sets their `container` to `None`) so no dangling container refs; no behavior change when no containment exists.
- lib.rs: one-line `pub mod container;` + one-line prelude re-export.

## Acceptance mapping (#200)
- "container node holds child nodes" -> set_container / add_child_node / children_of / descendants_of.
- "collapse/expand optional prop" -> `collapsed: Option<bool>` + is_collapsed/set_collapsed/collapse/expand + visible_nodes; all OPTIONAL, default expanded.
- "serde round-trip of containment" -> container.rs serde_tests: containment_round_trips_through_json (nested containers, ports+edges inside, collapsed state), graphs_without_containment_deserialize_unchanged (old-format fixture).
- "unit tests" -> container.rs has 8 unit tests + 3 serde-gated tests.
- Library neutrality: no consumer-specific semantics; nothing implicit; zero-config unchanged.

## SCSS
Not needed: shadow-graph is headless pure logic (no DOM rendered in this crate); rendering via shadow-canvas is out of scope for this track.

## Gates (all exit 0)
- cargo test -p shadow-graph --all-features: 38 passed, 0 failed (28 pre-existing + 5 container serde + ... incl. 8 new unit tests in container.rs; lib target only doc-tests separate)
- cargo test -p shadow-graph (default features): 33 passed, 0 failed
- cargo clippy -p shadow-graph --all-targets --all-features -- -D warnings: 0 warnings
- cargo clippy -p shadow-graph --all-targets -- -D warnings: 0 warnings
- cargo check --workspace: exit 0 (2m40s)

## Test counts (new in container.rs)
- 8 unit tests (nesting/order, unknown container, self/unknown/cycle guards, detach-on-remove, collapse visibility + expand, recursive nested collapse, childless collapse harmless, top-level defaults)
- 3 serde-gated tests (containment round-trip incl. nested containers, contained ports+edges, collapsed state; old-format JSON without new fields deserializes; hand-written cycle survivable by descendants_of)

## Uncertainty
- None significant. First draft had two wrong test assertions (guards behaved correctly); fixed before commit.
