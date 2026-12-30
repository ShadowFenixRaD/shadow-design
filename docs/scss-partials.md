# SCSS Architecture Reference — Core Partials

Detailed reference table referenced by `AGENTS.md` §4 (moved out of AGENTS.md, issue #318). All styles live in `crate/scss/` and are exported as a Dioxus `Asset` (`STYLES`) from `crate/src/lib.rs`.

## Core SCSS Partials

| File | Role |
| :--- | :--- |
| `main.scss` | Master entrypoint (zero-config `STYLES`): foundations via `_core.scss` + every `components/_*.scss` partial |
| `_core.scss` | Foundations-only entrypoint (`CORE_STYLES`, issue #316 W2): layers/tokens/variables/fonts/zindex/mixins/reset/animations/utilities/theme_presets + `:root` mappings and micro-scrollbars — no component rules |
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

## Z-Index Layers

Never use raw numeric `z-index` values: use `z('<layer>')` in SCSS or `.z-layer-*` in RSX.

| Layer | Value |
| :--- | :--- |
| `base` | 0 |
| `sticky` | 20 |
| `header` | 30 |
| `loading-overlay` | 50 |
| `speed-dial` / `affix` | 60 |
| `drawer` | 70 |
| `modal` | 80 |
| `notification` | 90 |
| `coachmark` | 95 |
| `tooltip` | 100 |
| `popover` | 990 |
| `dropdown` / `context-menu` | 1000 |
| `command-palette` | 1050 |

## Style Bundles & Shipped-CSS Reality (issue #316 W2)

Cargo feature selection does **not** trim the shipped CSS. Ruling (Christian, 2026-12-29):
per-domain automatic SCSS selection was rejected after investigation because the Dioxus 0.7
asset pipeline (manganis) resolves `asset!()` paths at macro-expansion time with no
feature-conditional support, and a `build.rs`-generated filtered entrypoint cannot work for
crates.io consumers (registry sources are read-only). The fallback — a few honest bundles plus
documented sizes — is what ships:

| Bundle | Asset constant | Contents | Compiled size (dart-sass, 2026-12-30) |
| :--- | :--- | :--- | :--- |
| Monolith (default, zero-config) | `shadow_design::STYLES` | foundations + all component partials | ≈ 573 KB raw / **≈ 58 KB gzip** |
| Foundations only | `shadow_design::CORE_STYLES` | `_core.scss` (tokens, reset, utilities, presets…) | ≈ 305 KB raw / **≈ 30 KB gzip** |
| Charts | `shadow_design::CHART_STYLES` (re-export of `shadow_charts::STYLES`) | chart suite styles (own crate since #324) | see `charts/` |
| Canvas | `shadow_canvas::STYLES` (own crate) | canvas styles | see `shadow-canvas/` |

Link `CORE_STYLES` **instead of** `STYLES` (never both). The monolith gzip size is a known,
documented trait of the zero-tooling pipeline: component partials are mutually independent
(no cross-partial imports), so unused component CSS is inert — it only costs bytes.

## Styling Rules

- Component classes use the `sd-` prefix with BEM naming (`.sd-btn--primary`, `.sd-card__header`).
- Place every rule inside its proper cascade layer (`sd-components` for components, `sd-utilities` for utilities, `sd-theme` for `--sd-*` tokens).
- Use single-source `--sd-*` CSS custom properties; avoid hardcoded violet/dark color leaks in component SCSS (`nu scripts/AI/4-audit-scss.nu`).
- Verify RSX class tokens against compiled SCSS with `nu scripts/AI/3-check-classes.nu`.
- Keep `Card` (`overflow_hidden: false` by default) free of clipping so floating overlays render cleanly; use `DropdownPlacement` when anchoring near container bottoms.
