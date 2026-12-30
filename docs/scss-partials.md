# SCSS Architecture Reference — Core Partials

Detailed reference table referenced by `AGENTS.md` §4 (moved out of AGENTS.md, issue #318). All styles live in `crate/scss/` and are exported as a Dioxus `Asset` (`STYLES`) from `crate/src/lib.rs`.

## Core SCSS Partials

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

## Styling Rules

- Component classes use the `sd-` prefix with BEM naming (`.sd-btn--primary`, `.sd-card__header`).
- Place every rule inside its proper cascade layer (`sd-components` for components, `sd-utilities` for utilities, `sd-theme` for `--sd-*` tokens).
- Use single-source `--sd-*` CSS custom properties; avoid hardcoded violet/dark color leaks in component SCSS (`nu scripts/AI/4-audit-scss.nu`).
- Verify RSX class tokens against compiled SCSS with `nu scripts/AI/3-check-classes.nu`.
- Keep `Card` (`overflow_hidden: false` by default) free of clipping so floating overlays render cleanly; use `DropdownPlacement` when anchoring near container bottoms.
