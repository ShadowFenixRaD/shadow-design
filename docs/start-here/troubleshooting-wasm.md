# Troubleshooting WASM Builds

Shadow Design targets `wasm32-unknown-unknown` with an aggressive size budget.
The authoritative rules live in the repo's
[WASM Anti-Bloat Rules](../wasm-anti-bloat-rules.md) — this page collects the
most common symptoms and fixes.

## My bundle is huge

1. **Drop `default-features = false` habits**: enable only the component
   features you actually use instead of `all`.
2. **Check for accidental integration deps**: `canvas`, `graph`, and
   `rich_text` are opt-in; if you did not ask for them, they should be absent
   from `cargo tree`.
3. **Release profile matters**: build with `--release` (the workspace release
   profile enables `lto`, `opt-level = "z"`, and stripping).

## Styles are missing

Link the bundled asset exactly once at the app root:

```rust
document::Link { rel: "stylesheet", href: STYLES }
```

There is no separate CSS pipeline — if you expected a compiled stylesheet on
disk, that is by design (pure SCSS shipped as a Dioxus `Asset`).

## Still stuck?

Open an issue with your `Cargo.toml` dependency block and the output of
`cargo tree -p shadow-design`.
