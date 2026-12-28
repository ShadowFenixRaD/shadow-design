# Review — issue #204 round 2: keyboard open path fix

- **Commit reviewed:** `5270e9c` (fix(showcase): wire keyboard open path for node context menu), diff `88bbba3..5270e9c`
- **Branch:** `graph/204-context-menu`, base `shadow-canvas-showcase` @ `4f40710`
- **PR:** https://source.shadowfenix.net/development/shadow-design/pulls/228 (open, head verified `5270e9cd643a`, mergeable, base `4f40710f83`)
- **Reviewer:** reviewer subagent, independent re-verification (read-only; no code edited)
- **Date:** 2026-12-28

## Verdict: APPROVE

ERROR-1 is resolved: the keyboard open path exists and the page copy is now
true. PROPOSAL-1 is addressed. NIT-1 unchanged and acceptable. One new
cosmetic NIT (NIT-2) and one non-blocking observation (OBS-1). All gates
independently re-run green with EXIT markers.

---

## 1. ERROR-1 resolution — end-to-end trace (source-verified)

Wiring traced in `showcase/src/pages/flow_editor.rs` at head `5270e9c`:

1. **Focusable surface:** the canvas wrapper div carries
   `id: "flow-editor-surface"`, `tabindex: "0"`, and a focus-visible ring
   (line ~437-444), wrapping the `Canvas`. The canvas is now keyboard-reachable.
2. **Keydown detection:** `onkeydown` on that div checks
   `ev.key() != Key::F10 || !ev.modifiers().contains(Modifiers::SHIFT)` and
   returns otherwise; matching events call `prevent_default()`. Other keys pass
   through untouched.
3. **`last_node` semantics:** the new `last_node` signal is set inside the
   shared helper `open_node_menu` (`last_node.set(Some(id))` *before* the
   `resolve_menu` check), so **every** right-click updates it — including the
   sink. Documented in the module doc comment, the helper doc comment, and the
   onkeydown-site comments.
4. **Before any right-click:** `last_node` is `None` → the handler sets the
   readout "Shift+F10 opens the menu of the last right-clicked node:
   right-click one first." and does **not** open. Requirement met.
5. **Open on keyboard path:** node looked up in a `nodes()` snapshot (stale-id
   guard with a "no longer exists" readout); surface client rect + viewport
   size fetched in one `document::eval` / `dioxus.send` round trip; anchor via
   `node_center_client`; then the shared `open_node_menu(..., keyboard: true)`.
6. **Sink empty-menu semantics hold on the keyboard path:** because the sink
   sets `last_node` and `open_node_menu` takes the `resolve_menu(...).is_none()`
   else-branch (close + `menu_node = None` + "No actions" readout), Shift+F10
   after right-clicking the sink shows the same readout and opens nothing.
   The `resolve_menu`-None rule is enforced in one place used by both paths.
7. **Copy is now true:** the page text describes exactly what is wired
   ("focus the canvas surface (Tab) and press Shift+F10 to open the menu of
   the last right-clicked node … does not open on either path"), and the usage
   snippet documents `node_center_client` + `place_menu`.

## 2. Anchor semantics

- **Choice coherent:** targeting the last right-clicked node mirrors the
  pointer path exactly (including sink no-menu behavior), needs no new canvas
  prop or node-selection concept, and is explicitly documented as a deliberate
  decision in the progress report and code comments.
- **Math sound:** `node_center_client = surface_origin + view.offset +
  world_center * view.scale` matches the library convention documented and
  implemented in `shadow-canvas/src/viewport.rs`
  ("World-to-screen transform: `screen = world * scale + offset`",
  `world_to_screen` applies scale then offset). Hand-verified both unit tests:
  rect (100,50,170,80) center world (185,90) → scale 2/offset (10,−5) →
  (380,175) → +origin (12,30) = (392,205) ✓; identity case (125,100)+(7,9) =
  (132,109) ✓.
- **Coordinate space consistent with the pointer path:** the canvas reports
  right-click coords via `ev.client_coordinates()` (client space,
  `shadow-canvas/src/canvas.rs:386`), and the rendered menu is
  `position: fixed` (`crate/scss/components/_context_menu.scss`), so client
  coordinates are the correct anchor space for both paths. `getBoundingClientRect`
  also yields client coordinates.

## 3. Library neutrality / diff scope

- `gemgit diff --stat 88bbba3..5270e9c`: exactly three files —
  `showcase/src/pages/flow_editor.rs` (+206/−23 region) and the two report
  files. `shadow-graph`, `shadow-canvas`, `crate` (shadow-design), SCSS, and
  all `Cargo.toml` files are **untouched** in the fix commit, so the round-1
  approved library surface (context_menu module, prelude exports, canvas prop,
  SCSS rule) is trivially intact.
- Full-PR diff `4f40710..5270e9c` remains the round-1 reviewed library scope
  plus this page-only fix; no consumer-specific semantics leaked into the
  crates (nothing new landed there at all).

## 4. place_menu consumption (PROPOSAL-1)

Both open paths route through the single `open_node_menu` helper, which:
- computes `place_menu(coords, menu_estimate(rows), viewport)` when the
  viewport size is readable (`browser_viewport()` via eval of
  `window.innerWidth/innerHeight`);
- keeps the **raw anchor unchanged** when the viewport cannot be read —
  prior behavior preserved;
- `place_menu` argument order matches the library signature
  `(anchor, menu_size, viewport_size)` verified in
  `shadow-graph/src/context_menu.rs:178`.
`menu_estimate` is a consumer-side estimate (216px width ≥ the component's
13rem=208px min-width, 32px/row + 14px padding) — clearly documented as an
estimate, monotonic in rows, unit tested.

## 5. Round-1 findings disposition

| Finding | Status |
|---|---|
| ERROR-1 (no keyboard path; false copy) | **RESOLVED** — wired end to end at showcase level; copy true (section 1). |
| PROPOSAL-1 (`place_menu` unconsumed) | **ADDRESSED** — both paths clamp via the shared helper (section 4). |
| NIT-1 (MenuNav vs JS parity) | Unchanged — acceptable; documented dual implementation risk remains for a future refactor. |

## 6. Gate verification (independent re-run)

Coder logs at `/tmp/t17-204r2-*.log` were inspected: they carry EXIT markers,
but (a) no log exists for the claimed `cargo test -p showcase --bin showcase`
gate, and (b) the check logs predate the final commit timestamp (18:32 vs
18:33:14), so all five gates were **re-run fresh against the clean tree at
`5270e9c`** (logs `/tmp/t17-204-review-*.log`, sequential, no lock contention):

| Gate | Result | Log |
|---|---|---|
| `cargo test -p shadow-graph` | EXIT 0 — **36 passed**, 0 failed | `/tmp/t17-204-review-test-graph.log` |
| `cargo clippy -p shadow-graph --all-targets -- -D warnings` | EXIT 0 — clean | `/tmp/t17-204-review-clippy.log` |
| `cargo test -p showcase --bin showcase` | EXIT 0 — **3 passed** (new helpers) | `/tmp/t17-204-review-test-showcase.log` |
| `cargo check -p showcase` | EXIT 0 — clean | `/tmp/t17-204-review-check-showcase.log` |
| `cargo check --workspace` | EXIT 0 — clean | `/tmp/t17-204-review-check-workspace.log` |

The earlier failed `t17-204r2-check-showcase-early.log` (EXIT 101, borrow
errors on `last_node`) shows the coder's intermediate state; the final state
compiles clean.

## 7. Acceptance criteria mapping (issue #204, both commits combined)

| Criterion | Status |
|---|---|
| Menu opens on right-click | MET (round 1, unchanged; now via shared helper) |
| Menu opens on keyboard | **MET** (round 2 — Shift+F10 on the focusable surface) |
| Actions optional, consumer-supplied | MET (unchanged) |
| Empty menu does not open | MET on both paths (single `resolve_menu` gate in the helper) |
| Unit tests for pure action model | MET (13 shadow-graph context-menu tests + 3 new page-helper tests) |
| Library neutrality / zero-config | MET — fix commit is page-only; round-1 neutrality holds |

## Findings (round 2)

### NIT-2 — stale `last_node` after node deletion (cosmetic)

- **Location:** `showcase/src/pages/flow_editor.rs` keyboard handler.
- **Observation:** when Shift+F10 targets a deleted node, the readout says
  "Node '…' no longer exists." but `last_node` keeps the stale id, so the same
  readout repeats until the next right-click. Handled safely (no panic, no
  open); purely a UX papercut. Optionally clear `last_node` in that branch.

### OBS-1 — estimate-based clamping is approximate; DOM behavior source-only

- `menu_estimate` (216×(32·rows+14)) can differ from the actual rendered menu
  size (row height/padding assumptions), so clamping may be off by a few
  pixels for very long/short menus. Acceptable for an estimate-based clamp;
  could be refined later by measuring after render if ever needed.
- As in round 1: the eval/`dioxus.send` round trips and signal reads inside
  `spawn`ed futures were verified by source reading only (consistent with the
  existing crate trigger pattern); no browser run performed (`dx serve`
  prohibited on port 4047).

## Checks performed

1. Full read of diff `88bbba3..5270e9c` (3 files) and of the changed regions
   in `flow_editor.rs` at head.
2. End-to-end keyboard-path trace (sections 1-2), including sink semantics and
   the pre-right-click case.
3. Anchor math verified against `viewport.rs` conventions and hand-computed
   against both unit tests; coordinate-space consistency with the pointer path
   (`client_coordinates` + `position: fixed`) confirmed.
4. Diff-scope check via `gemgit diff --stat` for library neutrality; full-PR
   stat `4f40710..5270e9c` reviewed for coherence.
5. `place_menu` signature and behavior re-checked in
   `shadow-graph/src/context_menu.rs`; consumption path confirmed in both
   open paths with raw-anchor fallback.
6. Fresh gate re-run (5 commands) with EXIT markers; coder logs audited.
7. PR #228 metadata via OpenConnector: open, head `5270e9cd643a`, base
   `4f40710f83`, mergeable.

## Uncertainty / limits

- DOM-side runtime behavior (focus ring on Tab, eval round trip, actual menu
  placement near edges) reviewed by source only — no browser run.
- `menu_estimate` fidelity vs. real rendered size not measured.
