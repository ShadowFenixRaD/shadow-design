# Review round 1 — issue #194: if/else branch block widget

- Commit: `fcb564a` on `graph/194-widget-ifelse` (base `shadow-canvas-showcase` @ `4f40710`)
- PR: https://source.shadowfenix.net/development/shadow-design/pulls/224
- Reviewer: reviewer subagent (T8 review #194 round 1), 2026-12-28
- Method: read-only static inspection + independent gate re-run (no coder gate logs existed for this issue)

## Verdict: APPROVE (with NITs, none blocking)

## Acceptance criteria mapping (issue #194)

| Criterion | Result | Evidence |
| --- | --- | --- |
| Widget renders condition/then/else ports with existing port component | PASS (model layer) | `add_ifelse` creates 3 ports via `Graph::add_port` with shadow-canvas `PortSide`/`PortKind`; shadow-graph is headless by the established layering convention, so "port component" is satisfied as the model primitives + `port_point` geometry projection |
| Connects via the graph model | PASS | returned port ids are ordinary `PortId`s; test `widget_connects_via_graph_model` connects 3 edges and routes them via `canvas_bridge::project_edge`; gate run confirms it passes |
| Unit tests for the pure parts | PASS | 8 unit tests + 1 serde-feature test in `shadow-graph/src/ifelse.rs`; verified passing |
| Guard slots reserved for future guard node (#136) | PASS | `IfElseBlock::guard: Option<NodeId>` reserved; `set_guard` validates against existing `NodeKind::Guard` nodes; test covers unknown/wrong-kind rejection, Guard acceptance, and clearing |
| Library neutrality (all options optional, no consumer semantics, zero-config reproduces prior behavior) | PASS | `IfElseOptions` all-optional with derived `Default`; zero-config builds plain block (test `zero_config_builds_plain_block`); diff is purely additive — no existing behavior touched |

## Independent probes performed

1. **Port sides/kinds** — verified in source (`ifelse.rs`): `BranchPort::side()` maps Condition→`PortSide::Left`, Then/Else→`PortSide::Right`; condition kind defaults to `PortKind::Connection` (overridable via option), then/else always `Connection`. Matches the issue wording (condition left, then/else right).
2. **Co-linear same-line claim** — verified via `canvas_bridge::port_point` geometry (canvas_bridge.rs:142–147): both `Left` and `Right` sides resolve to `y = position.1 + size.1 / 2.0`, i.e. all three widget ports are co-linear on the node's horizontal middle. Claim holds; the test's use of `port_point` for routing exercises the same geometry.
3. **`set_guard` validation** — code verified: `graph.node(id).is_some_and(|n| n.kind == NodeKind::Guard)`; rejects unknown ids and non-Guard kinds without mutating the handle or graph; `None` always clears. Test `guard_slot_is_reserved_and_validated` covers all branches and passes in the gate re-run.
4. **`is_ifelse_shape` purity** — takes `&GraphNode` only, checks ports are exactly `[Left, Right, Right]` in insertion order; no title/label/kind dependence, cannot touch the graph. It is a structural match by definition, so a foreign node with exactly that arrangement matches — but that arrangement *is* the widget shape; the doc comment states this explicitly. Acceptable.
5. **Serde round-trip** — test round-trips `IfElseBlock` and default `IfElseOptions` behind the `serde` feature; `PortKind`/`PortSide` carry matching cfg-gated derives in shadow-canvas; feature wiring in `Cargo.toml` verified. Test passes.
6. **`NodeKind::Opaque` judgement** — the issue does NOT mandate a dedicated node kind; acceptance criteria only require ports, graph-model connectivity, and tests. `Opaque` projects onto `CardModel::Generic` (canvas_bridge.rs:114–119, covered by an existing project_card test). Adding a variant would touch model.rs/project_card beyond the one-line registration rule. **Judgement: satisfies the issue wording; not an ERROR.**
7. **Module-per-widget rule** — diff of `lib.rs` is exactly two added lines: `pub mod ifelse;` and one prelude re-export line. No shared file otherwise touched. Compliant.
8. **Library neutrality / additive-only** — commit touches only `shadow-graph/src/ifelse.rs` (new), `shadow-graph/src/lib.rs` (+2 lines), and `reports/194-progress.md`. Zero changes to existing behavior or config. Compliant.

## Gate verification

No standalone gate log files for issue #194 existed on disk (searched /tmp and coordinator workspace), so the coder's green-gate claims were **independently re-run** in this worktree (logs: `/tmp/t8-194-test.log`, `/tmp/t8-194-serde.log`, `/tmp/t8-194-clippy.log`, `/tmp/t8-194-check.log`):

- `cargo test -p shadow-graph` — **32 passed / 0 failed, EXIT=0** (matches claim)
- `cargo test -p shadow-graph --features serde` — **35 passed / 0 failed, EXIT=0** (matches claim; includes `ifelse::serde_tests::options_and_block_round_trip`)
- `cargo clippy -p shadow-graph --all-targets -- -D warnings` — **EXIT=0, zero warnings**
- `cargo check --workspace` — **EXIT=0**

All four claims confirmed by direct re-run.

## NITs (non-blocking)

1. **Serde coverage is defaults-only**: the round-trip test exercises `IfElseOptions::default()`, so `BranchLabels` with `Some` values and `condition_kind: Some(PortKind)` serde paths are not exercised, and `BranchPort`'s serde derive is never tested. Consider one non-default round-trip in a follow-up.
2. **`is_ifelse_shape` is insertion-order sensitive**: a node with the same multiset of sides in a different order (e.g. `[Right, Left, Right]`) returns `false`. Fine for widget-built nodes (always condition-first) and documented, but worth a doc note or an order-insensitive variant if callers ever rebuild persisted graphs with different port order.
3. **Progress-report gate claim without saved logs**: `reports/194-progress.md` marks gates green but no log files were committed/left behind, which forced a reviewer re-run. Suggest the coder save gate logs (e.g. `/tmp/t8-194-*.log` naming used by sibling tracks) alongside future progress reports.

## Limits of the review

- No visual/DOM verification: shadow-graph is headless; actual canvas rendering of the widget ports would only appear when a consumer (e.g. showcase flow editor) projects a graph containing the widget — out of scope for this issue's acceptance criteria.
- Gate re-runs were done in the reviewer's own pass over the committed tree; they confirm the committed code passes, which is the relevant fact.
