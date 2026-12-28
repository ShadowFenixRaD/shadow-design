# Issue #206 progress — reusable edge label component (T7, Wave 1b)

Branch: `graph/206-edge-label` (from origin/shadow-canvas-showcase @ 4f40710)
Worktree: /root/.openclaw/workspace/coordinator/wt/issue-206-edgelabel

## Status log

- [x] Read issue #206 (via OpenConnector gitea.get_issue): reusable label for
  arcs/cables — text on path (midpoint placement from #184), optional
  background chip, consumer-supplied content; all options optional, zero-config
  reproduces prior behavior; unit tests for placement math.
- [x] Read shadow-canvas/src/arc.rs (`point_along_path`, ArcView label handling
  with LABEL_LIFT 8.0) and cable.rs (CableView is a div bar, no polyline).
- [x] Implement `shadow-canvas/src/edge_label.rs`
- [x] SCSS `_edge_label.scss` + register in main.scss
- [x] lib.rs module + prelude exports
- [x] Showcase minimal demo ("flow" chip label on the Value demo arc, rides
  the shared routed polyline; obstacle toggle visibly reroutes it)
- [x] Gates: all green (see below)
- [x] Commit + push via gemgit

## Design decisions

- New module `edge_label` with PURE placement math:
  - `edge_label_position(points, fraction, lift) -> Option<(f64, f64)>` —
    delegates to `arc::point_along_path`; position is DERIVED from the current
    points on every render, never cached → survives rerouting automatically.
  - `edge_label_chip_rect(content, pos) -> (x, y, w, h)` — approximate chip
    geometry (per-char advance estimate), pure and unit-testable.
  - Constants `DEFAULT_FRACTION = 0.5`, `DEFAULT_LIFT = 8.0` (matches the
    #184 ArcView label semantics).
- Component `EdgeLabelView` with ALL-OPTIONAL props: `content:
  Option<String>` (default None → renders nothing → zero-config = prior
  behavior), `points` (default empty), `fraction` (0.5), `lift` (8.0),
  `chip: bool` (false). Renders an absolutely-positioned 100% svg overlay
  (`sd-edge-label`) with optional `rect.sd-edge-label__chip` +
  `text.sd-edge-label__text`.
- ArcView keeps its existing built-in label untouched (no breaking change to
  the `Arc` struct); the component is additive. Cables: documented pattern —
  model the cable span as a two-point horizontal path and the same component
  places the label at its midpoint.

## Test plan

Midpoint placement, custom fraction, degenerate paths (empty/single/zero
length/NaN fraction), reroute-reposition stability (points change → label
moves; repeated placement deterministic), chip rect centering/growth.

## Uncertainties

- SVG text width cannot be measured without DOM access; the chip is sized by
  a documented per-char advance approximation (~7px/char at the 12px default
  font). Proportional fonts vary; chip is a legibility backdrop, not exact.
- graphify binary (.tools/graphify) not present in this worktree; graph.json
  not updated (sibling tracks may own graph churn anyway).

## Gate results (all sequential, logs in /tmp/t7-206-gate*.log)

1. `cargo test -p shadow-canvas` — PASS (GATE1_EXIT=0): 75 unit tests
   (6 new in edge_label), 1 perf test, 2 doctests passed / 2 ignored,
   0 warnings.
2. `cargo clippy -p shadow-canvas --all-targets -- -D warnings` — PASS
   (GATE2_EXIT=0), zero warnings.
3. `cargo check -p showcase` — PASS (GATE3_EXIT=0), zero warnings.

## Emitted classes and SCSS rules (#190 convention)

- `.sd-edge-label` — 100% overlay, pointer-events none
- `.sd-edge-label__chip` — token fill/stroke with fallbacks
- `.sd-edge-label__text` — token font-size/fill, text-anchor middle

All in `scss/_edge_label.scss`, registered in `main.scss` in the same commit.