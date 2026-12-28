# Issue #199 progress — fallback merge point widget (T11)

Status: DONE (implemented, gates green, committed and pushed)

## Issue contract (from #199)
- Widget where error-flow fallback merges back into the normal path (explicit-error-style pattern: match on Result, Err handled, Ok continues).
- Connects to the existing fallback arc style and the fallback merge marker fixed in the arc pipeline (#185).
- Placement: shadow-graph widget layer.
- Acceptance: merge point accepts error arcs and emits a value arc; renders distinctly; unit tests.
- Library neutrality: all options OPTIONAL, zero-config reproduces prior behavior.

## Design
- New module `shadow-graph/src/widgets/merge_point.rs` (module-per-widget), one-line
  additions to `lib.rs` (`pub mod widgets;`) and `prelude` (re-export).
- Headless crate: no DOM emitted by this crate; rendering reuses existing shadow-canvas
  arc classes (`sd-arc*`, `sd-arc__merge` already registered in shadow-canvas/scss/_arc.scss),
  so no new SCSS is needed.
- API sketch:
  - `MergePointOptions` (all fields optional, `Default` = zero-config).
  - `MergePoint { node, input, output }` ids.
  - `MergePoint::add(&mut Graph, MergePointOptions) -> MergePoint`.
  - `add_error_arc(from, EdgeStyle::Error|Fallback)` — accepts error arcs only.
  - `add_value_arc(to)` — emits a Value arc.
  - `convergence_point(&Graph)` — where the fallback merge marker belongs.
  - `routed_arcs(&Graph)` — projected render inputs (distinct styles in/out).

## Acceptance mapping
| Criterion | Where |
| --- | --- |
| accepts error arcs | `add_error_arc` (Error/Fallback only) + tests |
| emits a value arc | `add_value_arc` always emits `EdgeStyle::Value` + tests |
| renders distinctly | `routed_arcs` projects incoming Error/Fallback vs outgoing Value; convergence point for the merge marker + tests |
| unit tests | in-module `#[cfg(test)]` tests |
| options optional / zero-config | `MergePointOptions::default()` + tests |

## Final API surface (shadow_graph::widgets::merge_point, re-exported in prelude)
- `MergePointOptions { title, in_label, out_label, kind }` — all fields `Option`,
  `#[derive(Default)]`; zero-config defaults: title "fallback merge",
  in-label "err", out-label "value", kind `NodeKind::Opaque`.
- `MergePoint { node, input, output }` — owned graph item ids.
- `MergePoint::add(&mut Graph, MergePointOptions) -> MergePoint`
- `MergePoint::add_error_arc(&mut Graph, from: PortId, style) -> Option<EdgeId>`
  (accepts only `EdgeStyle::Error`/`Fallback`; anything else -> None, graph untouched)
- `MergePoint::add_value_arc(&mut Graph, to: PortId) -> Option<EdgeId>`
  (always emits `EdgeStyle::Value`)
- `MergePoint::convergence_point(&Graph) -> Option<(f64, f64)>`
  (input-port centre; renderer merge-marker anchor, ties into the
  shadow-canvas `sd-arc__merge` fallback marker convention from #185)
- `MergePoint::routed_arcs(&Graph) -> Vec<RoutedEdge>`
  (deterministic, ascending edge-id order: incoming Error/Fallback arcs keep
  their style, outgoing merged arc is Value — renders distinctly)

Registration footprint: `lib.rs` one line (`pub mod widgets;`), prelude one
line re-export, new files `widgets/mod.rs` + `widgets/merge_point.rs`.

## Acceptance mapping
| Criterion | Where |
| --- | --- |
| accepts error arcs | `add_error_arc` (Error/Fallback only) + tests `accepts_error_and_fallback_arcs`, `rejects_non_error_arc_styles` |
| emits a value arc | `add_value_arc` always emits `EdgeStyle::Value` + test `emits_a_value_arc_onward` |
| renders distinctly | `routed_arcs` (Error/Fallback in vs Value out) + `convergence_point` for the fallback merge marker; tests `routed_arcs_render_incoming_and_outgoing_distinctly`, `unconnected_widget_projects_nothing` |
| unit tests | 9 tests in `shadow-graph/src/widgets/merge_point.rs` |
| options optional / zero-config | `MergePointOptions` all-`Option` + derive(Default); tests `zero_config_defaults_are_library_neutral`, `options_override_defaults_when_given` |
| connects to fallback arc style / #185 marker | uses existing `EdgeStyle::Fallback` -> `ArcStyle::Fallback` and shadow-canvas merge-marker convention; documented in module docs |

## Gates (all exit 0)
- `cargo test -p shadow-graph`: 33 passed, 0 failed (9 new widget tests; was 24 before).
- `cargo test -p shadow-graph --features serde`: green (serde derives on options compile).
- `cargo clippy -p shadow-graph --all-targets -- -D warnings`: 0 warnings, exit 0
  (one fix during iteration: clippy `derivable_impls` — replaced manual `Default`
  impl with derive).
- `cargo check --workspace`: exit 0.

SCSS: no new classes — the crate is headless; rendering reuses existing
shadow-canvas arc classes (`sd-arc*`, `sd-arc__merge`) already registered in
`shadow-canvas/scss/_arc.scss`.

## Commit / push
- Commit `255587d` — `feat(shadow-graph): add fallback merge point widget (#199)`
  (3 files, +359: `shadow-graph/src/lib.rs`, `widgets/mod.rs`, `widgets/merge_point.rs`).
- Pushed: `graph/199-widget-mergepoint -> origin` (new branch), gemgit identity
  Gemini <gemini@mail.shadowfenix.net>. `reports/` intentionally untracked.

## Uncertainty
- The issue does not specify a concrete widget signature; the API above is a
  faithful reading of "accepts error arcs and emits a value arc; renders
  distinctly". If reviewers want the widget to auto-route incoming arcs via
  `canvas_bridge` inside `add_error_arc`, that is a small follow-up.
- `reports/199-progress.md` stays untracked in the worktree (task asked for it
  in the worktree, not in the commit); only code is in the PR diff.