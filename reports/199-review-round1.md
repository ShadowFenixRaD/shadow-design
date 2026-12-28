# Review — issue #199 round 1: fallback merge point widget

- Commit: `255587d` on `graph/199-widget-mergepoint` (worktree `wt/issue-199-mergepoint`)
- PR: https://source.shadowfenix.net/development/shadow-design/pulls/223 (open, base `shadow-canvas-showcase`, head `255587d74b21...` — matches local, mergeable=true)
- Reviewer: reviewer subagent (T11), 2026-12-28
- Contract: issue #199 acceptance — merge point accepts error arcs and emits a value arc; renders distinctly; unit tests; library neutrality (all options optional, no consumer semantics, zero-config unchanged).

## Verdict: APPROVE

No blocking defects. One PROPOSAL and one NIT below, both optional.

## Acceptance criteria check

| Criterion | Result | Evidence |
| --- | --- | --- |
| accepts error arcs | PASS | `add_error_arc` accepts only `EdgeStyle::Error`/`Fallback`; tests `accepts_error_and_fallback_arcs`, `rejects_non_error_arc_styles` |
| emits a value arc | PASS | `add_value_arc` hardcodes `EdgeStyle::Value`; test `emits_a_value_arc_onward` |
| renders distinctly | PASS | `routed_arcs` projects incoming Error/Fallback vs outgoing Value (1:1 onto `ArcStyle`); Fallback arcs get the `sd-arc__merge` marker from the existing #185 pipeline; test `routed_arcs_render_incoming_and_outgoing_distinctly` |
| unit tests | PASS | 9 new tests in `merge_point.rs` (counted); crate total 35 `#[test]` attrs, 2 serde-gated → 33 default tests, matches claim |
| options optional / zero-config | PASS | `MergePointOptions` all-`Option` with derived `Default`; neutral defaults ("fallback merge"/"err"/"value"/`NodeKind::Opaque`); diff is +359/-0 across 3 files — purely additive, zero existing behavior touched |

## Independent probes

1. **Rejection leaves the graph untouched — CONFIRMED (statically stronger than the tests).**
   In `add_error_arc` the style check (`if !is_error_style(style) { return None; }`) executes
   before any call into the graph. For ghost ports, `Graph::add_edge` (model.rs:200) validates
   *both* ports before any mutation: `next_edge` is incremented and the edge pushed only after
   the port checks pass. No partial mutation exists on any rejection path — not even the edge
   counter moves. The test asserts `graph.edges().is_empty()` after style rejections.
2. **Acceptance list matches the enum — CONFIRMED.** `EdgeStyle` has exactly 5 members
   (`Value, Error, Fallback, Relief, Cable`, edge.rs). `is_error_style` matches exactly
   `Error | Fallback`; `Value/Relief/Cable` are rejected (test covers all three).
3. **Value arc always Value — CONFIRMED.** `add_value_arc` passes the literal
   `EdgeStyle::Value` to `add_edge`; no caller-supplied style exists in the signature, so no
   graph state can influence it.
4. **convergence_point vs #185 convention — CONSISTENT.** `convergence_point` returns
   `port_point(node, Left)` = `(x, y + h/2)`, the input-port centre. `project_edge` terminates
   every incoming arc at exactly that point (`to_point = port_point(...)` on the target side),
   so it is the shared endpoint where the fallback arcs merge. The #185 `sd-arc__merge` marker
   is placed by shadow-canvas `ArcView` at the *path midpoint* of each Fallback arc
   (`merge_marker_position` → `point_along_path(points, 0.5)`) — complementary, not
   contradictory: per-arc markers come free from the existing pipeline; the convergence point
   anchors the merge location on the widget. Test pins `(0.0, 60.0)` for node at origin with
   default size `(200, 120)` — matches `DEFAULT_SIZE` and `port_point`.
5. **routed_arcs determinism — CONFIRMED.** `Graph::edges()` returns the backing `Vec` slice in
   insertion order; edge ids are monotonically allocated in the same order; `filter`/`filter_map`
   preserve order. Test asserts Error→Fallback→Value ordering and rebuild-equality of two
   identically constructed graphs. (Pre-existing note: `EdgeId` uses `wrapping_add`, so the
   ascending-id guarantee is theoretical beyond 2^64 edges — not introduced by this commit.)
6. **Module-per-widget rule — CONFIRMED.** Diff touches exactly 3 files: new
   `widgets/mod.rs` (6 lines) + new `widgets/merge_point.rs` (351), and two one-line additions
   to `lib.rs` (`pub mod widgets;` + prelude re-export). No other registration footprint.

## Gate verification

No gate log with EXIT markers existed for #199 (searched /tmp, worktree, coordinator dirs) —
treated as suspicion and re-ran the gates myself in the worktree:

- `cargo test -p shadow-graph` → **33 passed, 0 failed** — `GATE1-TEST EXIT=0`
  (log: /tmp/t11-199-review-test.log)
- `cargo clippy -p shadow-graph --all-targets -- -D warnings` → clean — `GATE2-CLIPPY EXIT=0`
  (log: /tmp/t11-199-review-clippy.log)
- `cargo check -p shadow-graph --features serde` → clean — `GATE3-SERDE EXIT=0`
  (log: /tmp/t11-199-review-serde.log)

`cargo check --workspace` was not re-run (only shadow-graph changed; it compiles clean against
the unchanged workspace deps).

## PROPOSAL (optional)

`routed_arcs` could also expose the convergence point in the same return value so renderers
place arcs and the merge anchor in one call. Not required by the issue.

## NIT (optional)

`convergence_point` doc says renderers use it "to place the fallback merge marker"; strictly,
the #185 `sd-arc__merge` marker is placed per-arc at the path midpoint by `ArcView`, while the
convergence point is the shared arc endpoint on the widget. A one-sentence disambiguation in
the doc would prevent renderer authors from double-placing markers.

## Limits of review

- Headless crate: no visual render check performed (crate emits no DOM by design; rendering is
  covered by existing shadow-canvas tests for `sd-arc__merge`).
- `cargo check --workspace` not re-run (see above).
