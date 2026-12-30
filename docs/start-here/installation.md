# Installation

Add `shadow-design` to your `Cargo.toml`. Prefer selective imports for
zero-bloat builds; use `all` only when you want the entire suite.

```toml
[dependencies]
# Selective zero-bloat import:
shadow-design = { version = "1.0", default-features = false, features = ["button", "card", "theme", "icon"] }

# Or enable the entire suite:
# shadow-design = { version = "1.0", features = ["all"] }
```

## Load the stylesheet

Shadow Design bundles a 100% pure-SCSS stylesheet as a Dioxus `Asset`. No
Node.js, npm, or Tailwind CLI is required:

```rust
use dioxus::prelude::*;
use shadow_design::prelude::*;

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: STYLES }
        NotificationProvider {
            MainContent {}
        }
    }
}
```

## Your first components

```rust
#[component]
fn MainContent() -> Element {
    let mut name = use_signal(String::new);
    rsx! {
        Stack {
            Heading { "Welcome to Shadow Design" }
            TextInput { value: name, placeholder: "Your name" }
            Button { variant: ButtonVariant::Primary, "Get started" }
        }
    }
}
```

## Feature flags at a glance

- **Foundations** (`a11y`, `hooks`, `tokens`) are default-on and forwarded
  automatically by the component features that need them.
- **Integrations** (`canvas`, `graph`, `rich_text`) are manual opt-in only —
  never part of `default`/`all`, so zero-config builds compile none of that code.
- Multi-word features also expose kebab-case aliases (e.g. `date_picker` /
  `date-picker`).

The authoritative, always-current list is
[`catalog/catalog.json`](https://source.shadowfenix.net/development/shadow-design/src/branch/main/catalog/catalog.json);
the README feature table renders the same data for humans.
