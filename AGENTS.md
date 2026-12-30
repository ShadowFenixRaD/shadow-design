# AGENTS.md — Shadow Design Workspace Guide

Operational instructions, architecture reference, and engineering standards for AI agents and developers working on **Shadow Design**.

> `GEMINI.md` and `CLAUDE.md` at the repository root are symlinks to this file: **edit only `AGENTS.md`**.

---

## 0. Code Navigation with Graphify

This repository maintains a knowledge graph in `graphify-out/`.

- When `graphify-out/graph.json` exists, run `.tools/graphify/bin/graphify query "<question>"` **before** any broad `grep`, search, or raw file read for a codebase question. Include this rule in subagent exploration prompts. Read raw source files only for lines located by the graph or prior reads.
- Use `.tools/graphify/bin/graphify path "<A>" "<B>"` and `.tools/graphify/bin/graphify explain "<concept>"` for targeted subgraphs instead of reading `GRAPH_REPORT.md` or large grep outputs.
- Use `graphify-out/wiki/index.md` (when present) for high-level navigation; read `graphify-out/GRAPH_REPORT.md` only for wide architectural reviews.
- After modifying code files, run `.tools/graphify/bin/graphify update .` to keep the graph current (AST-only, zero API cost).
- `graphify-out/graph.json` is rewritten on rebuilds; large diffs in that file are expected.

---

## 1. Engineering & AI Agent Workflow

1. **Concise, Low-Token Engineering & Reuse**: Write the shortest clean implementation that satisfies the exact requirement. Extract shared helpers rather than duplicating logic, and avoid speculative abstractions or unrequested features.
2. **Reusable Script-First Rule**: ALL mechanical or repetitive replacements, audits, or migrations across multiple files MUST be implemented as reusable Nushell scripts in `scripts/AI/` named `<n>-<name>.nu` with a concise `#` header (`Description`, `Usage`, `Reused modules`), composing shared helpers from `scripts/AI/1-lib.nu` and documented in `scripts/AI/AGENTS.md`, before invoking LLM subagents.
3. **Model Tiering & Offload**: Use `flash_lite` for small, bounded, single-purpose tasks and `flash` for complex multi-file engineering. Offload structural codebase queries and mechanical checks to `graphify` (CLI/MCP) and `scripts/AI/` rather than loading large files into context.
4. **Strict Commit Discipline**:
   - Commit every verified, committable unit of work locally right away using `gemgit` (`gemgit add <exact-files> && gemgit commit -m "..."`).
   - Never use `gemgit add -A` or `gemgit add .` when concurrent edits may exist; stage only exact verified files.
   - **NEVER** run destructive git commands (`restore`, `checkout`, `reset`, `stash`, `clean`, `revert`).
   - Never push to remote unless explicitly requested by the user.
5. **Orchestrator-Led Subagent Delegation**:
   - The orchestrator (main agent) MUST decompose the work and give each subworker an explicit, bounded brief: exact files it owns, the exact fix to apply, the exact verification commands to run, and what "done" means. Subworkers must not re-plan, expand scope, or invent tasks beyond their brief.
   - Fan out independent work items to multiple subworkers in parallel (up to 3) to maximize velocity; each subworker touches only its assigned files so concurrent edits never conflict.
   - Subworkers must NEVER run bare `cargo` commands without explicit features. Always pass the feature set from the brief, e.g. `cargo check -p shadow-design --features all`, `cargo clippy -p shadow-design --features all --all-targets -- -D warnings`, `cargo test -p shadow-design --features all`, and for the icons crate `cargo check -p shadow-icons --features <pack-feature>`. The orchestrator decides which features each verification uses.
   - Subworkers report back root cause, changes, verification output, and commit hashes; they never push and never run destructive git commands.

---

## 2. Project Overview & Workspace Layout

**Shadow Design** (`0.5.0`) is a modular, zero-bloat UI component library for **Dioxus 0.7** (Web, Desktop, Mobile), built by **Shadowfenix** and dual-licensed under `MIT OR Apache-2.0`.

- **Aesthetic**: Pure black void (`#000000`, `--sd-surface-void`) with 4-level optical surface depth (`--sd-surface-primary..tertiary`), Ultraviolet default accents, specular highlights, 1px hairline borders, and thin micro-scrollbars.
- **Scale**: 102 canonical Cargo feature flags, 69 native SVG icons (`IconKind`), 6 built-in theme presets, and 9 balanced English showcase categories.
- **Zero Downstream JS/CSS Tooling**: No Node.js, npm, or Tailwind CLI required; SCSS is compiled natively via Dioxus `asset!()`.

```

---

## 9. WASM Size & Anti-Bloat Rules (Mandatory)

To keep release WASM binaries small and prevent monomorphization / `.rodata` regressions:

1. **Zero-Monomorphization Icons (`icons/`)**:
   - Keep `icons/Cargo.toml` `default = []`. Never re-enable `pack-dioxus-icons-phosphor` or `dioxus-icon-component` as default features.
   - Render `IconKind` (`#[repr(u8)]`) via the static `PHOSPHOR_SVG_BODY` lookup table (`icons/src/phosphor_data.rs`) and a single non-generic `<svg>` element with `dangerous_inner_html`.
2. **Collapsed Router (`showcase/src/main.rs`)**:
   - Keep `enum Route` collapsed to `Home`, `ThemeBuilderPage`, `ComponentPage { slug }`, and `NotFound { segments }`. Never expand `Route` into 90+ flat enum variants.
3. **External `.rs` Snippets & Static `PropsTable` (`showcase/`)**:
   - Store static RSX examples as `.rs` files in `showcase/assets/snippets/` and pass `snippet: "<name>.rs"` to `ShowcaseTabs` (never inline large `.to_string()` code strings).
   - Pass `&'static [PropRow]` to `PropsTable` / `ShowcaseTabs` (never `Vec<PropRow>`).
   - Use `DemoSection` and `VariantGrid` (`showcase/src/components/demo.rs`) with data-driven loops instead of duplicated inline `rsx!` blocks.
4. **Release Feature Hygiene**:
   - Keep `dioxus/devtools` and `dioxus/logger` behind the opt-in `dev-tools` feature in `showcase/Cargo.toml` (off by default).
   - Preserve `[profile.wasm-release]` (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) in `Cargo.toml` and `[web.wasm_opt]` in `showcase/Dioxus.toml`.
5. **De-Monomorphization & Compactness (`crate/src/`)**:
   - Generic hooks (`use_hotkey`, `use_click_outside`, `use_media_query`, `use_intersection_observer`, `use_local_storage`, `UseClipboard::copy`) MUST delegate immediately to concrete non-generic inner functions.
   - Shared chart SVG frames, grids, axes, legends, and tooltips MUST live in `charts/src/primitives.rs` (shadow-charts crate, issue #314).
   - Keep inline JS `eval(...)` strings compact/minified, and never add `#[allow(dead_code)]` (remove unused code or `#[cfg(...)]`-gate it instead).
6. **Zero-Warning Policy**:
   - Every change must pass `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` with 0 errors and 0 warnings.text
shadow-design/
├── Cargo.toml            # Workspace root (resolver "2", dioxus 0.7.1, serde, serde_json)
├── flake.nix             # Nix dev shell (Rust stable + wasm32, dx, dart-sass, nushell, graphify)
├── clippy.toml           # await-holding-invalid-types for Signal / GenerationalBox
├── AGENTS.md             # Workspace guide (GEMINI.md and CLAUDE.md symlink here)
├── CHANGELOG.md          # Release history (kept identical to crate/CHANGELOG.md)
├── deploy.nu             # Release web build + deploy script
├── scripts/AI/           # Reusable Nushell automation scripts (1-lib.nu .. 7-fix-scss-tokens.nu)
├── graphify-out/         # Codebase knowledge graph
├── crate/                # Library crate `shadow-design` (umbrella facade + components)
│   ├── Cargo.toml        # 102 canonical feature flags + kebab-case aliases
│   ├── build.rs          # rerun-if-changed=scss
│   ├── tests/            # Integration tests (*_tests.rs)
│   ├── scss/             # 100% Pure SCSS design system (STYLES asset lives here)
│   └── src/              # Library modules, prelude, re-export shims (issues #81/#314: chart/ moved to charts/)
├── a11y/                 # Crate `shadow-a11y`: accessibility primitives + locale
├── tokens/               # Crate `shadow-tokens`: reactive theme engine
├── hooks/                # Crate `shadow-hooks`: utility hooks + util/listener_task
├── charts/               # Crate `shadow-charts`: native SVG chart suite (issue #314)
└── showcase/             # Interactive Dioxus documentation app (publish = false)
    ├── Cargo.toml        # Depends on shadow-design { features = ["all", "serde", "charts"] } (charts left `all` in issue #314)
    ├── Dioxus.toml
    ├── assets/           # critical.css, header.svg, favicon.ico
    └── src/              # Router, nav.rs registry (CATEGORIES / COMPONENTS), pages/
```

---

## 9. WASM Size & Anti-Bloat Rules (Mandatory)

To keep release WASM binaries small and prevent monomorphization / `.rodata` regressions:

1. **Zero-Monomorphization Icons (`icons/`)**:
   - Keep `icons/Cargo.toml` `default = []`. Never re-enable `pack-dioxus-icons-phosphor` or `dioxus-icon-component` as default features.
   - Render `IconKind` (`#[repr(u8)]`) via the static `PHOSPHOR_SVG_BODY` lookup table (`icons/src/phosphor_data.rs`) and a single non-generic `<svg>` element with `dangerous_inner_html`.
2. **Collapsed Router (`showcase/src/main.rs`)**:
   - Keep `enum Route` collapsed to `Home`, `ThemeBuilderPage`, `ComponentPage { slug }`, and `NotFound { segments }`. Never expand `Route` into 90+ flat enum variants.
3. **External `.rs` Snippets & Static `PropsTable` (`showcase/`)**:
   - Store static RSX examples as `.rs` files in `showcase/assets/snippets/` and pass `snippet: "<name>.rs"` to `ShowcaseTabs` (never inline large `.to_string()` code strings).
   - Pass `&'static [PropRow]` to `PropsTable` / `ShowcaseTabs` (never `Vec<PropRow>`).
   - Use `DemoSection` and `VariantGrid` (`showcase/src/components/demo.rs`) with data-driven loops instead of duplicated inline `rsx!` blocks.
4. **Release Feature Hygiene**:
   - Keep `dioxus/devtools` and `dioxus/logger` behind the opt-in `dev-tools` feature in `showcase/Cargo.toml` (off by default).
   - Preserve `[profile.wasm-release]` (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) in `Cargo.toml` and `[web.wasm_opt]` in `showcase/Dioxus.toml`.
5. **De-Monomorphization & Compactness (`crate/src/`)**:
   - Generic hooks (`use_hotkey`, `use_click_outside`, `use_media_query`, `use_intersection_observer`, `use_local_storage`, `UseClipboard::copy`) MUST delegate immediately to concrete non-generic inner functions.
   - Shared chart SVG frames, grids, axes, legends, and tooltips MUST live in `charts/src/primitives.rs` (shadow-charts crate, issue #314).
   - Keep inline JS `eval(...)` strings compact/minified, and never add `#[allow(dead_code)]` (remove unused code or `#[cfg(...)]`-gate it instead).
6. **Zero-Warning Policy**:
   - Every change must pass `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` with 0 errors and 0 warnings.

Sources of truth for the full component inventory: `crate/Cargo.toml` (`[features]`), `crate/src/lib.rs` (modules and `pub mod prelude`), and `showcase/src/components/nav.rs` (`COMPONENTS`). Do not duplicate full lists here.

---

## 3. Feature Flags

- `default = ["all"]`. `all` enables the full UI, chart, and hooks suite (excluding `serde`).
- Canonical feature names use `snake_case` (e.g., `number_input`) with `kebab-case` compatibility aliases (e.g., `number-input = ["number_input"]`).
- Features declare internal dependencies explicitly (e.g., `input = ["icon", "close_button"]`, `table = ["icon", "pagination", "loading_overlay"]`).
- `serde`: enables JSON serialization/deserialization on `Theme`, presets, `ComponentOverride`, and `SelectItem` (`dep:serde`, `dep:serde_json`).

| Area | Features |
| :--- | :--- |
| Core & Theming | `theme`, `icon`, `typography`, `animation`, `hooks`, `serde` |
| Inputs & Forms | `button`, `input`, `select`, `textarea`, `checkbox`, `radio`, `switch`, `slider`, `rating`, `number_input`, `pin_input`, `color_picker`, `chip`, `segmented_control`, `date_picker`, `dropzone`, `fieldset`, `form` |
| Layout & Surfaces | `app_shell`, `grid`, `group`, `stack`, `layout_primitives`, `center`, `aspect_ratio`, `divider`, `scroll_area`, `resizable`, `masonry` |
| Navigation | `navbar`, `tabs`, `breadcrumbs`, `pagination`, `nav_link`, `bottom_navigation`, `stepper`, `menubar`, `navigation_menu`, `overflow_set`, `burger` |
| Overlays & Floating | `modal`, `drawer`, `dropdown`, `tooltip`, `popover`, `hover_card`, `context_menu`, `alert_dialog`, `coachmark`, `speed_dial`, `affix`, `command_palette`, `keytip` |
| Data & Feedback | `card`, `badge`, `alert`, `notification`, `progress`, `skeleton`, `loading_overlay`, `indicator`, `table`, `list`, `timeline`, `tree`, `virtual_list`, `transfer_list`, `accordion`, `spoiler`, `carousel` |
| Charts | `charts` (`chart_core`, `chart_primitives`, `chart_area`, `chart_bar`, `chart_line`, `chart_pie`, `chart_radar`, `chart_scatter`, `chart_sparkline`, `chart_gauge`, `chart_heatmap`) |
| Rich Content & Social | `avatar`, `chat`, `attachment_card`, `contact_card`, `document_card`, `media_card`, `facepile`, `activity_feed`, `rich_text`, `code_highlight` |
| Micro-Utilities | `close_button`, `copy_button`, `highlight`, `marquee_selection` |

---

## 4. Styling Architecture (100% SCSS)

All styles live in `crate/scss/` and are exported as a Dioxus `Asset` in `crate/src/lib.rs` (exception, issue #314: the chart stylesheet lives with the extracted `shadow-charts` crate at `charts/scss/main.scss`, exposed as `shadow_charts::STYLES` and re-exported by the facade as `shadow_design::CHART_STYLES`):

```

---

## 9. WASM Size & Anti-Bloat Rules (Mandatory)

To keep release WASM binaries small and prevent monomorphization / `.rodata` regressions:

1. **Zero-Monomorphization Icons (`icons/`)**:
   - Keep `icons/Cargo.toml` `default = []`. Never re-enable `pack-dioxus-icons-phosphor` or `dioxus-icon-component` as default features.
   - Render `IconKind` (`#[repr(u8)]`) via the static `PHOSPHOR_SVG_BODY` lookup table (`icons/src/phosphor_data.rs`) and a single non-generic `<svg>` element with `dangerous_inner_html`.
2. **Collapsed Router (`showcase/src/main.rs`)**:
   - Keep `enum Route` collapsed to `Home`, `ThemeBuilderPage`, `ComponentPage { slug }`, and `NotFound { segments }`. Never expand `Route` into 90+ flat enum variants.
3. **External `.rs` Snippets & Static `PropsTable` (`showcase/`)**:
   - Store static RSX examples as `.rs` files in `showcase/assets/snippets/` and pass `snippet: "<name>.rs"` to `ShowcaseTabs` (never inline large `.to_string()` code strings).
   - Pass `&'static [PropRow]` to `PropsTable` / `ShowcaseTabs` (never `Vec<PropRow>`).
   - Use `DemoSection` and `VariantGrid` (`showcase/src/components/demo.rs`) with data-driven loops instead of duplicated inline `rsx!` blocks.
4. **Release Feature Hygiene**:
   - Keep `dioxus/devtools` and `dioxus/logger` behind the opt-in `dev-tools` feature in `showcase/Cargo.toml` (off by default).
   - Preserve `[profile.wasm-release]` (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) in `Cargo.toml` and `[web.wasm_opt]` in `showcase/Dioxus.toml`.
5. **De-Monomorphization & Compactness (`crate/src/`)**:
   - Generic hooks (`use_hotkey`, `use_click_outside`, `use_media_query`, `use_intersection_observer`, `use_local_storage`, `UseClipboard::copy`) MUST delegate immediately to concrete non-generic inner functions.
   - Shared chart SVG frames, grids, axes, legends, and tooltips MUST live in `charts/src/primitives.rs` (shadow-charts crate, issue #314).
   - Keep inline JS `eval(...)` strings compact/minified, and never add `#[allow(dead_code)]` (remove unused code or `#[cfg(...)]`-gate it instead).
6. **Zero-Warning Policy**:
   - Every change must pass `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` with 0 errors and 0 warnings.rust
pub const STYLES: Asset = asset!("/scss/main.scss");
```

---

## 9. WASM Size & Anti-Bloat Rules (Mandatory)

To keep release WASM binaries small and prevent monomorphization / `.rodata` regressions:

1. **Zero-Monomorphization Icons (`icons/`)**:
   - Keep `icons/Cargo.toml` `default = []`. Never re-enable `pack-dioxus-icons-phosphor` or `dioxus-icon-component` as default features.
   - Render `IconKind` (`#[repr(u8)]`) via the static `PHOSPHOR_SVG_BODY` lookup table (`icons/src/phosphor_data.rs`) and a single non-generic `<svg>` element with `dangerous_inner_html`.
2. **Collapsed Router (`showcase/src/main.rs`)**:
   - Keep `enum Route` collapsed to `Home`, `ThemeBuilderPage`, `ComponentPage { slug }`, and `NotFound { segments }`. Never expand `Route` into 90+ flat enum variants.
3. **External `.rs` Snippets & Static `PropsTable` (`showcase/`)**:
   - Store static RSX examples as `.rs` files in `showcase/assets/snippets/` and pass `snippet: "<name>.rs"` to `ShowcaseTabs` (never inline large `.to_string()` code strings).
   - Pass `&'static [PropRow]` to `PropsTable` / `ShowcaseTabs` (never `Vec<PropRow>`).
   - Use `DemoSection` and `VariantGrid` (`showcase/src/components/demo.rs`) with data-driven loops instead of duplicated inline `rsx!` blocks.
4. **Release Feature Hygiene**:
   - Keep `dioxus/devtools` and `dioxus/logger` behind the opt-in `dev-tools` feature in `showcase/Cargo.toml` (off by default).
   - Preserve `[profile.wasm-release]` (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) in `Cargo.toml` and `[web.wasm_opt]` in `showcase/Dioxus.toml`.
5. **De-Monomorphization & Compactness (`crate/src/`)**:
   - Generic hooks (`use_hotkey`, `use_click_outside`, `use_media_query`, `use_intersection_observer`, `use_local_storage`, `UseClipboard::copy`) MUST delegate immediately to concrete non-generic inner functions.
   - Shared chart SVG frames, grids, axes, legends, and tooltips MUST live in `charts/src/primitives.rs` (shadow-charts crate, issue #314).
   - Keep inline JS `eval(...)` strings compact/minified, and never add `#[allow(dead_code)]` (remove unused code or `#[cfg(...)]`-gate it instead).
6. **Zero-Warning Policy**:
   - Every change must pass `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` with 0 errors and 0 warnings.

Downstream apps include it with:

```

---

## 9. WASM Size & Anti-Bloat Rules (Mandatory)

To keep release WASM binaries small and prevent monomorphization / `.rodata` regressions:

1. **Zero-Monomorphization Icons (`icons/`)**:
   - Keep `icons/Cargo.toml` `default = []`. Never re-enable `pack-dioxus-icons-phosphor` or `dioxus-icon-component` as default features.
   - Render `IconKind` (`#[repr(u8)]`) via the static `PHOSPHOR_SVG_BODY` lookup table (`icons/src/phosphor_data.rs`) and a single non-generic `<svg>` element with `dangerous_inner_html`.
2. **Collapsed Router (`showcase/src/main.rs`)**:
   - Keep `enum Route` collapsed to `Home`, `ThemeBuilderPage`, `ComponentPage { slug }`, and `NotFound { segments }`. Never expand `Route` into 90+ flat enum variants.
3. **External `.rs` Snippets & Static `PropsTable` (`showcase/`)**:
   - Store static RSX examples as `.rs` files in `showcase/assets/snippets/` and pass `snippet: "<name>.rs"` to `ShowcaseTabs` (never inline large `.to_string()` code strings).
   - Pass `&'static [PropRow]` to `PropsTable` / `ShowcaseTabs` (never `Vec<PropRow>`).
   - Use `DemoSection` and `VariantGrid` (`showcase/src/components/demo.rs`) with data-driven loops instead of duplicated inline `rsx!` blocks.
4. **Release Feature Hygiene**:
   - Keep `dioxus/devtools` and `dioxus/logger` behind the opt-in `dev-tools` feature in `showcase/Cargo.toml` (off by default).
   - Preserve `[profile.wasm-release]` (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) in `Cargo.toml` and `[web.wasm_opt]` in `showcase/Dioxus.toml`.
5. **De-Monomorphization & Compactness (`crate/src/`)**:
   - Generic hooks (`use_hotkey`, `use_click_outside`, `use_media_query`, `use_intersection_observer`, `use_local_storage`, `UseClipboard::copy`) MUST delegate immediately to concrete non-generic inner functions.
   - Shared chart SVG frames, grids, axes, legends, and tooltips MUST live in `charts/src/primitives.rs` (shadow-charts crate, issue #314).
   - Keep inline JS `eval(...)` strings compact/minified, and never add `#[allow(dead_code)]` (remove unused code or `#[cfg(...)]`-gate it instead).
6. **Zero-Warning Policy**:
   - Every change must pass `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` with 0 errors and 0 warnings.rust
document::Link { rel: "stylesheet", href: shadow_design::STYLES }
```

---

## 9. WASM Size & Anti-Bloat Rules (Mandatory)

To keep release WASM binaries small and prevent monomorphization / `.rodata` regressions:

1. **Zero-Monomorphization Icons (`icons/`)**:
   - Keep `icons/Cargo.toml` `default = []`. Never re-enable `pack-dioxus-icons-phosphor` or `dioxus-icon-component` as default features.
   - Render `IconKind` (`#[repr(u8)]`) via the static `PHOSPHOR_SVG_BODY` lookup table (`icons/src/phosphor_data.rs`) and a single non-generic `<svg>` element with `dangerous_inner_html`.
2. **Collapsed Router (`showcase/src/main.rs`)**:
   - Keep `enum Route` collapsed to `Home`, `ThemeBuilderPage`, `ComponentPage { slug }`, and `NotFound { segments }`. Never expand `Route` into 90+ flat enum variants.
3. **External `.rs` Snippets & Static `PropsTable` (`showcase/`)**:
   - Store static RSX examples as `.rs` files in `showcase/assets/snippets/` and pass `snippet: "<name>.rs"` to `ShowcaseTabs` (never inline large `.to_string()` code strings).
   - Pass `&'static [PropRow]` to `PropsTable` / `ShowcaseTabs` (never `Vec<PropRow>`).
   - Use `DemoSection` and `VariantGrid` (`showcase/src/components/demo.rs`) with data-driven loops instead of duplicated inline `rsx!` blocks.
4. **Release Feature Hygiene**:
   - Keep `dioxus/devtools` and `dioxus/logger` behind the opt-in `dev-tools` feature in `showcase/Cargo.toml` (off by default).
   - Preserve `[profile.wasm-release]` (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) in `Cargo.toml` and `[web.wasm_opt]` in `showcase/Dioxus.toml`.
5. **De-Monomorphization & Compactness (`crate/src/`)**:
   - Generic hooks (`use_hotkey`, `use_click_outside`, `use_media_query`, `use_intersection_observer`, `use_local_storage`, `UseClipboard::copy`) MUST delegate immediately to concrete non-generic inner functions.
   - Shared chart SVG frames, grids, axes, legends, and tooltips MUST live in `charts/src/primitives.rs` (shadow-charts crate, issue #314).
   - Keep inline JS `eval(...)` strings compact/minified, and never add `#[allow(dead_code)]` (remove unused code or `#[cfg(...)]`-gate it instead).
6. **Zero-Warning Policy**:
   - Every change must pass `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` with 0 errors and 0 warnings.

### Core SCSS Partials
| File | Role |
| :--- | :--- |
| `main.scss` | Master entrypoint importing all partials and `components/_*.scss`, `:root` mappings, and micro-scrollbars |
| `_layers.scss` | Cascade layer order: `@layer sd-reset, sd-base, sd-components, sd-utilities, sd-theme;` |
| `_tokens.scss` | Single-source `--sd-*` CSS custom properties (spacing, typography, `--sd-surface-*`, `--sd-text-*`, `--sd-border-*`, `--sd-shadow-*`, `--sd-status-*`, light mode overrides) |
| `_variables.scss` | SCSS palette maps, semantic ramps, radii, and motion curves |
| `_fonts.scss` | Geist / Geist Mono font-face declarations |
| `_zindex.scss` | `$z-layers` map, `z($layer)` function, and `.z-layer-*` utility classes |
| `_mixins.scss` | Specular highlights, ambient glow, micro-scrollbars, tactile press |
| `_reset.scss` | Preflight reset inside `@layer sd-reset` |
| `_animations.scss` | Keyframes and `.animate-*` classes |
| `_utilities.scss` | Universal spacing, flex, grid, typography, and color utility classes |
| `_theme_presets.scss` + `_preset_cartoon.scss` | Preset theme rules, selection rings, and Cartoon neo-brutalist styling |
| `components/_*.scss` | BEM component stylesheets (`.sd-btn`, `.sd-card`, `.sd-rte`, etc.) |

### Styling Rules
- Component classes use the `sd-` prefix with BEM naming (`.sd-btn--primary`, `.sd-card__header`).
- Place every rule inside its proper cascade layer (`sd-components` for components, `sd-utilities` for utilities, `sd-theme` for `--sd-*` tokens).
- Use single-source `--sd-*` CSS custom properties; avoid hardcoded violet/dark color leaks in component SCSS (`nu scripts/AI/4-audit-scss.nu`).
- Never use raw numeric `z-index` values: use `z('<layer>')` in SCSS or `.z-layer-*` in RSX (`base: 0`, `sticky: 20`, `header: 30`, `loading-overlay: 50`, `speed-dial/affix: 60`, `drawer: 70`, `modal: 80`, `notification: 90`, `coachmark: 95`, `tooltip: 100`, `popover: 990`, `dropdown/context-menu: 1000`, `command-palette: 1050`).
- Verify RSX class tokens against compiled SCSS with `nu scripts/AI/3-check-classes.nu`.
- Keep `Card` (`overflow_hidden: false` by default) free of clipping so floating overlays render cleanly; use `DropdownPlacement` when anchoring near container bottoms.

---

## 5. Theme Engine, Locale & Controllable State

### Theme Engine (`tokens/src/theme/`, extracted crate `shadow-tokens`, issue #81)
- **6 Presets**: `Theme::shadow()` (default Ultraviolet Shadow: `#000000` void + `#a855f7` accent), `Theme::obsidian()`, `Theme::crimson()`, `Theme::cyan()`, `Theme::emerald()`, `Theme::cartoon()`.
- **Scales**: `PrimaryColor` (`Violet`, `Obsidian`, `Crimson`, `Cyan`, `Emerald`, `Custom { name, hex, css_prefix }` via `PrimaryColor::custom` / `custom_with_prefix`), `RadiusScale` (`Sharp`, `Medium`, `Soft`), `ColorScheme` (`Dark`, `Light`), `GlowMode` (`Subtle`, `Expressive`, `Off`), `ElevationStyle` (`NeonGlow`, `HardBlock`, `SoftElevated`, `Flat`).
- **Builder & Overrides**: `Theme::builder()` / `ThemeBuilder`, `ComponentOverride`, `with_component_override`, `with_class_override`, `apply_primary_color`, `apply_radius_scale`, `apply_glow_mode`, `apply_elevation_style`.
- **Dynamic CSS Variables**: `to_css_variables()` and `to_inline_css_variables()` emit self-contained `--sd-*` custom properties.
- **Dual `theme` Feature Support**: Every component must compile with `theme` enabled (`crate::theme::use_theme()`) and disabled (`#[cfg(not(feature = "theme"))]` static fallback) — often abstracted via `crate::util::resolve_component_theme*`.

### Localization (`a11y/src/locale.rs`, extracted crate `shadow-a11y`, issue #81)
- All visible library strings (placeholders, button labels, empty states, ARIA labels) come from `Locale` (English default via `Locale::english()`), supplied by `LocaleProvider` and read via `use_locale()`. Components may allow per-prop overrides. Never hardcode visible UI strings inside library components.

### Optional Props & `use_controllable_signal` (`hooks/src/util.rs`, extracted crate `shadow-hooks`, issue #81)
- Stateful components accept `#[props(optional)]` `Option<Signal<T>>` state props and optional blocks/callbacks, backed by `crate::util::use_controllable_signal`. Callers can bind a controlled `Signal<T>` or omit it for zero-boilerplate uncontrolled prototyping.

---

## 6. Showcase (`showcase/`)

- **Routing**: `enum Route` in `showcase/src/main.rs`, wrapped under `#[layout(Layout)]`.
- **Single Registry**: `CATEGORIES` (9 balanced English categories) and `COMPONENTS` (89 entries) in `showcase/src/components/nav.rs` drive the sidebar, `SearchPalette` (`Ctrl+K`), and `all_cargo_features()`.
- **`ShowcaseTabs`**: Playground (live controls), RSX Code (copyable snippet), and API Props table.
- All showcase copy and library rustdoc are written in concise English.

---

## 7. Dioxus 0.7, Concurrency & Component Rules

- **Dioxus 0.7**: Use `use_signal(|| init)` (`sig()`, `*sig.read()`, `*sig.write() = v`, `sig.with_mut(...)`). Props must be `Clone + PartialEq` with owned types (`String`, `Option<String>`, `Signal<T>`), never `&str` or `&[T]`.
- **Hook Ordering**: Call hooks unconditionally in the exact same order on every render. Never call hooks inside another hook's closure (e.g., never call `use_unique_id` inside `use_signal(|| ...)`).
- **Concurrency (`clippy.toml`)**: Never hold `generational_box::GenerationalRef`, `generational_box::GenerationalRefMut`, or `dioxus_signals::WriteLock` across `.await`. Clone values or drop lock guards before awaiting.
- **Lints**: `crate/Cargo.toml` warns on `clippy::must_use_candidate` and `clippy::return_self_not_must_use`; annotate getters and builders with `#[must_use]`.

### Adding a New Component
1. Create `crate/src/<name>.rs` (or `crate/src/<name>/mod.rs`).
2. Add the `snake_case` feature (plus `kebab-case` alias if multi-word), its internal dependencies, and list it in `all` in `crate/Cargo.toml`.
3. Export `#[cfg(feature = "<name>")] pub mod <name>;` and re-export in `pub mod prelude` in `crate/src/lib.rs`.
4. Support both `theme` on/off, `Locale`, `a11y`, and `use_controllable_signal` for optional state props.
5. Add `crate/scss/components/_<name>.scss` (`@layer sd-components`, `--sd-*` tokens, `z()` layers) and `@use 'components/<name>' as *;` in `crate/scss/main.scss`.
6. Add unit/integration tests in `crate/tests/` when non-trivial logic exists.
7. Add the showcase page in `showcase/src/pages/`, register it in `pages/mod.rs`, `Route` (`main.rs`), and `COMPONENTS` (`nav.rs`).
8. Update `README.md`, `crate/README.md`, `CHANGELOG.md`, and `crate/CHANGELOG.md`, then run `nu scripts/AI/6-verify.nu`.

---

## 8. Commands

Run commands from the workspace root inside the Nix dev shell (`flake.nix`):

```

---

## 9. WASM Size & Anti-Bloat Rules (Mandatory)

To keep release WASM binaries small and prevent monomorphization / `.rodata` regressions:

1. **Zero-Monomorphization Icons (`icons/`)**:
   - Keep `icons/Cargo.toml` `default = []`. Never re-enable `pack-dioxus-icons-phosphor` or `dioxus-icon-component` as default features.
   - Render `IconKind` (`#[repr(u8)]`) via the static `PHOSPHOR_SVG_BODY` lookup table (`icons/src/phosphor_data.rs`) and a single non-generic `<svg>` element with `dangerous_inner_html`.
2. **Collapsed Router (`showcase/src/main.rs`)**:
   - Keep `enum Route` collapsed to `Home`, `ThemeBuilderPage`, `ComponentPage { slug }`, and `NotFound { segments }`. Never expand `Route` into 90+ flat enum variants.
3. **External `.rs` Snippets & Static `PropsTable` (`showcase/`)**:
   - Store static RSX examples as `.rs` files in `showcase/assets/snippets/` and pass `snippet: "<name>.rs"` to `ShowcaseTabs` (never inline large `.to_string()` code strings).
   - Pass `&'static [PropRow]` to `PropsTable` / `ShowcaseTabs` (never `Vec<PropRow>`).
   - Use `DemoSection` and `VariantGrid` (`showcase/src/components/demo.rs`) with data-driven loops instead of duplicated inline `rsx!` blocks.
4. **Release Feature Hygiene**:
   - Keep `dioxus/devtools` and `dioxus/logger` behind the opt-in `dev-tools` feature in `showcase/Cargo.toml` (off by default).
   - Preserve `[profile.wasm-release]` (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) in `Cargo.toml` and `[web.wasm_opt]` in `showcase/Dioxus.toml`.
5. **De-Monomorphization & Compactness (`crate/src/`)**:
   - Generic hooks (`use_hotkey`, `use_click_outside`, `use_media_query`, `use_intersection_observer`, `use_local_storage`, `UseClipboard::copy`) MUST delegate immediately to concrete non-generic inner functions.
   - Shared chart SVG frames, grids, axes, legends, and tooltips MUST live in `charts/src/primitives.rs` (shadow-charts crate, issue #314).
   - Keep inline JS `eval(...)` strings compact/minified, and never add `#[allow(dead_code)]` (remove unused code or `#[cfg(...)]`-gate it instead).
6. **Zero-Warning Policy**:
   - Every change must pass `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` with 0 errors and 0 warnings.bash
nix develop                                         # Enter dev shell (or: nix develop --command <cmd>)

nu scripts/AI/6-verify.nu                           # Full verification suite (scripts 3-5 + cargo check/clippy/test)
nu scripts/AI/3-check-classes.nu                    # Verify RSX classes against compiled SCSS
nu scripts/AI/4-audit-scss.nu --strict              # Audit component SCSS for token/z-index hygiene
nu scripts/AI/5-audit-docs-and-i18n.nu --strict     # Audit feature/version/icon/CHANGELOG parity and English i18n

cargo check --workspace
cargo clippy --workspace
cargo test --workspace
cargo check -p shadow-design --no-default-features --features <feature>

cd showcase && dx serve                             # Showcase dev server with hot-reload
.tools/graphify/bin/graphify update .               # Refresh knowledge graph after code edits
nu deploy.nu                                        # Release web build + deploy (on explicit request only)
```

---

## 9. WASM Size & Anti-Bloat Rules (Mandatory)

To keep release WASM binaries small and prevent monomorphization / `.rodata` regressions:

1. **Zero-Monomorphization Icons (`icons/`)**:
   - Keep `icons/Cargo.toml` `default = []`. Never re-enable `pack-dioxus-icons-phosphor` or `dioxus-icon-component` as default features.
   - Render `IconKind` (`#[repr(u8)]`) via the static `PHOSPHOR_SVG_BODY` lookup table (`icons/src/phosphor_data.rs`) and a single non-generic `<svg>` element with `dangerous_inner_html`.
2. **Collapsed Router (`showcase/src/main.rs`)**:
   - Keep `enum Route` collapsed to `Home`, `ThemeBuilderPage`, `ComponentPage { slug }`, and `NotFound { segments }`. Never expand `Route` into 90+ flat enum variants.
3. **External `.rs` Snippets & Static `PropsTable` (`showcase/`)**:
   - Store static RSX examples as `.rs` files in `showcase/assets/snippets/` and pass `snippet: "<name>.rs"` to `ShowcaseTabs` (never inline large `.to_string()` code strings).
   - Pass `&'static [PropRow]` to `PropsTable` / `ShowcaseTabs` (never `Vec<PropRow>`).
   - Use `DemoSection` and `VariantGrid` (`showcase/src/components/demo.rs`) with data-driven loops instead of duplicated inline `rsx!` blocks.
4. **Release Feature Hygiene**:
   - Keep `dioxus/devtools` and `dioxus/logger` behind the opt-in `dev-tools` feature in `showcase/Cargo.toml` (off by default).
   - Preserve `[profile.wasm-release]` (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) in `Cargo.toml` and `[web.wasm_opt]` in `showcase/Dioxus.toml`.
5. **De-Monomorphization & Compactness (`crate/src/`)**:
   - Generic hooks (`use_hotkey`, `use_click_outside`, `use_media_query`, `use_intersection_observer`, `use_local_storage`, `UseClipboard::copy`) MUST delegate immediately to concrete non-generic inner functions.
   - Shared chart SVG frames, grids, axes, legends, and tooltips MUST live in `charts/src/primitives.rs` (shadow-charts crate, issue #314).
   - Keep inline JS `eval(...)` strings compact/minified, and never add `#[allow(dead_code)]` (remove unused code or `#[cfg(...)]`-gate it instead).
6. **Zero-Warning Policy**:
   - Every change must pass `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` with 0 errors and 0 warnings.
