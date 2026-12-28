# Issue #204 progress — canvas: node context menu (Track B4)

Branch: `graph/204-context-menu` (cut from origin/shadow-canvas-showcase @ 4f40710).

## Design (written before implementation; updated as built)

Layering decision, derived from the existing stack:

- **shadow-graph (headless, pure logic)** — new module `context_menu.rs`:
  the pure action model with unit tests, per the acceptance criterion
  "unit tests for the pure action model".
  API surface (all optional, no consumer semantics baked in):
  - `MenuEntry { id, label, disabled }` — generic consumer-supplied entry.
  - `resolve_menu(&[MenuEntry]) -> Option<&[MenuEntry]>` — `None` for an
    empty entry list: **empty menu does not open** (acceptance).
  - `MenuNav` — keyboard focus state machine: `open()` (None when empty,
    focuses first enabled entry), `focus_next/prev` (skip disabled, wrap),
    `focused()`, `activate()` (only enabled entries).
  - `place_menu(anchor, menu_size, viewport_size)` — clamps a menu anchor
    inside the viewport (pure placement mechanism).
- **shadow-canvas** — `Canvas` gets ONE optional prop
  `on_node_context_menu: Option<Callback<(String, (f64, f64))>>`: node id +
  client coordinates when a node is right-clicked. Without it, nodes keep
  the browser default context menu (zero-config reproduces prior behavior).
  This is the node-targeted hit mechanism (the canvas owns node hit testing;
  shadow-graph is strictly headless by contract, so the targeting hook lives
  in the rendering layer and the pure logic in shadow-graph).
- **shadow-design (menu rendering via shadow-design, per the issue)** —
  existing `ContextMenu` widget module extended for keyboard accessibility:
  - `ContextMenuTrigger`: focusable (`tabindex=0`), opens on Shift+F10
    (keyboard equivalent of right-click; WAI-ARIA context-menu pattern)
    anchored at the trigger's client-rect center.
  - `ContextMenuContent`: unique id, focuses the first enabled item on
    mount, ArrowUp/ArrowDown/Home/End move focus between items (wrapping,
    skipping disabled), Escape closes (existing).
  - `ContextMenuHandle` + `use_context_menu()`: programmatic open/close for
    consumers that drive the menu from their own hit logic (the flow editor
    uses this for node-targeted opens).
- **showcase flow editor (consumer semantics live here)** — right-click a
  node opens the menu with consumer entries (Inspect / Duplicate / Delete);
  the terminal "Sink" node deliberately has an empty action list to
  demonstrate the empty-menu rule; keyboard access via Shift+F10 on the
  canvas surface. Uses the shadow-graph pure model (`resolve_menu`,
  `MenuEntry`) for the action lists.

## SCSS

No new classes emitted. One additive a11y rule in
`crate/scss/components/_context_menu.scss`: focus-ring on
`.sd-context-menu-trigger-wrapper:focus-visible` using the existing
`focus-ring` mixin (token-with-fallback convention). Registered file
unchanged (component already in main.scss).

## Acceptance mapping

| Acceptance (issue #204) | Where |
|---|---|
| menu opens on right-click | shadow-design `ContextMenuTrigger` (existing) + canvas `on_node_context_menu` hook + flow editor wiring |
| menu opens on keyboard | `ContextMenuTrigger` Shift+F10 (new) |
| actions are optional entries supplied by the consumer | `MenuEntry` list built by the consumer; every Canvas/menu prop optional |
| empty menu does not open | `resolve_menu` -> None; `MenuNav::open` -> None; showcase sink node demonstrates |
| unit tests for the pure action model | `shadow-graph/src/context_menu.rs` tests |
| keyboard accessible | focus on first item, arrow navigation, Home/End, Escape |
| library neutrality | all options optional; zero-config unchanged (no callback -> browser default menu) |

## Gate results (final run, logs in /tmp/t14-204-*.log)

| Gate | Command | Exit |
|---|---|---|
| 1 | `cargo test -p shadow-graph` | 0 — 36 passed, 0 failed |
| 1b | `cargo test -p shadow-graph --features serde` (extra) | 0 — 39 passed |
| 2 | `cargo clippy -p shadow-graph --all-targets -- -D warnings` | 0 — zero warnings |
| 3 | `cargo check --workspace` | 0 |

## Test counts

- New tests in `shadow-graph/src/context_menu.rs`: 13 unit tests
  (12 plain + 1 serde round-trip under the `serde` feature).
- shadow-graph suite: 36 passed (default features), 39 with `--features serde`.
- Existing suites untouched; workspace check covers crate/showcase compile.

## Iteration notes (honest log)

- First gate run failed: closure move error in `canvas.rs` (node id shared
  by two handlers) and two `move_focus` off-by-one test failures (navigation
  landed back on the current entry). Both fixed; the final run above is the
  clean sequential pass.
- Intermediate compile fixes during iteration: dioxus `Key` variants are
  `ArrowDown`/`ArrowUp` (keyboard-types), `Signal::set` needs `&mut self`
  (handle methods take `&mut self`), and the web evaluator returns values
  only via `dioxus.send` (the Shift+F10 anchor travels over the eval
  channel, not the script return value).

## Uncertainty

- The keyboard-open anchor uses the trigger's client-rect center because
  keyboard events carry no coordinates in dioxus 0.7; standard fallback.
- `ContextMenuTrigger` gained `tabindex="0"` (WAI-ARIA context-menu
  pattern): existing triggers become tab stops. Additive a11y change,
  documented here for the reviewer.
- The empty-menu rule is demonstrated in the showcase via the terminal
  `Sink` node having no action entries; right-clicking it opens nothing.
## Round 2 (reviewer REQUEST CHANGES on 88bbba3) — keyboard open path

**Resolution chosen: option 1 (wire the keyboard path), implemented
entirely at showcase page level** (the task's explicitly acceptable simpler
composition). No library code changed; `shadow-graph`, `shadow-canvas`, and
`shadow-design` are untouched, so library neutrality is trivially preserved.

**What was wired** (`showcase/src/pages/flow_editor.rs` only):

- The canvas surface div (`id: "flow-editor-surface"`) became a keyboard
  region: `tabindex="0"`, focus-visible ring, and an `onkeydown` handler.
  Shift+F10 opens the node context menu; other keys pass through.
- **Anchor-node semantics (deliberate decision):** the keyboard path targets
  the **last right-clicked node** (new `last_node` signal, updated on every
  right-click). Rationale: it mirrors the pointer path exactly — including
  the sink node's empty-menu path (Shift+F10 after right-clicking Sink shows
  the same "No actions" readout instead of opening) — and needs no new canvas
  prop or node-selection concept. If no node was right-clicked yet, the menu
  does not open and the readout explains the semantics.
- Anchor position: the node's center in client coordinates, computed from
  the surface element's client rect (one `document::eval` round trip, the
  proven `dioxus.send` pattern from the crate trigger) plus the current
  world transform (`node_center_client`, pure and unit tested).
- Right-click and keyboard now share one open path (`open_node_menu`)
  enforcing the empty-menu rule via `resolve_menu`.

**PROPOSAL-1 addressed:** both open paths now clamp the anchor with
`place_menu` from shadow-graph (consumer supplies an estimated menu size,
`menu_estimate`, and the live viewport size read via eval). If the viewport
size cannot be read (non-browser host), the raw anchor is kept — prior
behavior. Menus right-clicked near the window edge no longer render
off-viewport.

**Copy corrected:** the page text now describes the actual keyboard access
path (Tab to the canvas surface, Shift+F10 opens the last right-clicked
node's menu); the usage snippet documents the anchor math.

**Tests:** 3 new unit tests for the pure helpers in flow_editor.rs
(`node_center_client` transform math incl. identity case, `menu_estimate`
monotonicity/min-width) — 3 passed via `cargo test -p showcase --bin
showcase`. The keyboard state-machine logic itself was already covered by
shadow-graph's `MenuNav`/`place_menu` suite; the remaining new code is DOM
wiring reviewed by source only (no browser run; `dx serve` prohibited).

### Round-2 gate results (sequential, logs /tmp/t17-204r2-*.log with EXIT markers)

| Gate | Command | Exit | Result |
|---|---|---|---|
| 1 | `cargo test -p shadow-graph` | 0 | 36 passed, 0 failed |
| 2 | `cargo clippy -p shadow-graph --all-targets -- -D warnings` | 0 | zero warnings |
| 3 | `cargo check -p showcase` | 0 | clean |
| 4 | `cargo check --workspace` | 0 | clean |
| extra | `cargo test -p showcase --bin showcase` | 0 | 3 passed (new helpers) |
