# shadow-tokens

Reactive theming engine for the Shadow Design set: theme state, dynamic
`--sd-*` design tokens, presets (color scheme, radius, glow), and the
`ThemeProvider`. It is one of the three *foundation* crates extracted from the
`shadow-design` facade (issue #81). See the
[workspace overview](https://source.shadowfenix.net/development/shadow-design)
for the full set map.

## Install

```sh
cargo add shadow-tokens
```

Or through the facade, where `tokens` is a default-on foundation feature and
the user-facing `theme` feature forwards it:

```toml
[dependencies]
shadow-design = { version = "1", default-features = false, features = ["tokens"] }
```

### Features of this crate

| Feature | Effect | Composition with the facade |
| :--- | :--- | :--- |
| *(default)* | No optional dependencies. | — |
| `serde` | Derives `Serialize`/`Deserialize` on the moved serializable theme items. | Forwarded automatically by the facade's own `serde` feature (`shadow-tokens?/serde`). |

## Quick start

```rust
use dioxus::prelude::*;
use shadow_tokens::theme::{DynamicTheme, RadiusPreset, ThemeProvider, ThemeState};

#[component]
fn App() -> Element {
    let theme = DynamicTheme::builder()
        .accent("#f59e0b")
        .radius(RadiusPreset::Soft)
        .build();

    rsx! {
        ThemeProvider {
            theme: ThemeState::dynamic(theme),
            // children render against the overridden tokens
        }
    }
}
```

## Feature matrix

This crate has no component features — only the optional `serde` forwarding
feature above. Dependency direction follows policy #313: leaf crate depending
solely on `dioxus` and (with `serde`) `serde`; no dependency on any other set
crate.

## Theming

This crate **is** the producer side of the `--sd-*` contract documented in
[`docs/THEMING.md`](https://source.shadowfenix.net/development/shadow-design/src/branch/main/docs/THEMING.md):

- `ThemeState::shadow()` binds the built-in dark default via
  `data-theme="shadow"`; `ThemeState::dynamic(...)` binds
  `data-theme="dynamic"`.
- `ThemeProvider` renders the root element with the theme attributes and emits
  the active `DynamicTheme` as inline CSS variables (scoped) or wrapped in
  `@layer overrides` (`to_inline_css_variables()` / `to_css_variables()`).
- `DynamicTheme` is a flat map of `--sd-*` token overrides
  (`--sd-surface-*`, `--sd-accent-*`, `--sd-border-*`, `--sd-shadow-*`,
  `--sd-glow-strength`, …); the builder re-derives the accent palette and
  exposes helpers like `apply_accent_color`, `set_color_scheme`,
  `set_radius_preset`, `set_glow_level`, and `set_surface_scale`.

The SCSS token sources themselves stay in the `shadow-design` facade crate,
because the user-facing `STYLES` asset resolves relative to that package.

## API overview

- `ThemeProvider` / `use_theme()` — context provider and reactive accessor for
  `Signal<ThemeState>`.
- `ThemeState`, `ThemeManager` (`set_token`, `apply`, `reset_to_shadow`,
  `set_scheme`) — state container and imperative helpers.
- `DynamicTheme`, `DynamicThemeBuilder`, token validators
  (`is_valid_token_name`, `is_valid_token_value`, `is_emit_safe_token_value`).
- Presets: `ThemeKind`, `ColorScheme`, `RadiusPreset`, `GlowLevel`, plus color
  utilities (`is_valid_hex_color`, `hex_to_rgb`, `contrast_fg`).

## Relationship to siblings

- **Depends on:** nothing inside the set (leaf crate).
- **Depended on by:** the `shadow-design` facade (`theme` feature forwards
  `tokens`; re-exported at `shadow_design::theme::*`). Every styled crate in
  the set consumes the tokens this engine emits.

## License

Dual-licensed under `MIT OR Apache-2.0`.

Repository: <https://source.shadowfenix.net/development/shadow-design>
