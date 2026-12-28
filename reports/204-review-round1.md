# Review — issue #204 round 1: node context menu widget

- **Commit reviewed:** `88bbba3` (feat(canvas): add node context menu with consumer-supplied actions)
- **Branch:** `graph/204-context-menu`, base `shadow-canvas-showcase` @ `4f40710`
- **PR:** https://source.shadowfenix.net/development/shadow-design/pulls/228 (open, head = 88bbba3)
- **Reviewer:** reviewer subagent, independent re-verification (read-only)
- **Date:** 2026-12-28

## Verdict: REQUEST CHANGES

One blocking defect (ERROR-1: acceptance gap plus false user-facing claim on the
keyboard path). No correctness bugs found in the pure model; gates independently
re-verified and green. Two non-blocking improvements (PROPOSAL-1, NIT-1).

---

## 1. Acceptance criteria mapping (issue #204)

| Acceptance criterion | Status | Evidence |
|---|---|---|
| Menu opens on right-click | MET for the node menu (pointer path) | `shadow-canvas/src/canvas.rs` `oncontextmenu` → `on_node_context_menu` callback; showcase `flow_editor.rs` opens `ContextMenuContent` via `ContextMenuHandle::open_at`. Generic widget right-click unchanged (`crate/src/context_menu.rs` trigger). |
| Menu opens on keyboard | **NOT MET for the node menu** (see ERROR-1) | Crate gains Shift+F10 on `ContextMenuTrigger` (new, works in the context-menu demo page), but the flow editor renders no trigger and canvas/flow editor contain no keydown handling at all (grep for `onkeydown|keydown|tabindex|Key::` in `flow_editor.rs` and `canvas.rs` returns nothing). The page copy nevertheless claims keyboard access (ERROR-1). |
| Actions are optional entries supplied by the consumer | MET | `MenuEntry { id, label, disabled }` is generic; `node_actions()` lives in showcase only; every new prop is `Option`/`#[props(default)]`. |
| Empty menu does not open | MET | `resolve_menu` returns `None` for empty slices; showcase gates `open_at` on `resolve_menu(...).is_some()` and closes otherwise. Verified by code path and committed tests. |
| Unit tests for the pure action model | MET | 12 default tests + 1 serde test in `shadow-graph/src/context_menu.rs`; all pass (fresh runs below). |
| Library neutrality: options optional, no consumer semantics, zero-config unchanged | MET | See section 3. |

## 2. MenuNav state machine — invariants and probes

Source read in full (`shadow-graph/src/context_menu.rs`). The `move_focus`
loop steps `1..len` with `rem_euclid`, so it can never land on the current
entry when another enabled entry exists, and keeps focus put when every entry
is disabled (focus stays valid because `open` falls back to index 0).

**Independent probes** (module copied verbatim to `/tmp/t14-204-review-probe/`,
compiled with `rustc --test`, harness adds 10 probes on top of the 12
committed tests): **22/22 passed**, including:

- empty menu: `resolve_menu` and `MenuNav::open` both `None`;
- single enabled entry: next/prev keep focus at 0 (loop range empty — no
  panic, no invalid index); activate returns the entry;
- single disabled entry: focus 0 valid, activate always `None`, moves no-op;
- `[enabled, disabled]`: moves never land on the disabled entry nor on current;
- boundary 0 `focus_prev` wraps to the **last enabled** entry; boundary last
  `focus_next` wraps to the **first enabled** entry;
- **exhaustive sweep**: all 16 enabled/disabled patterns of a 4-entry menu,
  both directions, from every reachable open focus — always lands on an
  enabled entry when one exists, never re-lands on the current entry when
  more than one enabled entry exists, focus always in bounds;
- `place_menu`: zero-size viewport and zero-size menu do not panic (clamp to
  origin), anchors exactly at edges behave, menu larger than viewport on one
  or both axes clamps correctly, and a 216-point sweep always yields results
  within `[0, viewport - menu]` per axis.

No residual off-by-one found at the 0 / last / all-disabled / single-entry
boundaries, despite the two mid-flight fixes the coder reported. The committed
wrap tests are consistent with the implementation.

DOM-side focus logic (`menu_focus_script` in `crate/src/context_menu.rs`) was
read and checked by hand: `next` wraps last→first, `prev` wraps first→last,
disabled items excluded via `:not([disabled])` (the `disabled` attribute is
pre-existing on `ContextMenuItem`). See NIT-1 about the dual implementation.

## 3. resolve_menu / place_menu / rendering path

- `resolve_menu`: `None` iff empty — verified in source and probes.
- Rendering honors `None`: the showcase gates `open_at` on
  `resolve_menu(&entries).is_some()`; the sink node returns `Vec::new()`, so
  right-clicking it takes the else branch (close + readout) and `ContextMenu
  Content` never mounts with zero entries. `ContextMenuContent` also returns
  `rsx! {}` while closed. The crate content component itself does not enforce
  the non-empty rule (it cannot know entry counts), which is acceptable given
  the mechanism-level enforcement plus consumer gating.
- `place_menu` math is correct (see probes) — but see PROPOSAL-1: nothing in
  the delivered rendering path consumes it.

## 4. Neutrality and scope

- `shadow-canvas`: `on_node_context_menu: Option<Callback<...>>` with
  `#[props(default)]`; handler is a no-op when absent, so nodes keep the
  browser default context menu and zero-config behavior is unchanged. The
  canvas diff (24 lines) is limited to the prop, an extra id clone in
  `node_items`, and the `oncontextmenu` wiring. Compliant.
- `shadow-graph`: new additive module; `lib.rs` gains one `pub mod` line plus
  exactly one prelude line exporting `place_menu, resolve_menu, MenuEntry,
  MenuNav`. Compliant with the one-prelude-line constraint (the mod
  declaration is structural).
- SCSS: exactly one additive `&:focus-visible { @include focus-ring(); }`
  rule (+5 lines) in `_context_menu.scss`. Compliant.
- Consumer-specific actions (Inspect / Duplicate / Rename / Delete) live only
  in `showcase/src/pages/flow_editor.rs`. Grep over library crates finds these
  strings only in test fixtures. Compliant.
- No `Cargo.toml` changes in the diff; all path deps are workspace-internal
  (`showcase → ../shadow-graph`, `shadow-graph → ../shadow-canvas`). D66
  satisfied.
- Crate changes are additive in behavior: the Escape-only handler became a
  match that keeps Escape and adds arrows/Home/End; the trigger gains
  `tabindex=0` and Shift+F10. Existing usage is unaffected; the unique-id
  hook was correctly placed before the early return in `ContextMenuContent`.

## 5. Showcase adoption

- Actions are consumer-supplied (`node_actions`), icons/danger styling are
  consumer-side choices. Compliant.
- The sink-node empty-menu demo genuinely exercises the `resolve_menu` None
  path (callback else-branch: close + "No actions" readout).
- Menu item wiring maps `MenuEntry` fields onto existing `ContextMenuItem`
  props without inventing library semantics.

## 6. Gate verification (independent re-run, nohup logs with EXIT markers)

Coder logs at `/tmp/t14-204-*.log` lacked EXIT markers; all four gates were
re-run fresh against `88bbba3` (logs `/tmp/t14-204-review-*.log`, exits in
`/tmp/t14-204-review-exits.txt`):

| Gate | Result |
|---|---|
| `cargo test -p shadow-graph` | exit 0 — **36 passed** (12 new context_menu tests) |
| `cargo test -p shadow-graph --features serde` | exit 0 — **39 passed** (36 + 2 lib serde + 1 context_menu serde) |
| `cargo clippy -p shadow-graph --all-targets -- -D warnings` | exit 0 — clean |
| `cargo check --workspace` | exit 0 — clean |

Test-count arithmetic checks out: base had 24 default tests (verified via
`gemgit show 4f40710:<file> | grep -c '#[test]'`), +12 default and +1 serde =
the claimed "36 default (13 new)" and "39 serde".

---

## Findings

### ERROR-1 — Node menu has no keyboard open path, and the showcase copy claims one exists (blocking)

- **Location:** `showcase/src/pages/flow_editor.rs:181` (page copy) vs. the
  absence of any keyboard handling in `flow_editor.rs` / `shadow-canvas/src/canvas.rs`.
- **Violated requirement:** issue #204 acceptance "menu opens on
  right-click/keyboard" (and the unfold text "keyboard accessible") for the
  node-targeted menu that is this issue's deliverable.
- **Evidence:** the page text says "Right-click a node for its context menu
  (keyboard: focus the canvas and press Shift+F10)". `grep -n
  "onkeydown|keydown|tabindex|Key::" showcase/src/pages/flow_editor.rs
  shadow-canvas/src/canvas.rs` returns nothing: the Shift+F10 handler exists
  only on `ContextMenuTrigger`, which the flow editor never renders; canvas
  nodes have no `tabindex`, so they are not keyboard-reachable either. A user
  following the instruction gets nothing.
- **Repair (minimal):** either (a) wire a keyboard open for the node menu —
  e.g. a keydown handler on the flow-editor surface that opens the menu for a
  keyboard-selected node, or a small focusable trigger around the canvas — or
  (b) correct the copy to describe only the right-click path and get an
  explicit human/coordinator decision that the widget-level Shift+F10 in
  `ContextMenuTrigger` satisfies the keyboard criterion for this issue.
  Option (a) is preferred because the acceptance text names keyboard opening.

### PROPOSAL-1 — `place_menu` is delivered but never consumed; node menus can render off-viewport

- **Location:** `shadow-graph/src/context_menu.rs` (`place_menu`), showcase
  open path `flow_editor.rs` (`menu.open_at(coords)` with raw client coords),
  crate `ContextMenuContent` (`style: "left: {x}px; top: {y}px;"`).
- **Observation:** the pure clamp is correct and tested, but no rendering path
  calls it, so a right-click near the right/bottom window edge anchors the menu
  partially outside the viewport. Pre-existing crate behavior (raw coords were
  already used before this commit), so not a regression — but the new
  acceptance-relevant mechanism sits unused.
- **Suggested repair:** in the consumer open path, anchor with
  `place_menu(coords, approx_menu_size, viewport_size)` (the consumer knows
  the viewport), or add clamping in `ContextMenuContent`. Small follow-up is
  fine if the coordinator prefers to keep this PR scoped.

### NIT-1 — Focus invariants implemented twice without parity enforcement

- **Location:** Rust `MenuNav` (shadow-graph) vs. JS `menu_focus_script`
  (crate/src/context_menu.rs).
- **Observation:** two independent implementations of the same skip-disabled /
  wrap semantics; both were verified equivalent by hand and by probe, but
  nothing prevents future drift. Consider documenting the pairing or deriving
  the JS behavior from the model in a later refactor.

## Checks performed

1. Full read of the diff (7 files, +994/−210) and of both changed Rust
   modules at head.
2. Independent probe harness (verbatim module copy + 10 edge probes,
   exhaustive 16-pattern sweep): 22/22 pass.
3. Fresh gate re-run with EXIT markers: tests (default + serde), clippy
   `-D warnings`, workspace check — all exit 0; counts match the claims.
4. Base test counts via `gemgit show 4f40710:...` to validate the "13 new"
   arithmetic.
5. Neutrality greps: consumer action strings absent from library crates;
   no Cargo.toml changes; no external path deps; lib.rs and SCSS scope checks.
6. PR #228 metadata via OpenConnector: open, head `88bbba3`, base
   `shadow-canvas-showcase` @ `4f40710`.

## Uncertainty / limits

- The crate's DOM keyboard behavior (Shift+F10 anchor round-trip via
  `dioxus.send`, focus scripts) was reviewed by source reading only; no
  browser run was performed (`dx serve` prohibited on port 4047). The
  `dioxus.send` + `eval.recv` pattern and the `:not([disabled])` selector are
  plausible and consistent with existing crate code, but not runtime-verified.
- ERROR-1 severity assumes the acceptance "keyboard" line applies to the
  node menu, not only to the generic widget; if the coordinator rules the
  widget-level path sufficient, ERROR-1 downgrades to a copy fix (still
  required, since the copy is false as written).
