# Theming in Shadow Design

Shadow Design (`shadow-design`) uses a two-tier CSS Custom Properties (`--sd-*`) theme architecture built around two theme modes: **`Shadow`** (the zero-overhead CSS baseline) and **`Dynamic`** (a programmatic Rust token engine).

All styles are organized into an explicit CSS cascade layer stack (`crate/scss/_layers.scss`):

```scss
@layer sd-reset, sd-base, sd-components, sd-utilities, sd-theme, overrides;
```

---

## 1. Core Types & Architecture

| Symbol | Role |
| :--- | :--- |
| `ThemeKind` | `Shadow` (`[data-theme="shadow"]`, default) or `Dynamic` (`[data-theme="dynamic"]`). |
| `ThemeState` | Active theme state (`kind`, `color_scheme`, `dynamic: DynamicTheme`) stored in Dioxus context. |
| `ThemeProvider` | Provides `Signal<ThemeState>` and renders `<div class="sd-root" data-theme="..." data-sd-color-scheme="..." style="...">`. |
| `use_theme()` | Returns the reactive `Signal<ThemeState>` from context (with a root fallback). |
| `DynamicTheme` | Flat `BTreeMap<String, String>` of `--sd-*` CSS custom property overrides. |
| `DynamicThemeBuilder` | Fluent builder returned by `DynamicTheme::builder()`. |
| `ThemeManager` | Imperative helper methods (`set_token`, `apply`, `reset_to_shadow`, `set_scheme`) on `Signal<ThemeState>`. |
| `ColorScheme` | `Dark` (default, `data-sd-color-scheme="dark"`) or `Light` (`data-sd-color-scheme="light"`). |
| `RadiusPreset` | `Sharp` (`2px`), `Medium` (`4px`–`16px`), `Soft` (`8px`–`24px`). |
| `GlowLevel` | `Off` (`0`), `Subtle` (`0.5`), `Expressive` (`1.0`). |

---

## 2. The Built-in `Shadow` Theme (`[data-theme="shadow"]`)

`Shadow` is the default theme (`ThemeState::shadow()`). It requires zero runtime token computation and is defined directly in `@layer sd-theme` (`crate/scss/_tokens.scss` and `crate/scss/_theme_presets.scss`) under `:root, [data-theme="shadow"]`:

- **Pure-black void**: `--sd-surface-void: #000000`, layered through `--sd-surface-primary` (`#09090d`), `--sd-surface-secondary` (`#111118`), and `--sd-surface-tertiary` (`#181824`).
- **Ultraviolet accent**: `--sd-accent: #a855f7`, `--sd-accent-strong: #c084fc`, `--sd-glow-strength: 0.5`.
- **Light scheme**: Switching `data-sd-color-scheme="light"` (via `ThemeManager::set_scheme(theme, ColorScheme::Light)`) activates light surfaces (`#f4f4f6`..`#ededf2`) and light-mode contrast tokens.

```rust
use dioxus::prelude::*;
use shadow_design::prelude::*;

#[component]
pub fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: shadow_design::STYLES }

        ThemeProvider {
            // Defaults to ThemeState::shadow() -> data-theme="shadow"
            MyView {}
        }
    }
}
```

---

## 3. Programmatic `Dynamic` Themes in Rust

When you need runtime user customization, multi-tenant branding, or computed accent palettes in Rust, use `ThemeKind::Dynamic` backed by `DynamicTheme`.

### `DynamicTheme::empty()` and Exported Pure Functions

Start from an empty override map with `DynamicTheme::empty()` (or `DynamicTheme::shadow_base()` for a pre-populated dark baseline) and compose with the exported pure functions:

- `apply_accent_color(&mut DynamicTheme, hex: &str)` — validates `#RGB`/`#RRGGBB` and computes `--sd-primary-color`, `--sd-accent*`, `--sd-accent-rgb`, `--sd-accent-fg`, `--sd-focus-ring`, `--sd-highlight-color`, and `--sd-ring-color`.
- `set_surface_scale(&mut DynamicTheme, s0: &str, s1: &str, s2: &str, s3: &str)` — sets `--sd-surface-void` / `primary` / `secondary` / `tertiary` / `elevated` and `--sd-surface-0..3`.
- `set_color_scheme(&mut DynamicTheme, scheme: ColorScheme)` — updates `color_scheme` and applies default Dark or Light surface and text tokens.
- `set_radius_preset(&mut DynamicTheme, preset: RadiusPreset)` — sets `--sd-radius-xs..lg`.
- `set_glow_level(&mut DynamicTheme, level: GlowLevel)` — sets `--sd-glow-strength`.
- `apply_dynamic_overrides(&mut DynamicTheme, overrides: &[(&str, &str)])` — applies a batch of `(token, value)` pairs.

```rust
use shadow_design::prelude::*;

let mut custom = DynamicTheme::empty();
apply_accent_color(&mut custom, "#06b6d4");
set_surface_scale(&mut custom, "#030712", "#0f172a", "#1e293b", "#334155");
set_radius_preset(&mut custom, RadiusPreset::Soft);
set_glow_level(&mut custom, GlowLevel::Expressive);
set_color_scheme(&mut custom, ColorScheme::Dark);

let state = ThemeState::dynamic(custom);
```

### `DynamicTheme::builder()`

Use `DynamicTheme::builder()` for fluent construction:

```rust
use dioxus::prelude::*;
use shadow_design::prelude::*;

pub fn brand_theme() -> ThemeState {
    let dynamic = DynamicTheme::builder()
        .color_scheme(ColorScheme::Dark)
        .accent("#f59e0b")
        .surfaces("#070709", "#101014", "#17171d", "#202029")
        .radius(RadiusPreset::Medium)
        .glow(GlowLevel::Subtle)
        .token("--sd-border-default", "rgba(255, 255, 255, 0.2)")
        .build();

    ThemeState::dynamic(dynamic)
}

#[component]
pub fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: shadow_design::STYLES }
        ThemeProvider { theme: brand_theme(), MyView {} }
    }
}
```

### Runtime Mutations with `ThemeManager`

Inside any component under `ThemeProvider`, read `use_theme() -> Signal<ThemeState>` and mutate it with `ThemeManager`:

```rust
use dioxus::prelude::*;
use shadow_design::prelude::*;

#[component]
pub fn ThemeControls() -> Element {
    let theme = use_theme();

    rsx! {
        Button {
            onclick: move |_| ThemeManager::set_token(theme, "--sd-radius-md", "16px"),
            "Rounder Cards"
        }
        Button {
            onclick: move |_| {
                let next = match theme.read().color_scheme {
                    ColorScheme::Dark => ColorScheme::Light,
                    ColorScheme::Light => ColorScheme::Dark,
                };
                ThemeManager::set_scheme(theme, next);
            },
            "Toggle Light / Dark"
        }
        Button {
            variant: ButtonVariant::Ghost,
            onclick: move |_| ThemeManager::reset_to_shadow(theme),
            "Reset to Shadow"
        }
    }
}
```

- `ThemeManager::set_token(sig, name, value)` automatically switches `kind` to `ThemeKind::Dynamic` and sets the `--sd-*` token (normalizing names without a `--` prefix to `--sd-<name>`).
- `ThemeManager::apply(sig, dynamic)` activates a complete `DynamicTheme`.
- `ThemeManager::reset_to_shadow(sig)` restores `ThemeState::shadow()`, clearing inline CSS overrides.
- `ThemeManager::set_scheme(sig, scheme)` updates `color_scheme` for both `Shadow` and `Dynamic`.

---

## 4. SCSS Overlays (`@layer overrides`)

Because `overrides` is the final layer in `@layer sd-reset, sd-base, sd-components, sd-utilities, sd-theme, overrides;`, an application stylesheet can override any `Shadow` or component token cleanly without `!important` or specificity wars:

```scss
// Load after shadow_design::STYLES
@layer overrides {
  [data-theme="shadow"] {
    --sd-accent: #f59e0b;
    --sd-accent-strong: #fbbf24;
    --sd-accent-soft: rgba(245, 158, 11, 0.16);
    --sd-accent-border: rgba(245, 158, 11, 0.4);
    --sd-accent-glow: rgba(245, 158, 11, 0.35);
    --sd-focus-ring: #fbbf24;
    --sd-radius-md: 10px;
  }

  [data-sd-color-scheme="light"] {
    --sd-accent: #d97706;
    --sd-accent-strong: #b45309;
  }
}
```

You can also emit a `DynamicTheme` wrapped in `@layer overrides { :root { ... } }` from Rust via `dynamic_theme.to_css_variables()`.

---

## 5. SCSS Themes from Scratch (`@mixin sd-define-theme`)

To define a complete named CSS theme in SCSS (`[data-theme="<name>"]`), use the `@mixin sd-define-theme($name, $tokens)` helper from `crate/scss/_theme_presets.scss`:

```scss
@use 'theme_presets' as *;

@layer sd-theme {
  @include sd-define-theme('amber-studio', (
    '--sd-primary-color': #f59e0b,
    '--sd-accent': #f59e0b,
    '--sd-accent-default': #f59e0b,
    '--sd-accent-rgb': unquote('245, 158, 11'),
    '--sd-accent-strong': #fbbf24,
    '--sd-accent-soft': rgba(245, 158, 11, 0.16),
    '--sd-accent-soft-bg': rgba(245, 158, 11, 0.2),
    '--sd-accent-border': rgba(245, 158, 11, 0.4),
    '--sd-accent-fg': #000000,
    '--sd-accent-glow': rgba(245, 158, 11, 0.35),
    '--sd-focus-ring': #fbbf24,
    '--sd-highlight-color': rgba(245, 158, 11, 0.28),
    '--sd-ring-color': #f59e0b,
    '--sd-surface-void': #070709,
    '--sd-surface-primary': #101014,
    '--sd-surface-secondary': #17171d,
    '--sd-surface-tertiary': #202029,
    '--sd-radius-md': 12px,
    '--sd-glow-strength': 0.5,
  ));
}
```

Apply the theme by setting `data-theme="amber-studio"` on your root or scoped container element.
