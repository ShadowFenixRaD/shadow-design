# Contributing & Architecture

How the library is built, released, and kept honest.

## Feature-flag policy

Every component is gated behind an independent Cargo feature flag:

- **Foundations** (`a11y`, `hooks`, `tokens`) are default-on and bundled by
  `all`; component features forward exactly the foundations they use.
- **Integrations** (`canvas`, `graph`, `rich_text`) are manual opt-in only —
  deliberately excluded from `default`/`all` so zero-config builds compile no
  integration code (library-neutrality ruling). `graph` forwards `canvas`,
  keeping exactly one dependency edge.
- Aliases: `icons` → `icon`, `editor` → `rich_text`; multi-word features also
  expose kebab-case spellings.

## Documentation pipeline (anti-rot)

- `catalog/catalog.json` is the single source of truth for component metadata.
- Wiki reference pages and `llms.txt` are generated from it; the README matrix
  mirrors the same data.
- CI gates (`scripts/AI/check_doc_drift.py`, generator `--check` modes) fail on
  version drift, phantom feature flags, or broken showcase routes.

## Releasing

Crates version in lockstep with the workspace (`1.0.0-alpha.2` at time of
writing). A unified-version release updates wiki/catalog artifacts as part of
the release checklist — catalog updates are not optional follow-up work.

## WASM

See [WASM Anti-Bloat Rules](../wasm-anti-bloat-rules.md) for the size-budget
rules enforced during review.

## AI agents

`AGENTS.md` at the repo root is the canonical agent guide; `docs/llms.txt` is
the machine-readable component export derived from the same catalog as this wiki.
