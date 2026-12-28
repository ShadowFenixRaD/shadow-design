# Issue #191 progress — Canvas children slot on the canvas demo page

## Plan
Render a small world-anchored annotation chip through the `Canvas` children slot on
showcase/src/pages/canvas.rs. The slot renders children inside `.sd-canvas__world`
(the transformed world layer, see shadow-canvas/src/canvas.rs `{children}` at the end
of the world div), so the chip pans/zooms with the nodes — demonstrating the slot the
way the flow editor uses it (svg overlay + port dots), but as a minimal overlay note.

Chip: absolutely positioned in world space above node n2 (rect 300,60,200,80),
`pointer-events: none` so it never blocks node dragging or surface panning. Inline
styles rather than arbitrary Tailwind values to avoid JIT-class assumptions.

Also updating: the "Live canvas" subtitle and the usage snippet to mention the children
slot.

## Gate results
- `cargo check -p showcase` -> exit 0 (6m00s)
- `cargo clippy -p showcase --all-targets -- -D warnings` -> exit 0, zero warnings (1m45s)

## Uncertainty
- None blocking; visual placement chosen by coordinates (chip at world 300,24-ish).