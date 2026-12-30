# shadow-hooks

Utility Dioxus hooks and shared helpers for the Shadow Design set:
click-outside, hotkeys, debounce/throttle, clipboard, idle detection,
intersection observation, local storage, media queries, window scroll — plus
the controllable-signal helper used across the whole set. It is one of the
three *foundation* crates extracted from the `shadow-design` facade (issue
#81). See the [workspace overview](https://source.shadowfenix.net/development/shadow-design)
for the full set map.

## Install

```sh
cargo add shadow-hooks
```

Or through the facade, where `hooks` is a default-on foundation feature:

```toml
[dependencies]
shadow-design = { version = "1", default-features = false, features = ["hooks"] }
```

### Features of this crate

This crate declares no features of its own. Dependency direction follows
policy #313: it depends only on `dioxus`, `serde_json`, and the leaf foundation
crate `shadow-a11y` — never on the facade or any component crate.

## Quick start

```rust
use dioxus::prelude::*;
use shadow_hooks::hooks::use_debounced_signal;

#[component]
fn SearchBox() -> Element {
    let query = use_signal(String::new);
    // Debounce keystrokes: downstream effects see the settled value only.
    let debounced = use_debounced_signal(query, 300);

    rsx! {
        input {
            value: "{query}",
            oninput: move |e| query.set(e.value()),
            "aria-label": "{debounced}",
        }
    }
}
```

## Feature matrix

No crate-level features; the facade's `hooks` feature simply pulls this crate
in (`hooks = ["dep:serde_json", "dep:shadow-hooks"]`), and every facade
component feature whose modules use hooks forwards `"hooks"`, so selecting
components without defaults yields exactly the required closure.

## Theming

This crate ships no styles and consumes no `--sd-*` CSS variables. It is purely
behavioral.

## API overview

- `shadow_hooks::hooks` — `use_click_outside`, `use_clipboard` /
  `UseClipboard`, `use_debounced_signal`, `use_throttle`, `use_hotkey`,
  `use_idle`, `use_intersection_observer`, `use_local_storage`,
  `use_media_query`, `use_window_scroll` / `UseWindowScroll`.
- `shadow_hooks::util` — `use_controllable_signal` (the optional-prop pattern
  used by stateful components across the set) and `use_prop_signal`.
- `shadow_hooks::listener_task` — `RecvTaskSlot`, the stale-task cancellation
  helper behind the listener-style hooks.

## Relationship to siblings

- **Depends on:** `shadow-a11y` (leaf foundation).
- **Depended on by:** the `shadow-design` facade (re-exported at
  `shadow_design::hooks::*`; private shims keep the historical
  `crate::util` / `crate::listener_task` paths) and `shadow-charts`
  (controllable-signal util).

## License

Dual-licensed under `MIT OR Apache-2.0`.

Repository: <https://source.shadowfenix.net/development/shadow-design>
