# Issue #205 progress — canvas selection tool (marquee + multi-select)

Branch: graph/205-selection (from origin/shadow-canvas-showcase @ 4f40710)
Status: DONE — all gates green, committed and pushed.

## API surface (implemented)

### New pure module `shadow_canvas::selection` (no dioxus dependency)
- `marquee_world_rect(start_screen, end_screen, &ViewTransform) -> Rect` —
  screen-space drag converted to a normalized world rect under the current
  transform; inverted drags normalize, zero-size drags yield a point rect.
- `rects_intersect(&Rect, &Rect) -> bool` — edge/corner-inclusive AABB test.
- `marquee_select<ID: Clone>(items: &[(ID, Rect)], &Rect) -> Vec<ID>` —
  intersecting ids, input order preserved.
- `SelectionMode` enum: `Replace` (default), `Add`, `Toggle` (+ serde under
  the crate's optional `serde` feature), and pure `apply_selection_mode`
  merge helper.
- Exported from `prelude` as well.

### New optional `Canvas` props (all optional; default = prior behavior)
- `marquee_selection: bool` (default `false`) — tool opt-in. With it off the
  marquee branch is unreachable and behavior is byte-for-byte unchanged.
- `selected: Vec<String>` (default empty) — consumer-owned (controlled)
  selected set; members render `sd-canvas__node--selected`.
- `selection_mode: SelectionMode` (default `Replace`) — how a marquee
  release merges into `selected`.
- `on_selection_change: Option<Callback<Vec<String>>>` — fires on marquee
  release with the new set.

### Visual feedback (scss partial `_selection.scss`, #190 convention)
Every emitted class has a rule: `.sd-canvas--marquee` (crosshair cursor),
`.sd-canvas__marquee` (live screen-space rect, pointer-events: none, painted
above the world layer), `.sd-canvas__node--selected` (focus border + ring).
Colors only via `--sd-*` tokens with fallbacks. Wired via `@use "selection"`
in `main.scss`.

## Interaction precedence decision + rationale
- Marquee activates ONLY via Shift + primary-button drag starting on the
  empty surface, and only when `marquee_selection` is on.
- Precedence: node drag > marquee > pan. Node pointerdowns stop propagation,
  so a drag starting on a node always drags the node; plain empty-surface
  drags always pan; the marquee needs the Shift modifier so it never
  displaces an existing gesture. No mode switching, no state machine races.
- Release applies the selection (pointerup only; pointerleave/cancel clear
  the marquee without applying). Zero-movement release degenerates to a
  point-in-rect test (edges inclusive).

## Implementation notes
- Marquee endpoints are stored in canvas-surface-local coordinates (page
  coords minus the captured surface origin — the same contract as the #182
  wheel anchor), because the world transform is applied relative to the
  surface top-left.
- The shared release handler stays `Copy` (attached to pointerup/leave/
  cancel); selection is applied by a separate single-use pointerup handler
  capturing a precomputed `(id, Rect)` snapshot of the nodes.

## Showcase demo (minimal, default-off)
`showcase/src/pages/flow_editor.rs`: "Marquee selection: on/off" toggle
button; when on, Shift+drag selects and the readout reports the selection
size. Page owns the selected set (controlled pattern).

## Test counts
- `cargo test -p shadow-canvas`: 83 lib tests passed (14 new selection tests:
  identity/translate/scale/pan+zoom transforms, inverted drags, degenerate
  zero-size drags, full/partial/edge/corner intersections, symmetry,
  zoom-consistent selection, all three selection modes, mode default), plus
  perf tests (1 + 1 ignored) passed.

## Gate results
- `cargo test -p shadow-canvas` — PASS (83 + 1 + 1 tests, 0 failures)
- `cargo clippy -p shadow-canvas --all-targets -- -D warnings` — PASS (zero warnings)
- `cargo check -p showcase` — PASS (zero warnings)

## Uncertainty
- Shift-only activation is deliberate (no gesture conflicts) but could be
  seen as less discoverable; the showcase toggle + hint text mitigate. If
  the team later wants a tool-mode toggle prop, the pure API is unchanged.
- Dioxus event `Modifiers` availability was assumed; verified by compilation.