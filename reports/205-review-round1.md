# Review — issue #205 round 1: marquee selection + multi-select

- Commit: fcbaa82 (branch graph/205-selection, HEAD == origin, PR #219 head verified = fcbaa82, base shadow-canvas-showcase, state open)
- Reviewer: reviewer subagent (round 1), 2026-12-28
- Scope: read-only code review + independent probes; write scope = this report + Forgejo comments.

## Verdict: APPROVE

No blocking defects found. All acceptance criteria of issue #205 are met and
independently verified. Findings below are NITs only.

## Acceptance criteria check (issue #205)

| Criterion | Status | Evidence |
|---|---|---|
| Marquee selects intersecting nodes under current transform | PASS | `selection.rs::marquee_world_rect` maps both drag endpoints through `ViewTransform::screen_to_world`, normalizes via min/abs; canvas applies it with the live `view` signal at release. Probes 1/2/2b (below) confirm exact math incl. under scale+offset. |
| Selected-set API | PASS | Controlled `selected: Vec<String>` prop, `on_selection_change` callback with merged set, pure `apply_selection_mode` (Replace/Add/Toggle), all exported in `prelude`. |
| Events emitted | PASS | `on_selection_change` fired in `on_surface_up` on pointerup only; zero-config default `None` is inert. |
| Unit tests for intersection math | PASS | 14 new tests in `selection.rs` (transforms, inverted drags, degenerate drags, edge/corner intersections, symmetry, zoom-consistent select, all 3 modes + default). Gate log confirms 83 lib tests, 0 failed. |
| Library neutrality: all options optional, zero-config = prior behavior | PASS | Diff inspection: marquee branch guarded by `if marquee_selection && ev.modifiers().shift()` — unreachable when off; `selected` empty renders no `--selected` class; marquee div only rendered while `marquee_active`; pointerup handler replaces `on_surface_release` on that one event with identical clear behavior when the tool is off. No consumer semantics in the crate API. |

## Independent probes (not trusting coder tests; standalone rustc probe of verbatim math, /tmp/probe205)

Hand-computed with non-trivial transform offset (50,30) scale 2:

1. **Forward drag** screen (100,90)→(250,290): screen_to_world gives
   (100−50)/2, (90−30)/2 = **(25,30)** and (250−50)/2, (290−30)/2 = **(100,130)**.
   Normalized rect = **(x=25, y=30, w=75, h=100)** — code output matches exactly. PASS
2. **Inverted drag** (250,290)→(100,90) yields the identical rect. PASS
3. **Y-orientation check** (the flip risk): nodes are rendered as CSS left/top in
   world units inside the world layer transformed by `translate(offset) scale(scale)`,
   and `ViewTransform` has no y negation on either axis — world y grows downward
   exactly like screen/CSS y, so the same `screen_to_world` used for the marquee is
   consistent with the render transform. Orientation probe: with the marquee above,
   a node whose screen-y band is entirely above the marquee → NOT selected; below →
   NOT selected; a node crossing the marquee's top edge (screen 50..110 vs marquee
   90..290) → selected. Result `[band]` as expected — no inverted-y flip. PASS
4. **rects_intersect semantics**: edge-touch (x=100 vs marquee 0..100) inclusive;
   corner-touch inclusive; gap 100.1 excluded; zero-area point rect hits contained
   rects only; zero-area line touching an edge hits. All match the documented
   "edges and corners inclusive, degenerate rects behave as closed bounds". PASS
5. **Order preservation**: input z, a, m, miss → output `[z, a, m]`, misses dropped,
   input order kept. PASS

## Handler-split scrutiny (the requested deep check)

The split is **sound**, and the feared failure mode does not exist because of a
premise error in the concern:

- `on_surface_release` (state-clearing) is attached **only** to `pointerleave` and
  `pointercancel`. `on_surface_up` (the applier) is attached **only** to
  `pointerup`. They never run for the same event, so there is no ordering
  question on pointerup.
- Even in a hypothetical both-run scenario there is no data hazard:
  `on_surface_up` **reads** `marquee_active`/`marquee_start`/`marquee_end` first,
  writes `marquee_active=false` before computing, and clears `panning`/`dragging_node`
  last; `on_surface_release` touches only the three booleans/flags, never the
  endpoint coordinates, and never applies selection. The disjoint fields plus the
  read-before-clear order make a wipe impossible.
- The applier captures a by-value `(id, Rect)` snapshot of nodes per render —
  nodes cannot change mid-drag (a marquee drag clears `dragging_node` at
  activation), so the snapshot cannot go stale.
- **Stale rect after leave/cancel**: `on_surface_release` clears `marquee_active`;
  the applier is guarded by `if *marquee_active.read()`, and the marquee div renders
  only while active. Leftover `marquee_start`/`marquee_end` values are inert
  (never read while inactive) and overwritten at the next activation. No stale rect
  can render or apply. PASS
- **Precedence**: node `onpointerdown` calls `ev.stop_propagation()` as its first
  statement (pre-existing, unchanged by this commit), so the surface handler never
  sees node pointerdowns — **Shift+drag starting on a node drags the node, not a
  marquee**, exactly as claimed. Plain surface drags pan; marquee requires Shift.
  PASS
- Endpoints are surface-local (page − captured surface origin), consistent with the
  #182 origin contract; the marquee div renders in the untransformed root layer,
  screen-space pixel-exact. PASS

## Zero-config verification (diff inspection)

With `marquee_selection=false`: the activation branch is dead code (guard first);
pointerup handler behavior on a normal drag is identical to the old
`on_surface_release` (clears panning + dragging); no extra classes; no marquee div.
Empty `selected` never adds `sd-canvas__node--selected`. PASS

## #190 convention / scss

`_selection.scss` defines rules for all three emitted classes
(`.sd-canvas--marquee`, `.sd-canvas__marquee`, `.sd-canvas__node--selected`),
registered via `@use "selection"` in `main.scss`; colors only via `--sd-*` tokens
with literal fallbacks; inside the `sd-components` layer. `sd-canvas--panning` and
base `.sd-canvas` pre-exist. PASS

## Gate logs

- `/tmp/t205-test.log`: `test result: ok. 83 passed; 0 failed` (lib) + perf 1 passed
  + doctests 1 passed/1 ignored — matches the claimed counts.
- `/tmp/t205-clippy.log`: finished clean, zero warning/error lines.
- `/tmp/t205-check.log`: showcase finished clean.
- No re-run needed: content is internally consistent and nothing looked off.
- NIT: logs contain cargo output but no explicit `EXIT=` marker or command-line
  header, so the exact flags (e.g. `-D warnings`) cannot be confirmed from the log
  alone; the absence of any warning lines plus the clean finish is consistent with
  the claim.

## NITs (non-blocking)

1. Mouse marquee drags that leave the surface are cancelled by `pointerleave`
   (no pointer capture). This matches the documented contract ("leave clears
   without applying") but users dragging fast outside the canvas will lose the
   selection silently; a `setPointerCapture` or a hint would be a possible future
   refinement.
2. `apply_selection_mode` Add/Toggle are O(n·m) on `contains`/`any`; irrelevant at
   canvas node counts, noted only for completeness of the pure-module record.
3. Test comment in `marquee_select_picks_intersecting_nodes_in_input_order` for
   node "d" trails off ("edge at -10 < 0?") — cosmetic.
4. Gate logs lack EXIT markers/headers (see above).

## Limits of this review

- No browser run (dx serve on 4047 untouched, per hard rules): live event
  dispatch order, `Modifiers::shift()` availability, and visual rendering were
  verified by code inspection and compilation logs only, not by interaction.
- Did not re-run gates (logs verified consistent; instructions forbid
  re-running green gates without suspicion).
