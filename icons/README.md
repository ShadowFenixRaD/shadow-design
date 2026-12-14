# Shadow Icons (`shadow-icons`)

Agnostic icon proxy crate for **Dioxus 0.7** supporting built-in geometric SVGs and external icon packs (`Phosphor`, `icons`, `dioxus-icons`, `dioxus-icon-component`).

---

## Installation

Add `shadow-icons` to your `Cargo.toml`:

```toml
[dependencies]
# Default configuration (enables `pack-dioxus-icons-phosphor`):
shadow-icons = { version = "0.1.0" }

# Or use only built-in geometric SVG icons (zero external icon pack dependencies):
# shadow-icons = { version = "0.1.0", default-features = false }
```

---

## Cargo Feature Flags

| Feature | Default | Description |
| :--- | :---: | :--- |
| `pack-dioxus-icons-phosphor` | Yes | Enables `IconPack::Phosphor` via `dioxus-icons-phosphor` (implies `pack-dioxus-icon-component`) |
| `pack-icons` | No | Enables `IconPack::Icons` via `icons` |
| `pack-dioxus-icons` | No | Enables `IconPack::DioxusIcons` via `dioxus-icons` |
| `pack-dioxus-icon-component` | No | Enables `IconPack::DioxusIconComponent` via `dioxus-icon-component` |

---

## Usage Examples

### Typed Icon Components

Import `shadow_icons::*` to use typed icon components directly in RSX:

```rust
use dioxus::prelude::*;
use shadow_icons::*;

#[component]
pub fn Toolbar() -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            MenuIcon { size: 18 }
            SearchIcon { size: 16, label: Some("Search".to_string()) }
            CheckIcon { size: 16, color: Some("#a855f7".to_string()) }
        }
    }
}
```

### Generic `Icon` and Polymorphic `SvgIcon`

```rust
use dioxus::prelude::*;
use shadow_icons::*;

#[component]
pub fn StatusBadge(icon: SvgIcon) -> Element {
    rsx! {
        div { class: "inline-flex items-center gap-1.5",
            Icon { kind: IconKind::ShieldCheck, size: 16 }
            RenderSvgIcon { icon, size: 16 }
        }
    }
}
```

### Switching Icon Packs Globally or Per-Icon

```rust
use dioxus::prelude::*;
use shadow_icons::*;

// Set the global default pack at startup:
set_default_icon_pack(IconPack::Phosphor);
let current = default_icon_pack();

// Or override per icon instance:
rsx! {
    CheckIcon { pack: IconPack::Shadows, size: 16 }
}
```

### External Pack Adapters

- `SvgIcon::from_icons(icon: icons::IconType)` (requires `pack-icons`)
- `SvgIcon::from_dioxus_icons(element: Element)` (requires `pack-dioxus-icons`)
- `SvgIcon::from_icon_shape(icon: impl IconShape)` (requires `pack-dioxus-icon-component`)

---

## Props Reference

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `pack` | `Option<IconPack>` | `None` (`default_icon_pack()`) | Override icon pack for this instance |
| `size` | `u32` | `16` | Width and height in pixels |
| `width` | `Option<u32>` | `None` (falls back to `size`) | Custom width in pixels |
| `height` | `Option<u32>` | `None` (falls back to `size`) | Custom height in pixels |
| `filled` | `bool` | `false` | Fill icon with `currentColor` when supported |
| `color` | `Option<String>` | `None` | Inline CSS color override |
| `class` | `String` | `""` | Additional CSS classes |
| `label` | `Option<String>` | `None` | Accessible `aria-label` (sets `role="img"`; otherwise `aria-hidden="true"`) |

---

## License

Dual-licensed under `MIT OR Apache-2.0`.
