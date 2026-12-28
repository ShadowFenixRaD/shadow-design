# Review — issue #201 round 1: project view tree panel widget

- Commit reviewed: `ea36274` (branch `graph/201-widget-projectview`, base `shadow-canvas-showcase` @ `4f40710`)
- PR: https://source.shadowfenix.net/development/shadow-design/pulls/226 (head confirmed `ea36274936a5a8d8b40c9412089bb408cca13d19`, base `shadow-canvas-showcase`, open)
- Reviewer: Reviewer subagent, 2026-12-28
- Diff scope: `Cargo.lock` (+1), `reports/201-progress.md` (new), `shadow-canvas/scss/_project_view.scss` (new), `shadow-canvas/scss/main.scss` (+1), `shadow-graph/Cargo.toml` (+1), `shadow-graph/src/lib.rs` (module + prelude + doc fix), `shadow-graph/src/project_view.rs` (new, 574 lines)

## Verdict: APPROVE

No ERROR findings. One PROPOSAL and four NITs below. Acceptance criteria of
issue #201 are all met; tree-adapter invariants, ARIA requirements, SCSS rule
coverage, module-per-widget rule, and library neutrality all check out from
source. All three gates independently re-verified with exit markers.

## Acceptance criteria mapping (issue #201)

| Criterion | Status | Evidence |
|---|---|---|
| Panel renders a generic tree with selection callback | MET | `ProjectViewPanel<T>` props are exactly `tree: Signal<ProjectView<T>>` + `on_select: EventHandler<TreeItemId>`; payload `T` fully generic; rows rendered from `flatten()`. |
| No unfold-core dependency in the crate | MET | `shadow-graph/Cargo.toml` deps: `shadow-canvas` (workspace path), `dioxus` (workspace), optional `serde`. Grep for `unfold` in the crate returns only doc-comment mentions (mostly pre-existing in `model.rs`/`canvas_bridge.rs`/`lib.rs`; the new module's mention states the absence of the dependency). Zero dependency or code references. |
| Unit tests for the pure tree adapter | MET | 12 headless tests in `project_view.rs` (`#[cfg(test)] mod tests`), covering add/lookup, cascade removal, id monotonicity incl. no-reuse-after-removal, selection rules incl. unknown ids and removal-of-selected-subtree, flatten visibility/depth/order, collapse vs selection, keyboard walk boundaries, empty-tree no-ops, neutral defaults. |
| Library neutrality (all options optional, no consumer-specific semantics, zero-config neutral) | MET | Component props are tree + callback only; no consumer semantics; new widget so zero-config trivially reproduces prior behavior; `ProjectView::default()` is empty/neutral and tested. |

## Tree adapter invariants (probed from source, not just claims)

- **Monotonic never-reused ids**: `alloc()` increments `next_id`; test
  `ids_are_monotonic_and_not_reused` removes a node then allocates and asserts
  the new id exceeds the removed one. Reuse is only theoretically possible
  after 2^32 allocations due to `wrapping_add` (see NIT-2).
- **Remove cascades + clears selection inside subtree**: `remove()` deletes
  the subtree, then clears selection iff `self.node(selected).is_none()` —
  covers removal of the selected node and of any ancestor of it; surviving
  selections outside the subtree are preserved. Tested
  (`remove_cascades_subtree`, `removing_selected_subtree_clears_selection`).
- **Unknown-id select ignored**: `select()` uses
  `id.is_none_or(|i| self.node(i).is_some())`. Tested.
- **Flatten rules**: depth-first, insertion order, collapsed subtrees omitted
  entirely (`flatten_node` recurses only when `expanded`). Tested including
  depths and hidden-row marking.
- **Keyboard walk boundaries**: `move_selection` bounds-checks `target`
  against the visible-row list and returns `false` at both ends; empty tree
  is a no-op. Tested, including jump-to-first/last from no selection and
  skipping rows hidden by collapse.
- Edge note (no finding): if the selected node is hidden inside a collapsed
  subtree, `select_next` treats state as "nothing selected" and jumps to the
  first visible row, overwriting the hidden selection. Reasonable behavior;
  not specified by acceptance criteria.

## ARIA / interaction

- `role="tree"` on container, `role="treeitem"` on every row: present.
- `aria-selected` rendered on every row ("true"/"false"): present.
- `aria-expanded` emitted only when the node has children (`None` omits the
  attribute for leaves): correct.
- Chevron toggle calls `ev.stop_propagation()` before `toggle_expanded`, so
  toggling does not also select: correct, matches intent.
- Rows carry `tabindex="0"` and the SCSS styles `:focus-visible`, but the
  component wires no `onkeydown` — the adapter's `select_next`/`select_prev`
  are not reachable from the panel via keyboard (see PROPOSAL-1).

## SCSS rule coverage

Emitted classes: `sd-project-view`, `__row`, `__row--selected`, `__chevron`,
`__chevron--open`, `__spacer`, `__label`. All have matching rules in
`_project_view.scss` (plus `__row:hover`, `__row:focus-visible`,
`__chevron:hover`). No unstyled emitted classes (inline `padding-left` is
intentional depth indentation, not a class). All colors/sizes via `--sd-*`
tokens with fallbacks. `@use "project_view";` in `main.scss` is exactly one
added line (line 10). SCSS compiles: workspace check passes and
`shadow_canvas::STYLES` compiles `main.scss` via the asset pipeline.

## Module-per-widget / scope rules

- `lib.rs`: +1 module decl, +1 prelude line — as required, plus a 3-line doc
  comment correction replacing the now-false "All modules are pure logic (no
  Dioxus components in this slice)". Justified (the doc would otherwise
  contradict the new module), recorded as NIT-1.
- `main.scss`: exactly +1 line. ✓
- `Cargo.toml`: change limited to the `dioxus` workspace dependency line. ✓
- D66: no path deps outside the workspace (`shadow-canvas` path dep is
  pre-existing and in-workspace; `dioxus` is a workspace dep). ✓
- shadow-canvas changes limited to the registered SCSS partial: ✓ (new
  `_project_view.scss` + one `@use` line).

## Gate verification (independent re-run, EXIT markers)

Coder logs `/tmp/t13-201-{test,clippy,check}.log` lacked exit markers; I
re-ran all three gates myself (sequentially, single cargo process, warm
cache — cache fingerprint match also proves source unchanged since the
coder's runs):

- `cargo test -p shadow-graph` → **36 passed; 0 failed**; 1 doc-test ignored
  by design (`rust,ignore`). `/tmp/t13-201-review-test.log`, `REVIEW_EXIT=0`.
- `cargo clippy -p shadow-graph --all-targets -- -D warnings` → exit 0, zero
  warnings. `/tmp/t13-201-review-clippy.log`, `REVIEW_EXIT=0`.
- `cargo check --workspace` → exit 0. `/tmp/t13-201-review-check.log`,
  `REVIEW_EXIT=0`.

Coder's "36 passed" claim confirmed. The "11 new tests" claim is off by one:
the source and the test run both show **12** `project_view` tests (36 total =
8 canvas_bridge + 2 edge + 7 layout + 7 model + 12 project_view). See NIT-3.

## Findings

### PROPOSAL-1 — keyboard interaction not wired in the panel
`shadow-graph/src/project_view.rs` (`ProjectViewPanel`): rows have
`tabindex="0"` and the stylesheet styles `:focus-visible`, but no `onkeydown`
handler exists, so Enter/Space/arrow keys do nothing and the tested adapter
methods `select_next`/`select_prev` are unreachable from the widget. Not an
acceptance-criteria item; suggest wiring keydown (arrows → select_next/prev,
Enter/Space → on_select) in a follow-up, or dropping `tabindex` if keyboard
use is out of scope, so the affordance is not misleading.

### NIT-1 — lib.rs diff includes a doc-comment change beyond module+prelude
The doc correction is justified (stale claim about pure-logic modules) but is
technically outside the strict "one module decl + one prelude line" scope.
Accepted as-is.

### NIT-2 — id monotonicity caveat at u32 wraparound
`alloc()` uses `wrapping_add(1)`; after 2^32 allocations ids would be reused,
contradicting the "never reused" doc claim. Unreachable in practice; consider
a doc note or debug-assert on overflow if strictness is desired.

### NIT-3 — progress report test count off by one
`reports/201-progress.md` claims "11 tests"; actual count is 12 (both source
and the 36-test run confirm). Cosmetic.

### NIT-4 — flat treeitem pattern vs strict WAI-ARIA tree
Children are rendered as indented sibling `role="treeitem"` rows rather than
nested inside `role="group"` per the WAI-ARIA tree pattern. Consistent with
the flat-render design and untested by acceptance criteria; fine for now.

## Limits of this review

- Component not browser-verified (dx serve off-limits per task rules);
  correctness of rendering rests on compile checks and source review.
- Gate runs used warm build caches (fingerprints match, so results are valid
  for this exact source, but no from-scratch recompile was forced).
- Keyboard-walk behavior was verified in the adapter, not end-to-end in a
  browser.
