# Geist / Geist Mono — self-hosted font binaries (DS-08)

The `@font-face` rules in [`../_fonts.scss`](../_fonts.scss) reference the
woff2 files in **this directory**. The binaries are intentionally **not** in
the repository; download them manually with the exact URLs below and save each
one **next to this README.md** (i.e. `crate/scss/fonts/`) under the exact
target filename:

| Target filename           | Download URL                                                                 | Weight |
| ------------------------- | ---------------------------------------------------------------------------- | ------ |
| `geist-400.woff2`         | `https://cdn.jsdelivr.net/fontsource/fonts/geist@latest/latin-400-normal.woff2`     | 400    |
| `geist-500.woff2`         | `https://cdn.jsdelivr.net/fontsource/fonts/geist@latest/latin-500-normal.woff2`     | 500    |
| `geist-600.woff2`         | `https://cdn.jsdelivr.net/fontsource/fonts/geist@latest/latin-600-normal.woff2`     | 600    |
| `geist-700.woff2`         | `https://cdn.jsdelivr.net/fontsource/fonts/geist@latest/latin-700-normal.woff2`     | 700    |
| `geist-800.woff2`         | `https://cdn.jsdelivr.net/fontsource/fonts/geist@latest/latin-800-normal.woff2`     | 800    |
| `geist-mono-400.woff2`    | `https://cdn.jsdelivr.net/fontsource/fonts/geist-mono@latest/latin-400-normal.woff2` | 400    |
| `geist-mono-500.woff2`    | `https://cdn.jsdelivr.net/fontsource/fonts/geist-mono@latest/latin-500-normal.woff2` | 500    |
| `geist-mono-600.woff2`    | `https://cdn.jsdelivr.net/fontsource/fonts/geist-mono@latest/latin-600-normal.woff2` | 600    |
| `geist-mono-700.woff2`    | `https://cdn.jsdelivr.net/fontsource/fonts/geist-mono@latest/latin-700-normal.woff2` | 700    |

One-liner (run from this directory):

```bash
base=https://cdn.jsdelivr.net/fontsource/fonts
curl -fLO "$base/geist@latest/latin-400-normal.woff2" && mv latin-400-normal.woff2 geist-400.woff2
curl -fLO "$base/geist@latest/latin-500-normal.woff2" && mv latin-500-normal.woff2 geist-500.woff2
curl -fLO "$base/geist@latest/latin-600-normal.woff2" && mv latin-600-normal.woff2 geist-600.woff2
curl -fLO "$base/geist@latest/latin-700-normal.woff2" && mv latin-700-normal.woff2 geist-700.woff2
curl -fLO "$base/geist@latest/latin-800-normal.woff2" && mv latin-800-normal.woff2 geist-800.woff2
curl -fLO "$base/geist-mono@latest/latin-400-normal.woff2" && mv latin-400-normal.woff2 geist-mono-400.woff2
curl -fLO "$base/geist-mono@latest/latin-500-normal.woff2" && mv latin-500-normal.woff2 geist-mono-500.woff2
curl -fLO "$base/geist-mono@latest/latin-600-normal.woff2" && mv latin-600-normal.woff2 geist-mono-600.woff2
curl -fLO "$base/geist-mono@latest/latin-700-normal.woff2" && mv latin-700-normal.woff2 geist-mono-700.woff2
```

Source project: Geist and Geist Mono are OFL-licensed from
[`vercel/geist-font`](https://github.com/vercel/geist-font); the URLs above are
the [Fontsource](https://fontsource.org) static woff2 builds (`latin` subset).
Keep the upstream `OFL.txt` alongside if redistributing the binaries.

## Asset pipeline — follow-up (outside this directory)

`crate/src/lib.rs` currently exposes only `pub const STYLES: Asset =
asset!("/scss/main.scss")`, and `crate/Cargo.toml` includes `"scss/**/*"` in
`package.include`. Whether the woff2 files placed here are served automatically
depends on how Dioxus 0.7's `asset!()` macro rewrites the SCSS pipeline:

- `url('fonts/geist-*.woff2')` in `_fonts.scss` resolves **relative to the
  compiled stylesheet URL** once dart-sass emits the CSS. If Dioxus serves the
  compiled CSS under a path that keeps `scss/` as the base directory, the
  relative URLs resolve with no further changes.
- If they do not resolve (fonts 404 in devtools Network tab), the follow-up
  change is in **`crate/src/lib.rs`** (do NOT edit from this workstream): add
  explicit assets next to `STYLES`, e.g.

  ```rust
  pub const FONT_GEIST_400: Asset = asset!("/scss/fonts/geist-400.woff2");
  // ... one per file
  ```

  and either let the consumer link them or emit the `@font-face` via a small
  `document::Link`/component that injects the correct absolute `href`.
- Verify after downloading: `cd showcase && dx serve`, open DevTools →
  Computed → Rendered Fonts should show **Geist** / **Geist Mono** on any
  component.