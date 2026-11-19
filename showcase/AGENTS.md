# Showcase — Agent Instructions

This crate is part of the **Shadow Design** workspace.

For full workspace architecture, engineering rules, Dioxus 0.7 conventions, and Nushell verification scripts, see the root guide:
- **[AGENTS.md](../AGENTS.md)**

### Showcase-Specific Notes
- **Dev Server**: Run `dx serve` inside `showcase/` (or `dx serve -p showcase` from the workspace root). Dioxus compiles `shadow_design::STYLES` natively without external Node/Tailwind tooling.
- **Routes**: All pages are declared in `enum Route` in [showcase/src/main.rs](src/main.rs).
- **Navigation Registry**: The 9 balanced English categories (`CATEGORIES`) and component entries (`COMPONENTS`) live in [showcase/src/components/nav.rs](src/components/nav.rs) and drive the sidebar, `SearchPalette` (`Ctrl+K`), and `all_cargo_features()`.
- **Styling**: Library styles reside in `crate/scss/` and are linked via `shadow_design::STYLES`.
