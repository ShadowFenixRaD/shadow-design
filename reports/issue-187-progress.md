# Issue #187 Report - shadow-graph: Typed Ports and Connection Constraints

- Branch: `graph/187-typed-ports` (based on `4f40710`)
- Worktree: `/root/.openclaw/workspace/coordinator/wt/issue-187-typed-ports`
- Scope: `shadow-graph/` crate only (pure, headless-testable, zero consumer-specific semantics, zero changes to `shadow-canvas` or `showcase`)

## Summary

Added optional port type metadata (`GraphPort::port_type: String`) and a pure, model-level connection validation API (`Graph::can_connect`, `Graph::connect`, `ConnectionPolicy`, `ConnectionError`, `PrimitiveFamily`, `default_type_compatible`) inside `shadow-graph`, following layering rule D14. All new options have neutral defaults and existing call sites (`showcase/src/pages/graph_layout.rs`, tests, and legacy JSON payloads without `port_type`) continue working unchanged.

## Design Decisions & Rationale

1. **`GraphPort.port_type: String` (over a closed enum)**:
   - Aligns directly with `shadow-canvas` (`Port::port_type: String`, `Param::ty: String`, `Field::ty: String`, `is_simple_type(&str)`).
   - Preserves library neutrality: arbitrary host/language/custom types (`Vec<u8>`, `Parser<'a>`, user types) work with zero consumer-specific enums baked in.
   - `#[cfg_attr(feature = "serde", serde(default))]` defaults missing fields in legacy payloads to `""` (untyped).
2. **Backwards-compatible constructors**:
   - `Graph::add_port` retains its existing 4-argument signature and delegates to `add_typed_port(..., "")`.
   - `Graph::add_typed_port` adds the explicit `port_type: &str` parameter for typed callers.
   - Zero existing call sites outside `shadow-graph` had to be modified.
3. **Pure validation entry point + mutating helper**:
   - `Graph::can_connect(&self, from: PortId, to: PortId, style: EdgeStyle, policy: &ConnectionPolicy) -> Result<EdgeId, ConnectionError>` validates without mutating and returns the next monotonic `EdgeId` that `Graph::connect` would allocate.
   - `Graph::connect(&mut self, from, to, style, policy) -> Result<EdgeId, ConnectionError>` runs `can_connect` and inserts the edge only on `Ok`.
   - Existing `Graph::add_edge` remains untouched for raw/legacy insertion (e.g. untyped tests or direct compiler-sourced edge insertion).
4. **Rule evaluation order in `validate_connection`**:
   1. `UnknownPort` (both endpoints must exist)
   2. `InvalidDirection` (`from.side == PortSide::Right && to.side == PortSide::Left`)
   3. `SelfConnection` (`from.node != to.node`)
   4. `DuplicateEdge` (no existing edge with identical `(from, to)`, regardless of style)
   5. `DisallowedStyle` (`style` must appear in `policy.allowed_styles`)
   6. `IncompatibleTypes` (`policy.is_type_compatible(&from.port_type, &to.port_type)`)
   7. `MaxOutgoingExceeded` (if `policy.max_out == Some(n)` and current outgoing count >= `n`)
   8. `MaxIncomingExceeded` (if `policy.max_in == Some(n)` and current incoming count >= `n`)
   9. `CycleNotAllowed` (if `!policy.allow_cycles` and `from_node` is reachable from `to_node` via iterative DFS)
5. **Primitive compatibility table**:
   - `primitive_family(&str)` matches the exact scalar type names recognized by `shadow_canvas::port::is_simple_type`:
     - `Integer`: `i8`, `i16`, `i32`, `i64`, `i128`, `isize`, `int`, `u8`, `u16`, `u32`, `u64`, `u128`, `usize`, `uint`
     - `Float`: `f32`, `f64`, `float`, `double`
     - `Bool`: `bool`
     - `Char`: `char`
     - `String`: `str`, `&str`, `String`, `string`, `text`
   - `default_type_compatible(from, to)` trims whitespace, returns `true` when either side is empty (zero-config untyped backwards compatibility), when trimmed names match exactly, or when both belong to the same `PrimitiveFamily`; otherwise returns `false`.
   - Callers can override with any closure via `ConnectionPolicy::with_type_compat`.
6. **Library neutrality & `ConnectionPolicy` defaults**:
   - `max_out: None` (unlimited outgoing fan-out)
   - `max_in: None` (unlimited incoming fan-in / merge points; callers wanting single-input value semantics pass `with_max_in(Some(1))`)
   - `allow_cycles: true` (cyclic graphs such as loop state remain valid by default)
   - `allowed_styles: DEFAULT_ALLOWED_STYLES.to_vec()` (`Value`, `Error`, `Fallback`, `Relief`; `Cable` excluded by default per issue #187 EdgeStyle gating; compiler-sourced imports can pass `with_allowed_styles(EdgeStyle::ALL)` or use `Graph::add_edge`)
   - `type_compat: None` (uses `default_type_compatible`)

## Public API Additions & Changes

### `shadow-graph/src/constraint.rs` (new module, re-exported in `prelude`)
- `pub const DEFAULT_ALLOWED_STYLES: [EdgeStyle; 4]`
- `pub type TypeCompatFn = Arc<dyn Fn(&str, &str) -> bool + Send + Sync>`
- `pub enum PrimitiveFamily { Integer, Float, Bool, Char, String }`
- `pub fn primitive_family(t: &str) -> Option<PrimitiveFamily>`
- `pub fn default_type_compatible(from_type: &str, to_type: &str) -> bool`
- `pub struct ConnectionPolicy` (`Default`, `Clone`, `Debug`) with fields `max_out`, `max_in`, `allow_cycles`, `allowed_styles`, `type_compat` and methods `new`, `with_max_out`, `with_max_in`, `with_allow_cycles`, `with_allowed_styles`, `with_type_compat`, `is_type_compatible`, `is_style_allowed`
- `pub enum ConnectionError` (`Debug`, `Clone`, `PartialEq`, `Eq`, `Display`, `Error`, optional `serde`) with variants:
  - `UnknownPort { port }`
  - `InvalidDirection { from, from_side, to, to_side }`
  - `SelfConnection { node, from, to }`
  - `DuplicateEdge { from, to, existing }`
  - `DisallowedStyle { from, to, style, allowed_styles }`
  - `IncompatibleTypes { from, from_type, to, to_type }`
  - `MaxOutgoingExceeded { from, current, max_out }`
  - `MaxIncomingExceeded { to, current, max_in }`
  - `CycleNotAllowed { from, to, from_node, to_node }`

### `shadow-graph/src/model.rs`
- Added `#[cfg_attr(feature = "serde", serde(default))] pub port_type: String` to `GraphPort`.
- Kept `Graph::add_port` (4 args, sets `port_type = ""`).
- Added `Graph::add_typed_port(&mut self, node, side, label, kind, port_type: &str) -> Option<PortId>`.
- Added `Graph::can_connect(&self, from, to, style, policy) -> Result<EdgeId, ConnectionError>`.
- Added `Graph::connect(&mut self, from, to, style, policy) -> Result<EdgeId, ConnectionError>`.

### `shadow-graph/src/canvas_bridge.rs`
- `project_card` now threads `port_type` into:
  - `FunctionCard.params[i].ty`
  - `FunctionCard.ret` (uses `port_type` when non-empty, otherwise falls back to `label` for untyped compatibility)
  - `StructCard.fields[i].ty`
  - `EnumCard.variants[i].payload` (`Some(port_type)` when non-empty, else `None`)

### `shadow-graph/src/lib.rs`
- Added `pub mod constraint;`.
- Re-exported `default_type_compatible`, `primitive_family`, `ConnectionError`, `ConnectionPolicy`, `PrimitiveFamily`, `TypeCompatFn`, `DEFAULT_ALLOWED_STYLES` in `shadow_graph::prelude`.
- Added serde tests `typed_ports_round_trip_through_json` and `legacy_graph_json_without_port_type_deserializes`.

### `shadow-graph/src/layout.rs`
- Formatting-only line wraps in two unit tests introduced when `rustfmt --edition 2021` followed `pub mod layout;` from `lib.rs`. No logic changes; deterministic layout untouched.

## Verification Gates

| Command | Result |
| --- | --- |
| `cargo test -p shadow-graph` | PASS (37 passed, 0 failed) |
| `cargo test -p shadow-graph --features serde` | PASS (41 passed, 0 failed) |
| `cargo clippy -p shadow-graph --all-targets -- -D warnings` | PASS (0 warnings, 0 errors) |
| `cargo clippy -p shadow-graph --features serde --all-targets -- -D warnings` | PASS (0 warnings, 0 errors) |
| `rustfmt --edition 2021 --check shadow-graph/src/*.rs` | PASS |
| `cargo test -p shadow-design` | PASS (all unit, integration, and doc tests passed; 0 failed) |
| `cargo check --workspace` | PASS (exit 0) |
| ASCII cleanliness check on modified/new source files | PASS (0 non-ASCII bytes) |

## Commit Notes

Committed locally on `graph/187-typed-ports` using `/usr/local/bin/gemgit` as `Gemini <gemini@mail.shadowfenix.net>` (no push performed).

---

# Round 2 - Spec Compliance Fixes (issue #187 comment 3922)

Round-1 delivery passed review but deviated from Christian's design
correction (issue #187 comment id 3922) in three places. This round aligns
the implementation with the authoritative spec: the library provides the
MECHANISM, every non-structural rule is OPT-IN, and defaults are fully
permissive.

## What Changed Per Item

### 1. `GraphPort.port_type: Option<String>` (was `String` with `""` = untyped)
- Field is now `Option<String>`; `None` means untyped.
- Serde: `#[serde(default, skip_serializing_if = "Option::is_none")]`, accepting
  BOTH a missing field (legacy payloads) AND explicit `null`
  (serde maps `null` to `None` for `Option`), and omits the field entirely
  when untyped.
- `Graph::add_port` delegates with `None`; `Graph::add_typed_port` now takes
  `port_type: Option<&str>`.
- Tests adjusted: `add_port_requires_existing_node` asserts `None`;
  `legacy_graph_json_without_port_type_deserializes` extended with a second
  port carrying explicit `"port_type": null` (both deserialize to `None`);
  new `untyped_ports_omit_port_type_on_serialize` proves the field is not
  emitted for untyped ports and round-trips.

### 2. Direction is now opt-in (`enforce_direction`, default `false`)
- `ConnectionPolicy` gains `pub enforce_direction: bool`, default `false`;
  builder `with_enforce_direction(bool)`.
- The Right->Left rule in `validate_connection` runs only when
  `policy.enforce_direction` is true AND a policy is present.
- Tests: existing `direction_must_be_right_to_left` now uses
  `.with_enforce_direction(true)` and still passes unchanged in its
  assertions; new `direction_is_opt_in_and_defaults_to_off` proves the
  default policy (and `None` policy) allows Left->Right.

### 3. Style gating is never baked into defaults
- `allowed_styles` changed from `Vec<EdgeStyle>` (default excluded `Cable`)
  to `Option<Vec<EdgeStyle>>` with `None` = NO style gating (all styles
  allowed, including `Cable`). Gating is active only when a consumer
  explicitly supplies an allow-list via `with_allowed_styles`.
- `DEFAULT_ALLOWED_STYLES` constant REMOVED (and its prelude re-export):
  a named default that excluded `Cable` was exactly the baked-in consumer
  semantics the spec forbids. Consumers express their own gating by
  setting `allowed_styles` explicitly.
- `is_style_allowed` returns `true` when no allow-list is set.
- Tests: `edge_style_gating_excludes_cable_by_default` replaced by
  `style_gating_is_opt_in_and_defaults_to_no_gating` (default allows every
  style incl. Cable; explicit allow-list rejects Cable with
  `DisallowedStyle`; `None` policy gates nothing).

### `can_connect` signature: `policy: Option<&ConnectionPolicy>` (chosen)
`Graph::can_connect` and `Graph::connect` now take
`Option<&ConnectionPolicy>` instead of a required `&ConnectionPolicy`.
Justification: the spec names `Option<&ConnectionPolicy>` first; an
explicit `None` makes "structural rules only" visible at every call site
instead of relying on callers remembering that defaults happen to be
permissive; and it keeps any future policy field from silently changing
zero-config behavior, at zero ergonomic cost (`Some(&policy)` is trivial).

### Structural rules remain unconditional (confirmed)
In `validate_connection` the structural rules run FIRST and regardless of
policy: port existence (`UnknownPort`), no self-connection
(`SelfConnection`), no duplicate port pair (`DuplicateEdge`). With
`policy == None` validation returns success immediately after those three.
Enforced even with no policy in tests (`unknown_port_is_rejected`,
`self_connection_is_rejected`,
`duplicate_port_pair_is_rejected_regardless_of_style` each assert the
`None`-policy case).

### Type compatibility gating (spec detail)
The type check now only runs when BOTH ports carry a type (new private
`check_type_compat` helper); a custom predicate never sees untyped ports.
Covered by the new both-typed-gating assertions in
`incompatible_types_and_custom_predicate`.

## Neutrality Test (mandatory regression proof)
`neutrality_untyped_left_to_right_cable_is_allowed_by_default`
(constraint.rs): default policy + untyped ports + Left->Right + `Cable`
style => `can_connect` returns `Ok(EdgeId(0))`, `connect` inserts, and the
same verdict holds with `None` policy. PASSES (part of the 39/44-test
runs below).

## Round-2 Gate Results (sequential, plain cargo)

| Command | Result | Exit code |
| --- | --- | --- |
| `cargo test -p shadow-graph` | PASS (39 passed, 0 failed) | 0 |
| `cargo test -p shadow-graph --features serde` | PASS (44 passed, 0 failed) | 0 |
| `cargo clippy -p shadow-graph --all-targets -- -D warnings` | PASS (0 warnings) | 0 |
| `cargo check -p shadow-canvas` | PASS | 0 |
| `cargo check -p showcase` | PASS | 0 |
| `cargo fmt -p shadow-graph -- --check` | PASS (after fmt) | 0 |
| ASCII cleanliness of modified sources | PASS (0 non-ASCII bytes) | - |

Consumers: `showcase` uses only `add_port`/`add_edge` and needed no change;
`shadow-canvas` is untouched (its own `port_type` fields are unrelated).
`canvas_bridge` call sites adjusted minimally for the `Option` type change
(`unwrap_or_default` for card `ty` slots, label fallback for `ret`,
`filter` for enum payload).

## Commit Notes
Round-2 committed on `graph/187-typed-ports` using `/usr/local/bin/gemgit`
as `Gemini <gemini@mail.shadowfenix.net>` and pushed to `origin`.
