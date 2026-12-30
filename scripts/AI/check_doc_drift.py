#!/usr/bin/env python3
# Description: CI doc-drift gate (issue #317). Enforces catalog/catalog.json as
#   the single source of truth without running cargo:
#     1. version lockstep — every workspace member manifest matches the
#        crate/Cargo.toml version, which must match catalog.workspace_version
#        (showcase is an unpublished app crate: reported as a warning only);
#     2. every catalog component maps to real Cargo features defined in
#        crate/Cargo.toml [features] (canonical or kebab/snake alias);
#     3. every catalog slug resolves to a registered showcase route
#        (match arm in showcase/src/main.rs) and route == "/<slug>";
#     4. reverse parity — every component in the showcase COMPONENTS nav with a
#        non-empty slug has a catalog entry, and categories match the nav;
#     5. catalog schema sanity (required fields, unique slugs).
#   Doc-snippet compilation checks ("every referenced snippet compiles") are
#   intentionally NOT here — they need cargo and belong to reviewer gates.
# Usage: python3 scripts/AI/check_doc_drift.py [--quiet]
# Requirements: Python >= 3.11 (stdlib tomllib). No cargo, no Node.js.

import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CATALOG_PATH = ROOT / "catalog" / "catalog.json"
FACADE_MANIFEST = ROOT / "crate" / "Cargo.toml"
SHOWCASE_MAIN = ROOT / "showcase" / "src" / "main.rs"
SHOWCASE_NAV = ROOT / "showcase" / "src" / "components" / "nav.rs"

REQUIRED_FIELDS = ("name", "slug", "category", "features", "route", "status")
VALID_STATUSES = {"generated", "cataloged"}


def parse_nav_components() -> list[dict]:
    src = SHOWCASE_NAV.read_text()
    block = src[src.index("pub const COMPONENTS"):]
    items = []
    for m in re.finditer(r"ComponentItem \{(.*?)\n    \},", block, re.S):
        b = m.group(1)
        items.append({
            "name": re.search(r'name: "([^"]*)"', b).group(1),
            "slug": re.search(r'slug: "([^"]*)"', b).group(1),
            "class_": re.search(r'class: "([^"]*)"', b).group(1),
        })
    return items


def main() -> int:
    quiet = "--quiet" in sys.argv
    errors: list[str] = []
    warnings: list[str] = []

    catalog = json.loads(CATALOG_PATH.read_text())
    components = catalog["components"]

    # --- 5. schema sanity ---------------------------------------------------
    seen_slugs: set[str] = set()
    for comp in components:
        missing = [f for f in REQUIRED_FIELDS if f not in comp]
        if missing:
            errors.append(f"catalog entry {comp.get('name', '?')}: missing fields {missing}")
        slug = comp.get("slug", "")
        if slug in seen_slugs:
            errors.append(f"duplicate catalog slug: {slug}")
        seen_slugs.add(slug)
        if comp.get("status") not in VALID_STATUSES:
            errors.append(f"catalog entry {comp.get('name')}: invalid status '{comp.get('status')}'")

    # --- 1. version lockstep -------------------------------------------------
    facade = tomllib.loads(FACADE_MANIFEST.read_text())
    crate_version = facade["package"]["version"]
    if catalog.get("workspace_version") != crate_version:
        errors.append(
            f"catalog.workspace_version '{catalog.get('workspace_version')}' != "
            f"crate/Cargo.toml version '{crate_version}'"
        )
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())
    for member in workspace["workspace"]["members"]:
        manifest = ROOT / member / "Cargo.toml"
        if not manifest.exists():
            errors.append(f"workspace member {member}: missing Cargo.toml")
            continue
        version = tomllib.loads(manifest.read_text())["package"]["version"]
        name = Path(member).name
        if version != crate_version:
            line = (f"{name} version '{version}' != workspace version '{crate_version}'")
            # showcase is an unpublished app crate; lockstep there is release-time policy
            (warnings if name == "showcase" else errors).append(line)

    # --- 2. features are real --------------------------------------------------
    facade_features = set(tomllib.loads(FACADE_MANIFEST.read_text()).get("features", {}))
    for comp in components:
        for feat in comp["features"]:
            if feat not in facade_features:
                errors.append(
                    f"catalog entry {comp['name']}: feature '{feat}' is not defined "
                    f"in crate/Cargo.toml [features]"
                )

    # --- 3. showcase routes resolve --------------------------------------------
    main_src = SHOWCASE_MAIN.read_text()
    registered_slugs = set(re.findall(r'"([a-z0-9-]+)" =>', main_src))
    for comp in components:
        slug = comp["slug"]
        if not slug:
            errors.append(f"catalog entry {comp['name']}: empty slug (no showcase route)")
            continue
        if comp["route"] != f"/{slug}":
            errors.append(
                f"catalog entry {comp['name']}: route '{comp['route']}' != '/{slug}'"
            )
        if slug not in registered_slugs:
            errors.append(
                f"catalog entry {comp['name']}: slug '{slug}' has no match arm in "
                f"showcase/src/main.rs ComponentPage()"
            )

    # --- 4. reverse parity with the showcase nav --------------------------------
    nav_items = parse_nav_components()
    catalog_slugs = {c["slug"] for c in components}
    nav_categories = {i["class_"] for i in nav_items if i["slug"]}
    for item in nav_items:
        if not item["slug"]:
            continue  # Overview (home) is not a component entry
        if item["slug"] not in catalog_slugs:
            errors.append(
                f"showcase nav '{item['name']}' (/{item['slug']}) has no catalog entry"
            )
    for comp in components:
        if comp["category"] not in nav_categories:
            errors.append(
                f"catalog entry {comp['name']}: category '{comp['category']}' "
                f"is not a showcase nav category"
            )

    # --- report ---------------------------------------------------------------
    for w in warnings:
        print(f"WARN  {w}")
    if errors:
        print(f"\nDOC-DRIFT: {len(errors)} error(s):")
        for e in errors:
            print(f"  - {e}")
        return 1
    if not quiet:
        gen = sum(1 for c in components if c["status"] == "generated")
        print(
            f"doc-drift OK: {len(components)} catalog entries "
            f"({gen} with generated reference pages), versions lockstep at "
            f"{crate_version}, all features and showcase routes resolve"
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
