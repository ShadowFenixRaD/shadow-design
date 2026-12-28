# Issue #190 progress — missing SCSS rules for emitted BEM classes (shadow-canvas)

Branch: graph/190-scss-bem (from origin/shadow-canvas-showcase @ 4f40710)
Worktree: /root/.openclaw/workspace/coordinator/wt/issue-190-scss

## Audit method

Grepped every `sd-*` string in `shadow-canvas/src/*.rs` (including format!/concat-built
class attributes) and compared against definitions in `shadow-canvas/scss/*.scss` and
`crate/scss/` (incl. `_utilities.scss`, `components/`). Also checked showcase/docs:
no missing class is defined anywhere else in the repo.

Note: `sd-arc-arrow-{id}` (arc.rs:159) and `sd-call-option-{name}` (call.rs:150) are
SVG/element **ids**, not BEM classes — excluded from the audit.

## Audit table (55 emitted classes; 45 already defined, 10 missing)

### Already defined (no action)

| Class family | Classes | Defined in |
|---|---|---|
| sd-arc | sd-arc, __path, __arrow, __merge, __label, --error, --fallback, --relief | scss/_arc.scss |
| sd-cable | sd-cable, --shared, --mutable, --auto, --conflict, __glyph | scss/_cable.scss |
| sd-call | __selector, __option, __topology, __error-exit, __panic, __fallback-merge | scss/_call.scss |
| sd-canvas | sd-canvas, --panning, __world, __arcs, __node | scss/main.scss |
| sd-node | sd-node, __header, __title, __sig, __chip, __ports, __exit, __methods, __methods--collapsed, __collapse, --impl, --lifetime-explicit, --lifetime-elided | scss/_node.scss |
| sd-port | sd-port, --left, --literal, --connection, __dot, __label, __label--empty | scss/_port.scss |

### Missing (10) — all get new rules, none removed

| Class | Emitted where | Action | Justification |
|---|---|---|---|
| sd-arc--value | arc.rs:31,171 (ArcStyle::Value default) | add explicit path/arrow color rule in _arc.scss | mirrors sibling --error/--fallback/--relief pattern; same colors as base defaults → zero behavior change, makes the default state an explicit hook |
| sd-port--right | port.rs:131,149 | add `flex-direction: row` in _port.scss | sibling of --left (row-reverse); explicit default direction, zero behavior change |
| sd-node--function | node.rs:135 | add rule in _node.scss | card-kind modifier; left accent border per kind so card families are visually distinguishable (was undefined → all cards identical) |
| sd-node--struct | struct_card.rs:67 | add rule in _node.scss | same as above |
| sd-node--enum | enum_card.rs:67 | add rule in _node.scss | same as above |
| sd-node--call | call.rs:194 | add rule in _node.scss | same as above |
| sd-call__option--question-mark | call.rs:56,161 | add inset underline color rule in _call.scss | ties segment to its topology color (error red, like the `?` error arc) |
| sd-call__option--explicit-match | call.rs:57,161 | add rule in _call.scss | same topology as question-mark → same error red |
| sd-call__option--unwrap-family | call.rs:58,161 | add rule in _call.scss | panic topology → warning amber (matches __panic marker color) |
| sd-call__option--fallback-family | call.rs:59,161 | add rule in _call.scss | fallback-merge topology → accent violet (matches __fallback-merge marker color) |

Removals: none. Every missing class is a live emission hook; adding rules is the
preferred path and keeps zero-config consumers reproducing prior geometry (the
arc/port rules are pure no-ops visually; node-kind and call-option rules add the
intended semantic visual states the issue asks for).

## Gate results

| Gate | Command | Result |
|---|---|---|
| check | `cargo check --workspace` | EXIT=0 (Finished dev profile, 5m04s) |
| clippy | `cargo clippy -p shadow-canvas --all-targets -- -D warnings` | EXIT=0, zero warnings (33.90s) |
| test | `cargo test -p shadow-canvas` | EXIT=0 — 69 passed / 0 failed (unit), 1 passed (integration), 1 passed / 1 ignored (doc) |

Logs: /tmp/t2-190-check.log, /tmp/t2-190-clippy.log, /tmp/t2-190-test.log.
No new Rust tests added: the change is SCSS-only and the crate's existing
convention tests only pure Rust logic (class strings, topology derivation).

## Uncertainty

- Node-kind accent colors and call-option underline colors are new visual states;
  exact hues chosen to match existing marker semantics (arc/port/marker tokens).
  Coordinator should eyeball the showcase demos as the issue requests.