# Issue #194 progress — if/else branch block widget (Track T8, Wave 2 Batch A)

Branch: `graph/194-widget-ifelse` (cut from origin/shadow-canvas-showcase @ 4f40710)
Worktree: `/root/.openclaw/workspace/coordinator/wt/issue-194-ifelse`

## Status: DONE — all gates green, committed and pushed

## API surface (shadow-graph, new module `ifelse`)

- `ifelse::DEFAULT_TITLE: &str` — `"if"`
- `ifelse::BranchPort` — role enum `Condition | Then | Else`; `ALL`, `side()` (Condition=Left, Then/Else=Right), `name()`
- `ifelse::BranchLabels` — optional per-role label overrides; `label(role)` falls back to role name
- `ifelse::IfElseOptions` — all-optional options: `title`, `labels`, `condition_kind`, `size`; `Default` = zero-config
- `ifelse::IfElseBlock` — handle: `node`, `condition`, `then`, `else_`, reserved `guard: Option<NodeId>` (issue #136); helpers `port(role)`, `ports()`
- `ifelse::add_ifelse(&mut Graph, &IfElseOptions) -> IfElseBlock` — builds block node (`NodeKind::Opaque`, projects onto generic card) + 3 ports via existing model primitives
- `ifelse::set_guard(&Graph, &mut IfElseBlock, Option<NodeId>) -> bool` — validates guard slot against existing `NodeKind::Guard` nodes; graph untouched
- `ifelse::is_ifelse_shape(&GraphNode) -> bool` — pure structural shape check (1 Left + 2 Right ports)
- Registration: one-line `pub mod ifelse;` in lib.rs + one-line prelude re-export.

## Acceptance mapping (issue #194)

| Acceptance criterion | Implementation |
| --- | --- |
| widget renders condition/then/else ports with the existing port component | `add_ifelse` creates the three ports via `Graph::add_port` with shadow-canvas `PortSide`/`PortKind`; condition left, then/else right on the same statement line (`port_point` puts both sides on the node's horizontal middle) |
| connects via the graph model | returned `IfElseBlock` port ids are ordinary `PortId`s; test `widget_connects_via_graph_model` connects edges in and out and routes them via `canvas_bridge::project_edge` |
| unit tests for the pure parts | 8 unit tests + 1 serde-feature test in `shadow-graph/src/ifelse.rs` |
| guard slot reserved for future guard node (#136) | `IfElseBlock::guard` reserved, `set_guard` validates against `NodeKind::Guard`; test `guard_slot_is_reserved_and_validated` |
| library neutrality | every option optional via `IfElseOptions::default()`; no consumer semantics; zero-config builds the plain block |

## SCSS

Not applicable: shadow-graph is headless pure logic (no Dioxus components, no DOM emitted). No classes emitted, so no SCSS per the #190 convention.

## Test counts

- `shadow-graph/src/ifelse.rs`: 8 unit tests (metadata, label fallback, zero-config, overrides, default size, graph connectivity+routing, guard slot, shape check) + 1 serde round-trip test behind the `serde` feature.

## Gates

- [x] `cargo test -p shadow-graph` — exit 0, 32 passed / 0 failed (24 pre-existing + 8 new ifelse tests)
- [x] `cargo test -p shadow-graph --features serde` — exit 0, 35 passed / 0 failed (includes the new serde round-trip test)
- [x] `cargo clippy -p shadow-graph --all-targets -- -D warnings` — exit 0, zero warnings
- [x] `cargo check --workspace` — exit 0

Note: first test run failed to compile (missing `NodeId` import in the test module); fixed before committing — the recorded gate results are from the final tree.

## Uncertainty

- Block node uses `NodeKind::Opaque` because the scaffold `NodeKind` set has no dedicated if/else kind; adding a variant would touch model.rs/project_card beyond the one-line registration rule. Documented in module docs.
- Issue text "same statement line" interpreted as the input-left/output-right co-linear pattern already guaranteed by `canvas_bridge::port_point` (both sides at vertical middle of one node).
