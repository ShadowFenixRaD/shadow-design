# Component Reference

One canonical page per component — **generated from metadata, not hand-written
prose**. The single source of truth is
[`catalog/catalog.json`](https://source.shadowfenix.net/development/shadow-design/src/branch/main/catalog/catalog.json),
which records every component's name, Cargo feature flag(s), category, showcase
route, description, and status. The same catalog renders the AI-facing
[llms.txt](../llms.txt) export — one approach for humans and AI alike.

## Status: pilot domain

Currently generated for the **Feedback & Status** domain (7 components):

- [Alert](feedback-status/alert.md)
- [Badge](feedback-status/badge.md)
- [Indicator](feedback-status/indicator.md)
- [Loading Overlay](feedback-status/loading-overlay.md)
- [Notification](feedback-status/notification.md)
- [Progress](feedback-status/progress.md)
- [Skeleton](feedback-status/skeleton.md)

## How generation works

```bash
# regenerate pages from the catalog:
python3 scripts/AI/generate_component_reference.py

# CI gate — fails when committed pages drift from the catalog:
python3 scripts/AI/generate_component_reference.py --check
python3 scripts/AI/check_doc_drift.py
```

To extend coverage to another domain, add it to `pilot_domains` in the catalog,
run the generator, and list the new pages under this track in `SUMMARY.md`.
Never edit generated pages by hand — the header banner on each page marks them
as generated artifacts.
