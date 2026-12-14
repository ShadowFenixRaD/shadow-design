# `./scripts/AI/` — Nushell Automation Scripts

| Script | Description |
| :--- | :--- |
| `10-baseline-metrics.nu` | Measures total SCSS bytes/files and top `cargo llvm-lines` functions for `shadow-design` and `showcase`. |
| `11-audit-scss-bloat.nu` | Audits all `.scss` files in `crate/scss/` for `@import`, `!important`, and total byte size. |
| `12-audit-theme-refs.nu` | Counts remaining references to legacy theme types (`PrimaryColor`, `GlowMode`, `ElevationStyle`, `RadiusScale`, `ComponentOverride`, etc.). |
