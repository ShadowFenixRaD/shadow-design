# WASM Size & Anti-Bloat Rules (Mandatory)

Source of truth referenced by `AGENTS.md` §9 (issue #318 deduplicated this block, which was pasted 8x inside AGENTS.md). Read these rules before touching `icons/`, `showcase/`, the workspace profiles, or generic hooks in `crate/src/`.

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
   - Shared chart SVG frames, grids, axes, legends, and tooltips MUST live in `charts/src/primitives.rs` (the extracted `shadow-charts` crate, issue #314 — the old `crate/src/chart/` path no longer exists).
   - Keep inline JS `eval(...)` strings compact/minified, and never add `#[allow(dead_code)]` (remove unused code or `#[cfg(...)]`-gate it instead).
6. **Zero-Warning Policy**:
   - Every change must pass `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` with 0 errors and 0 warnings (run by reviewers; agents never run cargo locally — see the coder brief / PR gate policy).
