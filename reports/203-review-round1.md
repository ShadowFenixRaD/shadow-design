# Review round 1 — issue #203: node inspector panel

- **Artifact**: commit `dbfd0e4` (branch `graph/203-widget-inspector`), PR #231
- **Diff reviewed**: `4f40710..dbfd0e4` — 3 files, +695/−0 (`shadow-graph/src/inspector.rs` new, one-line `lib.rs` module addition, showcase `graph_layout.rs` inspector section)
- **Base verified**: `4f40710` is the tip of `origin/shadow-canvas-showcase` and the direct parent of `dbfd0e4`; PR head/base match (`4f40710` / `dbfd0e4`). No typed-ports commits leaked in.
- **Reviewer**: reviewer subagent, 2026-12-28. Read-only review; no code modified.

## Verdict: **APPROVE**

All acceptance criteria verified; all gates independently re-run and green. Three NITs below, none blocking.

## Acceptance verification

### 1. Selects from graph data, no own state duplication — PASS
`resolve_selection` is a pure projection over `&[N]` with a consumer-owned `Option<N::Id>`; `inspect_model` composes resolve + extract with no stored state. The showcase panel recomputes `inspection` from the graph signal on every render (`selected().and_then(|id| inspect_model(&g, ...))`); the panel component receives data by props only.

### 2. Renders kind/ports/connections — PASS
`extract_inspection` covers `kind`, `title`, `ports: Vec<PortRow>`, `connections: Vec<ConnectionRow>`. Self-loop case handled: `inspect_connections` checks both `edge.from` and `edge.to` ownership, so a self-loop reports both ends; covered by `self_loop_reports_both_ends` (asserts Outgoing + Incoming rows, both peer resolutions). Inbound direction covered by `incoming_side_reports_the_peer_of_an_inbound_edge`.

### 3. Edit slots optional — PASS
- `InspectableNode` is generic over the node type and over a consumer-chosen `Id` (`type Id: Copy + Eq + Debug`). The test `DummyNode` genuinely exercises a foreign type: it is defined in the test module with `Id = u8`, no `Graph`/`GraphNode` references, and implements the trait externally — it cannot be produced by crate types, so it proves genericity rather than a second local variant.
- `eligible_slots`: node-level (empty `ports`) always applies; port-level applies on row-id intersection. Both filtering directions tested in `eligible_slots_filters_node_and_port_level_specs` (match, miss, and node-level cases).
- Slot content is consumer-supplied: `EditSlot` carries only id + port ids; content lives in the showcase's `InspectorSlot { spec, content: Element }` and is projected into port rows as `Option<Element>`. The library has no dioxus dependency (`shadow-graph/Cargo.toml`: only `shadow-canvas` + optional `serde`), so no content types can leak into the crate API.
- Zero slots: `zero_slots_means_read_only_view` test plus `#[props(default)] slots` default in the panel; with an empty slot list the component renders the same read-only view with no behavioral branch beyond rendering.

### 4. Genericity + neutrality checklist — PASS
- Library API ships only the `ModelNode` adapter over the crate's own `Graph`; all row types are plain strings/ids. No consumer-specific concrete type in the public API.
- D14 layering: `crate/Cargo.toml` (shadow-design) has no `shadow-graph` dependency; presentation is composed on the showcase page (`NodeInspectorPanel` in `graph_layout.rs`), matching the layering rationale. Note: sibling #194 (`fcb564a`) ships only the shadow-graph module on this base — no showcase composition exists to diff against, so the convention check reduces to the layering pattern, which is followed.
- Demo port-level slot hardcodes port id `"1"` only in the showcase demo, on demo data: `PortId` allocation is monotonic from 0 and `src` is the first port added in `build_demo_graph`, so `"1"` = `Tok` of `parse` deterministically. `inspector.rs` never references the literal; library tests derive port ids dynamically (`insp.ports[0].id`). No library behavior depends on it.

### 5. Scope — PASS
`lib.rs` diff is exactly one line (`pub mod inspector;`). No other library module touched. Showcase change confined to the inspector DemoSection plus its supporting imports/signal/slot definitions in the same file. No path deps outside the workspace added.

### 6. PartialEq on InspectorSlot — PASS
`#[derive(Clone, PartialEq)]` matches the existing convention for prop structs in this codebase (`showcase/src/pages/menubar.rs`, `crate/src/accordion`, `radio`, `tabs`, etc.) and dioxus 0.7 props require `PartialEq`; `Element` satisfies it on this base (workspace check green with the derive in place). `Option<Element>` props convention already present (`reactive_hooks.rs` `header_action`).

### 7. Gates — PASS (independently re-run)
Coder logs `/tmp/t18-203-{test,clippy,check}.log` are plausible but do not record their command lines, so all three were re-run sequentially in the review worktree:

| Gate | Result | Log |
|---|---|---|
| `cargo test -p shadow-graph` | 32 passed, 0 failed (8 inspector tests green) | `/tmp/t19-203-review-test.log`, EXIT=0 |
| `cargo clippy -p shadow-graph --all-targets -- -D warnings` | clean | `/tmp/t19-203-review-clippy.log`, EXIT=0 |
| `cargo check --workspace` | clean | `/tmp/t19-203-review-check.log`, EXIT=0 |

## Findings

### Blocking (ERROR)
None.

### Non-blocking (NIT)
1. **NIT — first-node-level-slot-only rendering** (`showcase/src/pages/graph_layout.rs`, `NodeInspectorPanel`): if a consumer supplies multiple eligible node-level slots, only the first one's content renders (`find`). The library correctly returns all eligible specs; the panel silently drops the rest. Acceptable for the demo; a comment or render-all would be clearer for consumers.
2. **NIT — panel internals use raw styled divs** rather than shadow-design components (issue text says "presentation via shadow-design components"). The page itself uses `Button`/`DemoSection` from the prelude and the styling is consistent with the page; consistent with how sibling sections are built, so informational only.
3. **NIT — indirection in slot matching**: the panel maps eligible specs to id strings then re-searches the original slots by id. Works (ids are consumer-stable), but matching on the returned `&EditSlot` refs directly would be simpler.

## Checks performed / limits
- Direct diff and source reading of all three changed files; graph model API (`port_node`, `port`, monotonic id allocation) read to confirm adapter correctness and the demo `"1"` claim.
- Branch topology via `gemgit` (parent = origin tip; remote branch verified by requester).
- PR #231 metadata via Forgejo (base `4f40710`, head `dbfd0e4`, open).
- Gates re-run locally in the review worktree (read-only; builds only).
- Not verified: browser rendering of the showcase page (no `dx serve` allowed, port 4047 in use by another track); compilation of the showcase page beyond `cargo check --workspace`.
