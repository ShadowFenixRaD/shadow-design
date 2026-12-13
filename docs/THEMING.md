# Creating & Customizing Themes in Shadow Design

Shadow Design (`shadow-design`) uses a CSS Custom Properties (`--sd-*`) theme engine driven by `Theme`, `ThemeProvider`, and `use_theme()`. Every theme supports both **Dark** and **Light** modes (`ColorScheme::Dark` / `ColorScheme::Light`).

---

## 1. Core Concepts

| Type | Purpose |
| :--- | :--- |
| `Theme` | Holds all active theme tokens (`color_scheme`, `primary_color`, `radius_scale`, `elevation_style`, `glow_mode`, `surface_0..3`, and component overrides). |
| `ColorScheme` | `Dark` (default) or `Light`. Controls surface hierarchy, text contrast, borders, and light-mode accent adjustments. |
| `PrimaryColor` | `Violet`, `Obsidian`, `Crimson`, `Cyan`, `Emerald`, or `Custom { name, hex, css_prefix }`. |
| `RadiusScale` | `Sharp` (`2px`), `Medium` (`8px`–`10px`), `Soft` (`14px`). |
| `GlowMode` | `Off`, `Subtle`, `Expressive`. |
| `ElevationStyle` | `NeonGlow`, `HardBlock`, `SoftElevated`, `Flat`. |
| `ComponentOverride` | Level-2 per-component class/variant overrides. |

---

## 2. Using Built-in Presets (Dark & Light)

All built-in presets default to Dark mode, and each has a Light-mode constructor as well as fluent `.with_color_scheme(...)` / mutating `.apply_color_scheme(...)` helpers:

```rust
use shadow_design::prelude::*;

// Dark presets (default)
let dark_shadow   = Theme::shadow();
let dark_obsidian = Theme::obsidian();
let dark_crimson  = Theme::crimson();
let dark_cyan     = Theme::cyan();
let dark_emerald  = Theme::emerald();

// Light presets
let light_shadow   = Theme::shadow_light();
let light_obsidian = Theme::obsidian_light();
let light_crimson  = Theme::crimson_light();
let light_cyan     = Theme::cyan_light();
let light_emerald  = Theme::emerald_light();

// Or convert any preset at any time:
let custom_light = Theme::obsidian().with_color_scheme(ColorScheme::Light);
```

---

## 3. Creating a Custom Theme with `Theme::builder()`

Use `Theme::builder()` to create a brand-specific theme with a custom HEX accent, custom surfaces, radius, glow, and optional Level-2 component overrides:

```rust
use dioxus::prelude::*;
use shadow_design::prelude::*;

pub fn my_brand_theme(scheme: ColorScheme) -> Theme {
    Theme::builder()
        .name("Amber Studio")
        .color_scheme(scheme)
        .primary_color(PrimaryColor::custom("Amber", "#f59e0b"))
        .radius_scale(RadiusScale::Medium)
        .glow_mode(GlowMode::Subtle)
        .build()
}

#[component]
pub fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: shadow_design::STYLES }

        ThemeProvider {
            theme: my_brand_theme(ColorScheme::Light),
            // Optional: persist user changes in localStorage (requires `serde` feature)
            // persist_key: "my-app-theme".to_string(),
            MyView {}
        }
    }
}
```

### Custom Surfaces (`surface_0..3`)
If you override `surface_0`..`surface_3` manually, `apply_color_scheme` preserves your custom values instead of overwriting them with the default dark/light palette.

---

## 4. Switching Themes & Dark/Light Mode at Runtime

Inside any component wrapped by `ThemeProvider`, call `use_theme()` to read or mutate the active `Signal<Theme>`:

```rust
use dioxus::prelude::*;
use shadow_design::prelude::*;

#[component]
pub fn ThemeToggleButton() -> Element {
    let mut theme = use_theme();
    let is_light = theme().color_scheme == ColorScheme::Light;

    rsx! {
        Button {
            variant: ButtonVariant::Secondary,
            onclick: move |_| {
                let next = if is_light { ColorScheme::Dark } else { ColorScheme::Light };
                theme.write().apply_color_scheme(next);
            },
            if is_light { "Switch to Dark" } else { "Switch to Light" }
        }
    }
}
```

> **Note:** Always use `theme.write().apply_color_scheme(next)` rather than assigning `theme.write().color_scheme = next` directly, so default dark surfaces (`#000000`, `#09090d`, `#111118`, `#181824`) automatically transition to light surfaces (`#f4f4f6`, `#ffffff`, `#f8f8fa`, `#ededf2`) and back.

---

## 5. Adding a New Built-in Preset to the Library

To contribute a new first-class preset to `shadow-design`:

1. **`crate/src/theme.rs`**:
   - Add a `PrimaryColor` variant (or use `PrimaryColor::custom_with_prefix(...)`).
   - Add both Dark and Light accent token branches in `Theme::css_variable_declarations(&self)`.
   - Add `Theme::<name>()` and `Theme::<name>_light()` constructors.
   - Add unit tests verifying both Dark and Light CSS variable output.
2. **`crate/scss/_theme_presets.scss`** (inside `@layer sd-theme`):
   - Add `.sd-theme-<name>, [data-sd-theme="<name>"] { ... }` for Dark mode.
   - Add `.sd-scheme-light.sd-theme-<name>, [data-sd-color-scheme="light"] .sd-theme-<name>, [data-sd-color-scheme="light"][data-sd-theme="<name>"] { ... }` for Light mode.
3. **Verify**:
   - Run `nu scripts/AI/4-audit-scss.nu --strict` and `cargo test --workspace`.
