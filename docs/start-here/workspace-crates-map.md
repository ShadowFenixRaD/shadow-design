# Workspace & Crates Map

The workspace ships one facade crate plus focused sibling crates. Use the
facade when you can; depend on a sibling directly only when you deliberately
want its code without the facade's feature closure.

| Crate | Package | Role |
| :--- | :--- | :--- |
| `crate/` | `shadow-design` | Facade: all UI components, theme engine, charts re-exports. Start here. |
| `a11y/` | `shadow-a11y` | Accessibility helpers, unique IDs, locales. Forwarded by the `a11y` feature. |
| `hooks/` | `shadow-hooks` | `use_clipboard`, `use_hotkey`, `use_debounced_signal`, ... Forwarded by `hooks`. |
| `tokens/` | `shadow-tokens` | Design token primitives behind the reactive theme engine. Forwarded by `tokens`/`theme`. |
| `icons/` | `shadow-icons` | Zero-dependency native SVG icon set. Forwarded by `icon`. |
| `editor/` | `shadow-editor` | Rich text editor powering `rich_text` (alias: `editor`). |
| `shadow-canvas/` | `shadow-canvas` | Infinite pan/zoom canvas. Manual opt-in via the `canvas` feature — never in `default`/`all`. |
| `shadow-graph/` | `shadow-graph` | Deterministic layered graph layout. Manual opt-in via `graph`, which forwards `canvas`. |
| `charts/` | `shadow-charts` | SVG charting infrastructure behind the `chart_*` features. |
| `showcase/` | `showcase` | Interactive showcase app (`publish = false`). Not a library dependency. |

## When to use what

- **Just UI?** Depend on `shadow-design` with only the component features you need.
- **Node editors / infinite canvases?** Add the `canvas` (or `graph`) feature —
  this is deliberate opt-in so most builds never compile canvas code.
- **Rich text editing?** The `rich_text` feature (alias `editor`).

All crates version in lockstep with the workspace; the doc-drift gate in CI
enforces it.
