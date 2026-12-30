# Agent Scripts (`scripts/AI/`)

Concise Nushell (`0.99.0`) automation scripts for `shadow-design`.

## Conventions

1. **Numbering (`<n>-<name>.nu`)**: Scripts are ordered sequentially (`1-lib.nu` .. `9-fix-i18n-mechanical.nu`) by dependency and workflow stage.
2. **Required Header**: Every `.nu` script MUST begin with a short `#` comment block stating:
   - Purpose / description
   - Usage (CLI invocation and flags)
   - Reused modules (`source` / `nu` calls)
3. **Mandatory Reuse (Low Token Footprint)**: Never duplicate path discovery, file globs, SCSS compilation, or check logic in ad-hoc commands or new scripts. Helpers live in `1-lib.nu` and are consumed through its **CLI dispatch** (`nu <path-to>/1-lib.nu <command> [args]`), reached from each consumer via the small `def lib` bootstrap block at the top of the script. Do NOT `source 1-lib.nu`: nushell resolves `source` paths at parse time against the caller's CWD, which breaks the documented `nu scripts/AI/<script>.nu` invocation from the workspace root (issue #110). Invoke sibling scripts via `nu` with absolute paths (or run `6-verify.nu` as the single entry point). Output is kept compact by default (`count`, `file:line` samples).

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
| 10 | `10-baseline-metrics.nu` | SCSS size metrics + `cargo llvm-lines` baselines for `shadow-design` and `showcase` | `1-lib.nu` |
| 11 | `11-audit-scss-bloat.nu` | Audits all `crate/scss/**/*.scss` for `@import`, `!important`, and byte sizes | `1-lib.nu` |
| 12 | `12-audit-theme-refs.nu` | Counts legacy theme-type references via `rg` (fallback `grep -rIl`) | `1-lib.nu` |
| 14 | `14-check-classes.nu` | Cross-references `sd-*` RSX tokens against SCSS selectors, pure-text scan (`--strict`) | `1-lib.nu` |
| 14 | `14-extract-snippets-and-static-tabs.nu` | Extracts RSX snippets and static tab definitions into external assets | — |
| 15 | `15-feature-umbrella-remap.nu` | Mechanically re-gates folded per-module `#[cfg]` sites in `crate/src/lib.rs` onto the issue #316 domain umbrellas (`--dry-run`) | `1-lib.nu` |
