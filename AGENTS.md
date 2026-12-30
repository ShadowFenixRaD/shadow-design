# AGENTS.md — Shadow Design Workspace Guide

Operational instructions, architecture reference, and engineering standards for AI agents and developers working on **Shadow Design**.

> `GEMINI.md` and `CLAUDE.md` at the repository root are symlinks to this file: **edit only `AGENTS.md`**.
> Pointer-based rules win over copied ones: deep reference tables live in `docs/`, inventories live in their source-of-truth files. Never duplicate long lists here (issue #318).

---

## 0. Code Navigation with Graphify

- When `graphify-out/graph.json` exists, run `.tools/graphify/bin/graphify query "<question>"` **before** any broad grep/search/raw read; use `path "<A>" "<B>"` and `explain "<concept>"` for targeted subgraphs; use `graphify-out/wiki/index.md` for navigation.
- After modifying code files, run `.tools/graphify/bin/graphify update .` (AST-only, zero API cost). Large diffs in `graphify-out/graph.json` on rebuilds are expected.

## 1. Engineering & AI Agent Workflow

1. **Concise, low-token engineering**: shortest clean implementation that satisfies the exact requirement; extract shared helpers; no speculative abstractions or unrequested features.
2. **Reusable script-first rule**: ALL mechanical/repetitive replacements, audits, or migrations across files MUST be implemented as reusable Nushell scripts in `scripts/AI/` named `<n>-<name>.nu` with a concise `#` header (`Description`, `Usage`, `Reused modules`), composing helpers from `scripts/AI/1-lib.nu` and documented in `scripts/AI/AGENTS.md`, before invoking LLM subagents.
3. **Model tiering & offload**: `flash_lite` for small bounded tasks, `flash` for complex multi-file work; offload structural queries to `graphify` and `scripts/AI/`.
4. **Strict commit discipline**: commit every verified unit right away with `gemgit` (`gemgit add <exact-files> && gemgit commit -m "..."`); never `gemgit add -A`/`.` when concurrent edits may exist; NEVER run destructive git commands (`restore`, `checkout`, `reset`, `stash`, `clean`, `revert`); never push unless explicitly requested.
5. **Orchestrator-led subagent delegation**: the orchestrator gives each subworker a bounded brief (exact files, exact fix, exact verification, definition of done); fan out independent items in parallel (up to 3) with disjoint file ownership; subworkers never re-plan, push, or run destructive git commands.
6. **Cargo policy**: agents/reviewers follow the mission brief; when cargo runs at all it must be feature-scoped (`cargo check -p <crate> --features <set>`), never bare workspace-wide commands unless shared machinery changed.

## 2. Project Overview & Workspace Layout

**Shadow Design** is a modular, zero-bloat UI component library for **Dioxus 0.7** (Web, Desktop, Mobile), built by **Shadowfenix**, dual-licensed `MIT OR Apache-2.0`. Aesthetic: pure black void (`#000000`) with 4-level optical surface depth, Ultraviolet default accents, specular highlights, 1px hairline borders, thin micro-scrollbars. Zero downstream JS/CSS tooling (SCSS compiled natively via Dioxus `asset!()`).

**Version lockstep**: all publishable crates share ONE workspace version (source of truth: each `Cargo.toml` `[package]`, currently unified under the facade). Audit with `nu scripts/AI/5-audit-docs-and-i18n.nu` checks [2]/[2b]; never hardcode versions in prose — point here instead.

```
shadow-design/
├── Cargo.toml            # Workspace root (resolver "2", dioxus 0.7.1, profiles incl. wasm-release)
├── flake.nix             # Nix dev shell (Rust stable + wasm32, dx, dart-sass, nushell, graphify)
├── clippy.toml           # await-holding-invalid-types for Signal / GenerationalBox
├── AGENTS.md             # This guide (GEMINI.md and CLAUDE.md symlink here)
├── CHANGELOG.md          # Repo-facing changelog — mirrors crate/CHANGELOG.md, keep identical
├── deploy.nu             # Release web build + deploy script (NEVER execute without explicit request)
├── docs/                 # Deep reference tables (wasm-anti-bloat-rules.md, scss-partials.md, THEMING.md …)
├── scripts/AI/           # Reusable Nushell automation scripts (1-lib.nu helpers .. audits .. fixers)
├── graphify-out/         # Codebase knowledge graph
├── crate/                # Library crate `shadow-design` (umbrella facade + components + scss/)
│   └── Cargo.toml        # Source of truth for canonical feature flags + kebab-case aliases
├── a11y/                 # Crate `shadow-a11y`: accessibility primitives + locale (zero upward deps, policy #313)
├── tokens/               # Crate `shadow-tokens`: reactive theme engine
├── hooks/                # Crate `shadow-hooks`: utility hooks + util/listener_task
├── charts/               # Crate `shadow-charts`: native SVG chart suite (issue #314)
├── icons/                # Crate `shadow-icons`: IconKind dispatch tables + external icon packs
├── editor/               # Crate `shadow-editor`: rich text editor (reads RteLocale from context)
├── shadow-canvas/        # Crate `shadow-canvas`: pan/zoom canvas, ports, arcs/cables
├── shadow-graph/         # Crate `shadow-graph`: graph model + deterministic layered layout
└── showcase/             # Interactive Dioxus documentation app (publish = false)
```

Dependency direction is **downward only** (policy #313): facade → sibling crates → foundation crates; no upward or cyclic deps. Cross-crate glue belongs in the facade, which sees everything.

## 3. Feature Flags (`crate/Cargo.toml` is the source of truth)

- `default = ["all"]`; `all` enables the full UI/hooks suite (excluding `serde`); the chart suite left `all` into the optional `shadow-charts` dependency with issue #314 (opt in via the `charts` umbrella or individual `chart_*` features).
- Canonical names are `snake_case` with `kebab-case` compatibility aliases; features declare internal deps explicitly (e.g. `table = ["icon", "pagination", "loading_overlay"]`).
- `serde` adds JSON serialization on `Theme`, presets, `ComponentOverride`, `SelectItem`.
- Full inventory: `[features]` in `crate/Cargo.toml`; do not duplicate the table here.

## 4. Styling Architecture (100% SCSS)

All styles live in `crate/scss/`, exported as `STYLES` from `crate/src/lib.rs`; downstream apps link it via `document::Link { rel: "stylesheet", href: shadow_design::STYLES }`. Exception (issue #314): the chart stylesheet lives with the extracted `shadow-charts` crate at `charts/scss/main.scss`, exposed as `shadow_charts::STYLES` and re-exported by the facade as `shadow_design::CHART_STYLES`.

- Hard rules: `sd-` prefix + BEM naming; every rule inside its cascade layer (`sd-reset, sd-base, sd-components, sd-utilities, sd-theme`); single-source `--sd-*` tokens (no hardcoded color leaks); never raw numeric z-index — use `z('<layer>')` / `.z-layer-*`.
- Reference tables (core partials, z-index ladder, styling rules): **`docs/scss-partials.md`**.
- Verify with `nu scripts/AI/3-check-classes.nu` and `nu scripts/AI/4-audit-scss.nu --strict`.

## 5. Theme Engine, Locale & Controllable State

- **Theme engine** (`tokens/src/theme/`, crate `shadow-tokens`): 6 presets (`Theme::shadow()` default, `obsidian`, `crimson`, `cyan`, `emerald`, `cartoon`); scales `PrimaryColor` (incl. `Custom`), `RadiusScale`, `ColorScheme`, `GlowMode`, `ElevationStyle`; builder + `ComponentOverride`; dynamic CSS vars via `to_css_variables()`. Every component must compile with `theme` on and off. See `docs/THEMING.md`.
- **Localization** (`a11y/src/locale.rs`, crate `shadow-a11y`): all visible library strings come from `Locale` (English default), supplied by `LocaleProvider`, read via `use_locale()`; never hardcode visible UI strings. The `Locale → shadow_editor::RteLocale` context bridge lives in **shadow-editor** (`editor/src/locale_bridge.rs`, re-exported by the facade as `shadow_design::locale::LocaleProvider` behind `rich_text`) — `shadow-a11y` has zero upward deps and the editor→a11y edge is downward per policy #313 (issue #318).
- **Optional props**: stateful components accept `#[props(optional)]` `Option<Signal<T>>` backed by `use_controllable_signal` (`hooks/src/util.rs`).

## 6. Showcase (`showcase/`)

- Routing: collapsed `enum Route` in `showcase/src/main.rs`, wrapped under `#[layout(Layout)]`.
- Single registry: `CATEGORIES` and `COMPONENTS` in `showcase/src/components/nav.rs` drive sidebar, `SearchPalette` (Ctrl+K), and `all_cargo_features()`.
- `ShowcaseTabs`: Playground, RSX Code snippet, API Props table. All showcase copy and rustdoc in concise English.

## 7. Dioxus 0.7, Concurrency & Component Rules

- Use `use_signal(|| init)`; props must be `Clone + PartialEq` with owned types (`String`, `Option<String>`, `Signal<T>`), never `&str`/`&[T]`.
- Call hooks unconditionally in the same order every render; never call hooks inside another hook's closure.
- Never hold `GenerationalRef`/`GenerationalRefMut`/`WriteLock` across `.await` (`clippy.toml`).
- `crate/Cargo.toml` warns on `must_use_candidate` and `return_self_not_must_use`; annotate getters/builders with `#[must_use]`.

### Adding a new component (checklist)
1. `crate/src/<name>.rs` (+ feature in `crate/Cargo.toml`: snake_case + kebab alias, internal deps, listed in `all`).
2. Export `pub mod` behind its feature; re-export in `pub mod prelude` (`crate/src/lib.rs`).
3. Support `theme` on/off, `Locale`, a11y, and optional state props via `use_controllable_signal`.
4. Add `crate/scss/components/_<name>.scss` + wire into `crate/scss/main.scss`.
5. Tests in `crate/tests/` when logic is non-trivial.
6. Showcase page + registration (`pages/mod.rs`, `Route`, `COMPONENTS`).
7. Update `README.md`, `crate/README.md`, and BOTH changelogs (see §8 release rule), then run `nu scripts/AI/6-verify.nu`.

## 8. Commands & Release Rule

Run from the workspace root inside the Nix dev shell (`flake.nix`):

```bash
nix develop                                         # Enter dev shell (or: nix develop --command <cmd>)
nu scripts/AI/6-verify.nu                           # Full verification suite
nu scripts/AI/3-check-classes.nu                    # RSX classes vs compiled SCSS
nu scripts/AI/4-audit-scss.nu --strict              # SCSS token/z-index hygiene audit
nu scripts/AI/5-audit-docs-and-i18n.nu --strict     # Feature/version/icon/CHANGELOG parity + English i18n
cargo check --workspace                             # Reviewer gates only — see cargo policy (§1.6)
cd showcase && dx serve                             # Showcase dev server with hot-reload
.tools/graphify/bin/graphify update .               # Refresh knowledge graph after code edits
nu deploy.nu                                        # Release web build + deploy (explicit request ONLY; destructive)
```

**Release rule**: every release updates `CHANGELOG.md` AND `crate/CHANGELOG.md` (kept identical apart from the mirror header) plus the Forgejo release body, in the same change that bumps versions. Never hardcode crate versions in docs/prose; audit scripts verify lockstep.

**README rule** (issue #315): README updates are part of the release checklist for every release — the root `README.md` set map/feature matrix and each member crate's `README.md` must match the shipped feature graph and public API in the same change that bumps versions.

## 9. WASM Size & Anti-Bloat Rules (Mandatory — pointer)

Full mandatory rules: **`docs/wasm-anti-bloat-rules.md`** (read before touching `icons/`, `showcase/`, workspace profiles, or generic hooks). Summary: zero-monomorphization icons (`default = []`, static lookup table); collapsed showcase router; external `.rs` snippets + `&'static [PropRow]`; devtools/logger behind opt-in `dev-tools`; preserve `[profile.wasm-release]`; generic hooks delegate immediately to concrete functions; chart shared frames in `charts/src/primitives.rs` (shadow-charts crate, issue #314); compact inline JS, no `#[allow(dead_code)]`; zero-warning policy.
