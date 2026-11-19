# Agent Scripts (`scripts/AI/`)

Concise Nushell (`0.99.0`) automation scripts for `shadow-design`.

## Conventions

1. **Numbering (`<n>-<name>.nu`)**: Scripts are ordered sequentially (`1-lib.nu` .. `9-fix-i18n-mechanical.nu`) by dependency and workflow stage.
2. **Required Header**: Every `.nu` script MUST begin with a short `#` comment block stating:
   - Purpose / description
   - Usage (CLI invocation and flags)
   - Reused modules (`source` / `nu` calls)
3. **Mandatory Reuse (Low Token Footprint)**: Never duplicate path discovery, file globs, SCSS compilation, or check logic in ad-hoc commands or new scripts. Always `source 1-lib.nu` for helpers and invoke sibling scripts via `nu` (or run `6-verify.nu` as the single entry point). Output is kept compact by default (`count`, `file:line` samples).

## Script Index

| # | Script | Role | Reuses |
| :--- | :--- | :--- | :--- |
| 1 | `1-lib.nu` | Shared helpers (`workspace-root`, `sass-cmd`, `graphify-bin`, `scss-component-files`, `crate-rs-files`, `showcase-rs-files`, `apply-replacements`) | — |
| 2 | `2-compile-scss.nu` | Compiles `crate/scss/main.scss` -> `target/compiled_styles.css` | `1-lib.nu` |
| 3 | `3-check-classes.nu` | Verifies RSX `class:` / `class_modifiers:` tokens against compiled CSS (`class -> file:line`, exits 1 on missing) | `1-lib.nu`, `2-compile-scss.nu` |
| 4 | `4-audit-scss.nu` | Audits `crate/scss/components/*.scss` (violet leaks, overlay `z-index`, `font-family`, `border-radius`, neutral borders; `--strict`) | `1-lib.nu` |
| 5 | `5-audit-docs-and-i18n.nu` | Audits Cargo feature docs/nav parity, version parity, `IconKind` count parity, `CHANGELOG.md` parity, and residual Italian text (`--strict`) | `1-lib.nu` |
| 6 | `6-verify.nu` | Full verification runner: scripts `3`–`5`, `cargo check/clippy/test`, feature-isolation checks, optional `--update-graph` | `1-lib.nu`, `3`, `4`, `5` |
| 7 | `7-fix-scss-tokens.nu` | Mechanically migrates `crate/scss/components/*.scss` onto `--sd-*` tokens and `z()` layers (`--dry-run`) | `1-lib.nu` |
| 8 | `8-fix-showcase-mechanical.nu` | Mechanically fixes missing RSX classes, arbitrary shadows/hexes, non-swatch purple leaks, and high-frequency Italian boilerplate in `showcase/src/` (`--dry-run`) | `1-lib.nu` |
| 9 | `9-fix-i18n-mechanical.nu` | Mechanically translates scoped `crate/src/` comments and recurring `showcase/src/pages/` Italian boilerplate to English (`--dry-run`) | `1-lib.nu` |
