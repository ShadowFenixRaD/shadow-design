# Issue #195 progress — canvas loop block widget with state ports

Branch: `graph/195-widget-loop`, based on `origin/graph/187-typed-ports`
(compliance-fixed typed-ports head `6f1cca6`).

## What landed

- `shadow-graph/src/loop_widget.rs` (new module, module-per-widget):
  - **State ports** (`LoopState`, `StateChannel`): the loop-state pattern
    (carried values in/out) as paired typed graph-model ports built with
    `Graph::add_typed_port` (typed-ports primitive from #187; `None` =
    untyped). Round-trip through the graph model incl. JSON serde tested.
  - **Body region**: reserved slot (`LoopBlock::body`) filled with
    `attach_body`; `wire_body` routes each state channel through the body
    node's free ports (state-in -> body-in, body-out -> state-out,
    deterministic, stops at missing/rejected ports).
  - **Break/continue exit markers**: dedicated widget ports with default
    labels `break`/`continue`, canonical `LoopBlock::exit_ports()` order
    `[break, continue]`. The fn-exit (#197) and panic (#198) widgets are
    NOT on this base (separate branches), so the markers are modeled
    self-contained in this module per the issue instructions.
  - **Library neutrality**: all options optional via `LoopOptions::default`;
    zero-config builds the plain loop block; nothing in existing modules
    changes; `lib.rs` gets one-line additions only (mod + prelude).
- Corpus `loops_state.rs` (Unfold corpus, found outside the repo) mapped in
  module docs and instantiated by tests: `sum_to` (one `total: u32` channel)
  and `countdown` (two channels `i: u32`, `out: Vec<u32>`).

## Tests

11 new tests (9 unit + 2 serde): zero-config block, state-port resolution,
exit-marker semantics, body-region wiring, partial wiring, shape check,
options-optional, corpus sum_to/countdown, options+block serde round trip,
graph-model state-port round trip.

## Gates (logs: /tmp/t18-195-*.log, each with EXIT marker)

- `cargo test -p shadow-graph --features serde` — 55 passed, EXIT=0
  (/tmp/t18-195-test.log)
- `cargo test -p shadow-graph` — 48 passed, EXIT=0
- `cargo clippy -p shadow-graph --all-targets -- -D warnings` — EXIT=0
- `cargo check --workspace` — EXIT=0
  (combined: /tmp/t18-195-gates.log; clippy also solo: /tmp/t18-195-clippy.log)
