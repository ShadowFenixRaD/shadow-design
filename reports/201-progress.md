# Issue #201 progress — project view widget (Wave 2 Batch B, Track B3)

Branch: `graph/201-widget-projectview` (from `origin/shadow-canvas-showcase` @ 4f40710)
Crate: `shadow-graph`, new module `project_view` (module-per-widget).

## API surface

Pure tree adapter (headless, no Dioxus):

- `TreeItemId(u32)` — monotonic, never-reused node id.
- `ProjectNode<T>` — `{ id, label, data: T, expanded, children }`, insertion-ordered children.
- `ProjectView<T>` — forest + selection state:
  - `new`, `add_root(label, data) -> TreeItemId`, `add_child(parent, label, data) -> Option<TreeItemId>`
  - `remove(id) -> bool` (cascades subtree; clears selection if it was inside)
  - `node`, `node_mut`, `data`, `label` lookups
  - `set_expanded(id, bool) -> bool`, `toggle_expanded(id) -> bool`
  - `select(Option<TreeItemId>)` (unknown ids ignored), `selected() -> Option<TreeItemId>`
  - `flatten() -> Vec<FlatRow<'_, T>>` — visible rows only, depth-first, collapsed subtrees hidden
  - `select_next()/select_prev() -> bool` — keyboard-style walk over visible rows, stops at ends
- `FlatRow<'_, T>` — `{ node: &ProjectNode<T>, depth, selected }`
- `ProjectNode::has_children()`

Dioxus component (same module):

- `ProjectViewPanel<T> { tree: Signal<ProjectView<T>>, on_select: EventHandler<TreeItemId> }`
  where `T: Clone + 'static`. Renders `sd-project-view` block; rows carry
  `role="treeitem"`, `aria-selected`, `aria-expanded` (only when the node has
  children), inline `padding-left` for depth; chevron `<button>` toggles
  expansion with `stop_propagation`; row click selects and fires `on_select(id)`.

Prelude re-export line added in `shadow-graph/src/lib.rs`.

## Acceptance mapping (#201)

- "panel renders a generic tree with selection callback" → `ProjectViewPanel` renders `ProjectView::flatten` rows and calls `on_select(TreeItemId)`; payload `T` fully generic.
- "no unfold-core dependency in the crate" → none added; deps are only shadow-canvas + dioxus (workspace); zero unfold references in shadow-graph.
- "unit tests for the pure tree adapter" → 11 tests in `project_view.rs` covering add/remove/cascade, id monotonicity, selection rules (incl. removal of selected subtree, unknown ids), flatten visibility/depth/order, collapse vs selection, keyboard walk boundaries, empty-tree no-ops, neutral defaults.
- Library neutrality → no consumer-specific semantics; data `T` is caller-owned; component props are just tree + callback; new widget so zero-config trivially reproduces prior behavior.

## SCSS

Emitted classes (all have rules, sd- BEM, tokens with fallbacks):
`sd-project-view`, `__row`, `__row--selected`, `__row:hover`, `__row:focus-visible`,
`__chevron`, `__chevron:hover`, `__chevron--open`, `__spacer`, `__label`.
Placement decision: partial `shadow-canvas/scss/_project_view.scss` registered with ONE line
(`@use "project_view";`) in `shadow-canvas/scss/main.scss`, because that is the single
registered stylesheet served via `shadow_canvas::STYLES` (sibling widget tracks #202/#205
followed exactly this pattern; shadow-graph has no asset pipeline of its own).

## Changes

- `shadow-graph/src/project_view.rs` (new, module-per-widget)
- `shadow-graph/src/lib.rs` (module line + prelude line + doc sentence update)
- `shadow-graph/Cargo.toml` (+ dioxus workspace dep, features macro/html/signals/hooks)
- `shadow-canvas/scss/_project_view.scss` (new partial)
- `shadow-canvas/scss/main.scss` (+1 line)

## Gate results

- `cargo test -p shadow-graph` — exit 0: 36/36 lib tests pass (11 new in `project_view`), 1 doctest ignored by design.
- `cargo clippy -p shadow-graph --all-targets -- -D warnings` — exit 0, zero warnings (after fixing two needless-lifetime findings).
- `cargo check --workspace` — exit 0 (crate, icons, shadow-canvas, shadow-graph, showcase).
- Logs: /tmp/t13-201-test.log, /tmp/t13-201-clippy.log, /tmp/t13-201-check.log.

## Uncertainty

- Component cannot be browser-verified here (dx serve is off-limits); compile-checked only.
- SCSS placed in shadow-canvas rather than a new shadow-graph asset pipeline (rationale above).
- No showcase demo page added (not in acceptance criteria; coordinator may wire one later).
