# Issue #188 Progress — flow-editor adoption of typed ports + connection constraints

- Branch: `graph/188-flow-constraints` (cut from `7866086` = origin/graph/187-typed-ports)
- Worktree: `/root/.openclaw/workspace/coordinator/wt/issue-188-flow-constraints`
- Scope: showcase flow-editor page only (`showcase/src/pages/flow_editor.rs`); shadow-graph untouched (its typed-ports API from #187/#220 is the contract).

## Status log

- [x] Read issue #188 via OpenConnector (gitea.get_issue). Acceptance contract:
  1. Page creates real shadow-graph ports with types; every connection attempt goes through crate-level validation (no ad-hoc page checks).
  2. Visual rejection feedback: incompatible ports dim while a connection is pending; rejections show reason in the readout line.
  3. Policy demo: value input accepts one cable, merge input accepts many, type-incompatibility rejection visible.
  4. All constraint logic stays in shadow-graph; page renders states/messages only (D14).
- [x] Explored shadow-graph API at 7866086: `Graph::add_typed_port`, `Graph::can_connect`, `Graph::connect`, `ConnectionPolicy` (builder: with_max_in/out/allow_cycles/allowed_styles/type_compat), `ConnectionError` (9 variants), `canvas_bridge::project_edge` routing.
- [x] Implemented page rewrite (`showcase/src/pages/flow_editor.rs`, single file; shadow-graph untouched).

## Design plan

- Page state: `FlowDemo { graph: Graph, port_types: Vec<String> (index = PortId), value_inputs: Vec<PortId> }` in one signal; `pending: Option<PortId>` and `readout: String` stay separate signals.
- Demo graph (deterministic `build_demo(positions)` builder, unit-tested): Source(outs count:i32, index:i32, label:string), Process(in value:i32 single / out flag:bool), Merge(in sum:i32 multi), Sink(in text:string single). Seed edge Source.count -> Process.value inserted via `Graph::connect` (validated API, not raw `add_edge`).
- Policies are consumer configuration of the library API: value-input ports validated with `ConnectionPolicy::default().with_max_in(Some(1))`; all other ports with default policy (unlimited fan-in = merge points). Style: `EdgeStyle::Value` for all user-created edges (allowed by defaults; edge stroke color mapped from `EdgeStyle::arc_style()`).
- Second click calls `graph.connect(...)` via `FlowDemo::try_connect`; on `Err(ConnectionError)` map variant to friendly readout text (`rejection_reason`). Match arms bind only stable fields (PortId/NodeId/usize/EdgeId); type names come from the page-side `port_types` mirror, never from `GraphPort::port_type` or `ConnectionError::IncompatibleTypes` string fields. On rejection the armed port stays armed so another target can be tried.
- Pending-state dimming: for each in-port, `graph.can_connect(from, to, EdgeStyle::Value, policy_for(to))`; Err -> dimmed dot (opacity 0.3, not-allowed cursor) but still clickable so the rejection reason is shown. Port type annotations rendered next to every dot.
- Existing behavior preserved: drag re-routes live, click-cable removes edge (`remove_edge`), empty-canvas click cancels, reset-connections rebuilds the demo keeping dragged positions.
- No new sd- CSS classes emitted (inline styles only, consistent with existing page pattern) -> no SCSS changes needed.

## Reconciliation risk vs in-flight #187 fix round

The sibling fix round changes `GraphPort::port_type` to `Option<String>`, makes direction gating opt-in, and removes style gating from defaults. Mitigations in this page code:
- Never reads `GraphPort::port_type` back (types mirrored in `port_types` at build time); node titles and port labels come from stable `GraphNode::title` / `GraphPort::label` fields.
- `ConnectionError` matches use `..` patterns and avoid the `from_type`/`to_type: String` fields; unit tests also obtain the `IncompatibleTypes` case from `can_connect` instead of hand-constructing its payload fields.
- Uses only `ConnectionPolicy::default()` + `with_max_in` and `EdgeStyle::Value`, which survive all three changes.
- Residual risk: if the fix round renames/re-signatures `can_connect`/`connect`/`ConnectionPolicy::with_max_in` (none of the announced changes touch them), this page needs a small reconcile pass.

## API usage summary

- `Graph::add_node` / `node_mut` (positions/sizes) / `add_typed_port` for the demo topology.
- `Graph::can_connect(from, to, EdgeStyle::Value, &policy)` for pending-state dimming.
- `Graph::connect(...)` for every accepted connection incl. the seed edge.
- `Graph::remove_edge` for click-to-remove.
- `ConnectionPolicy::default()` and `.with_max_in(Some(1))` (value inputs vs merge points).
- All 9 `ConnectionError` variants mapped to readout messages in `rejection_reason`.

## Acceptance mapping (issue #188)

1. Real shadow-graph ports with types + crate-level validation: done (`FlowDemo.graph`, seed via `connect`, zero ad-hoc page checks remain).
2. Visual rejection feedback: dimming while armed + readout reasons mapped from typed variants: done.
3. Policy demo: value input one cable (Process.value, Sink.text), merge input many (Merge.sum), type incompatibility (Process.flag bool vs Sink.text string / Merge.sum i32): done.
4. Constraint logic stays in shadow-graph; page renders states/messages only (D14): done (no shadow-graph changes).
Acceptance criteria: incompatible typed ports refused with feedback (test `incompatible_types_are_refused_with_readable_reason`); port limit refused with feedback (test `value_input_refuses_a_second_cable_with_typed_error`); drag/reroute/remove behavior unchanged (same Canvas/route/arc_path pipeline, endpoints now port positions); showcase builds clean.

## Gates (all exit 0)

- `cargo test -p shadow-graph`: 37 passed, 0 failed.
- `cargo clippy -p shadow-graph --all-targets -- -D warnings`: clean, exit 0.
- `cargo check --workspace`: clean, exit 0.
- `cargo check -p showcase`: clean, exit 0 (no warnings).
- `cargo test -p showcase flow_editor` (bonus, not required): 9 passed, 0 failed.

## Commit / push

- Commit `c8cf630` — feat(showcase): flow editor adopts typed ports and connection constraints (#188), on branch `graph/188-flow-constraints` (based on 7866086).
- Pushed to `origin/graph/188-flow-constraints` via gemgit (exit 0). Coordinator handles PR + comments + review.

## Reconciliation with graph/187-typed-ports compliance round (6f1cca6)

While the adoption was built on the pre-fix API (7866086), the sibling compliance fix round landed on `graph/187-typed-ports` as commit `6f1cca6` (pushed, approve-reviewed). Merged into `graph/188-flow-constraints` via gemgit — **clean merge, no conflicts** (the adoption page is showcase-only; all shadow-graph changes came wholesale from the typed-ports side).

### API changes from the fix round and adaptations in `showcase/src/pages/flow_editor.rs`

- `Graph::can_connect` and `Graph::connect` now take `policy: Option<&ConnectionPolicy>`.
  - `FlowDemo::can_connect` and `FlowDemo::try_connect`: bind `self.policy_for(to)` to a local and pass `Some(&policy)`. The page intentionally builds a per-target policy (single-cable for value inputs, neutral default elsewhere), so `Some` preserves behavior exactly.
- `GraphPort::port_type` is now `Option<String>`. Verified the page never reads it back: it mirrors types at build time into `port_types: Vec<String>` (see the comment at the `FlowDemo` struct); only the builder changed.
- `ConnectionPolicy`: gained `enforce_direction: bool` (default false) and `allowed_styles: Option<Vec<EdgeStyle>>` (default `None` = all styles allowed); `DEFAULT_ALLOWED_STYLES` removed. The page uses only `default()` and `.with_max_in(Some(1))`, both unchanged and still compiling; `EdgeStyle::Value` remains allowed by default, so semantics are identical.
- `add_typed_port` now takes `Option<String>` for the type: wrapped the builder argument in `Some(p.ty)`.
- Updated the displayed usage snippet to the new `Some(&policy)` call shape (docs text only).
- `rejection_reason` already maps all 9 current `ConnectionError` variants including `DisallowedStyle` (it can no longer trigger from this page since value styles are always allowed by default); no change needed. Structural rules unchanged; type compatibility still only runs when both ports carry types.

### Re-run gates (all exit 0)

- `cargo test -p shadow-graph`: 39 passed, 0 failed (`GATE1_EXIT=0`, /tmp/t15-188r2-gate1.log).
- `cargo test -p showcase flow_editor`: 9 passed, 0 failed (`GATE2_EXIT=0`, /tmp/t15-188r2-gate2.log; first attempt failed only on the `add_typed_port` signature, fixed, then green).
- `cargo clippy -p shadow-graph --all-targets -- -D warnings`: clean (`GATE3_EXIT=0`).
- `cargo check -p showcase`: clean (`GATE4_EXIT=0`).
- `cargo check --workspace`: clean (`GATE5_EXIT=0`).

Residual uncertainty: none identified — merge was conflict-free, the only compile break was the builder's `add_typed_port` argument, and all tests/gates re-passed.
