# shadow-a11y

Accessibility primitives for the Shadow Design set: unique element IDs, focus
management helpers, control sizes, and the shared locale system. It is one of
the three *foundation* crates extracted from the `shadow-design` facade (issue
#81) and sits at the bottom of the dependency graph — every other crate may
depend on it, it depends on none of them. See the
[workspace overview](https://source.shadowfenix.net/development/shadow-design)
for the full set map.

## Install

```sh
cargo add shadow-a11y
```

Or pull it in through the facade, where `a11y` is a default-on foundation
feature:

```toml
[dependencies]
shadow-design = { version = "1", default-features = false, features = ["a11y"] }
```

### Features of this crate

| Feature | Effect | Composition with the facade |
| :--- | :--- | :--- |
| *(default)* | No optional dependencies. | — |
| `serde` | Derives `Serialize`/`Deserialize` on the moved serializable items. | Forwarded automatically by the facade's own `serde` feature (`shadow-a11y?/serde`). |

## Quick start

```rust
use dioxus::prelude::*;
use shadow_a11y::{locale::use_locale, use_unique_id};

#[component]
fn Greeting() -> Element {
    // Deterministic-per-component unique id for aria wiring.
    let id = use_unique_id("greeting", None);
    // Locale defaults to English unless a `LocaleProvider` is above in the tree.
    let locale = use_locale();

    rsx! {
        p { id: "{id}", "{locale.format_char_count(3)}" }
    }
}
```

## Feature matrix

This crate has no component features — only the optional `serde` forwarding
feature above. Dependency direction follows policy #313 (main facade → external
crates only; this crate is a leaf): it depends solely on `dioxus` and, with
`serde`, on `serde`. It deliberately has **no upward dependency** on
`shadow-design` or `shadow-editor` (the former `Locale -> RteLocale` bridge was
moved to `shadow-editor` in issue #318).

## Theming

This crate ships no styles and consumes no `--sd-*` CSS variables. It is purely
behavioral: unique IDs, focus restore/scroll-lock hooks, the `ControlSize` enum
(which only emits structural BEM class modifiers), and locale strings. The
visual token contract lives in the crates that render UI.

## API overview

- `shadow_a11y::a11y` — `js_string`, `use_unique_id`, `ControlSize`,
  `AriaHeading`, `use_focus_restore`, `use_body_scroll_lock`. All items are
  also re-exported at the crate root.
- `shadow_a11y::locale` — `Locale` (`Locale::english()` default,
  `Locale::italian()`, and the `format_*` string helpers), `LocaleProvider`,
  `use_locale()`.

## Relationship to siblings

- **Depends on:** nothing inside the set (leaf crate).
- **Depended on by:** the `shadow-design` facade (re-exported at
  `shadow_design::a11y::*` / `shadow_design::locale::*`), `shadow-hooks`,
  `shadow-editor` (hosts the locale bridge), and `shadow-charts`.

## License

Dual-licensed under `MIT OR Apache-2.0`.

Repository: <https://source.shadowfenix.net/development/shadow-design>
