# Shadow Design — Showcase App

Interactive documentation and live playground for the **Shadow Design** (`0.5.0`) UI component library built with **Dioxus 0.7**.

## Local Development

The showcase compiles the library stylesheet (`shadow_design::STYLES`) directly through Dioxus 0.7's native `asset!()` pipeline—no Node.js, npm, or Tailwind CLI required:

```bash
cd showcase
dx serve
```

Run on desktop:

```bash
dx serve --platform desktop
```

## Architecture Highlights

- **100% Pure SCSS**: All styles live in `crate/scss/` using cascade layers (`@layer sd-reset, sd-base, sd-components, sd-utilities, sd-theme;`) and self-contained `--sd-*` CSS custom properties.
- **Reactive Theme Engine**: Interactive **Theme Builder** (`/theme-builder`) with 6 presets (`Ultraviolet Shadow` default `#000000` void, `Obsidian Titanium`, `Crimson Phoenix`, `Cyber Cyan`, `Emerald Matrix`, and `Cartoon Pop`), custom HEX accents, radius scales, elevation styles, and JSON import/export.
- **Organized Navigation**: 9 balanced English categories (`CATEGORIES`) covering 89 entries with instant `Ctrl+K` fuzzy search (`SearchPalette`), live playgrounds, RSX code snippets, and API props tables (`ShowcaseTabs`).
