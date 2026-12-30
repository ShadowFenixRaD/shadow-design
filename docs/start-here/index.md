# Welcome

Shadow Design is a modular, high-performance UI component suite for
**Dioxus 0.7** applications (Web, Desktop, and Mobile) — pure-black void
surfaces, self-contained `--sd-*` theme tokens, and zero-bloat builds where
every component is gated behind its own Cargo feature flag.

This wiki is organized in five tracks:

1. **Start Here** — installation, the workspace crates map, and WASM troubleshooting.
2. **Theming & Styling** — the theme engine, `--sd-*` token contract, and SCSS architecture.
3. **Guides & Recipes** — cross-cutting tasks that span multiple components.
4. **Component Reference** — one canonical page per component, generated from
   [`catalog/catalog.json`](https://source.shadowfenix.net/development/shadow-design/src/branch/main/catalog/catalog.json)
   (the single source of truth shared with the AI-facing `llms.txt` export).
5. **Contributing & Architecture** — feature-flag policy, releasing, and agent workflow.

## The 5-minute path

1. Add the crate to your `Cargo.toml` ([Installation](installation.md)).
2. Link the bundled stylesheet via `shadow_design::STYLES` — no Node.js, no build step.
3. Wrap your app in `ThemeProvider` + `NotificationProvider` and drop in components.

A complete worked example lives on the [Installation](installation.md) page.

## Anti-rot promise

Component Reference pages are **generated**, never hand-written prose: they come
from the machine-readable catalog that also drives README matrices and the
`llms.txt` export. A CI doc-drift gate (`scripts/AI/check_doc_drift.py`) fails
the build when versions, feature flags, or showcase routes fall out of sync.
