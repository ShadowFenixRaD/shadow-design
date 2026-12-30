# `./scripts/AI/` — Nushell Automation Scripts

| Script | Description |
| :--- | :--- |
| `10-baseline-metrics.nu` | Measures total SCSS bytes/files and top `cargo llvm-lines` functions for `shadow-design` and `showcase`. |
| `11-audit-scss-bloat.nu` | Audits all `.scss` files in `crate/scss/` for `@import`, `!important`, and total byte size. |
| `12-audit-theme-refs.nu` | Counts remaining references to legacy theme types (`PrimaryColor`, `GlowMode`, `ElevationStyle`, `RadiusScale`, `ComponentOverride`, etc.). |
| `check_doc_drift.py` | CI doc-drift gate (issue #317): catalog/catalog.json versions, Cargo features, and showcase routes must stay in sync (Python ≥ 3.11, no cargo needed). |
| `generate_component_reference.py` | Renders wiki component-reference pages from the catalog (`--check` verifies committed pages; `--domain` limits scope). |
| `generate_llms_txt.py` | Renders docs/llms.txt (AI-facing export) from the same catalog (`--check` available). |
