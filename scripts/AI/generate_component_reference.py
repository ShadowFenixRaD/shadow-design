#!/usr/bin/env python3
# Description: Generate metadata-driven Component Reference pages (wiki track 4)
#   from catalog/catalog.json for the domains listed in `pilot_domains`.
#   The catalog is the single source of truth (issue #317); these pages are
#   generated artifacts and must never be hand-edited.
# Usage:
#   python3 scripts/AI/generate_component_reference.py           # write pages
#   python3 scripts/AI/generate_component_reference.py --check   # exit 1 if
#       committed docs/component-reference/ pages are stale vs the catalog
#   python3 scripts/AI/generate_component_reference.py --domain "Charts"
# Requirements: Python >= 3.11 (stdlib only). No cargo, no Node.js.

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CATALOG = ROOT / "catalog" / "catalog.json"
OUT_BASE = ROOT / "docs" / "component-reference"

BANNER = (
    "<!-- GENERATED FILE — do not edit by hand.\n"
    "     Source of truth: catalog/catalog.json (issue #317).\n"
    "     Regenerate: python3 scripts/AI/generate_component_reference.py -->\n\n"
)


def domain_slug(category: str) -> str:
    return category.lower().replace(" & ", "-").replace(" ", "-")


def render_page(comp: dict, showcase_crate_dir: str = "showcase") -> str:
    lines = [BANNER.rstrip("\n"), f"# {comp['name']}", ""]
    lines.append(f"{comp['description']}")
    lines.append("")
    lines.append("| | |")
    lines.append("| :--- | :--- |")
    lines.append(f"| Category | {comp['category']} |")
    feats = ", ".join(f"`{f}`" for f in comp["features"]) or "— (no dedicated feature flag)"
    lines.append(f"| Cargo feature(s) | {feats} |")
    lines.append(f"| Showcase route | `{comp['route']}` (`{showcase_crate_dir}/src/pages/`) |")
    if "exports" in comp:
        lines.append(f"| Key exports | {comp['exports']} |")
    lines.append("")
    return "\n".join(lines)


def expected_pages(catalog: dict, domain_filter: str | None = None) -> dict[str, str]:
    pages: dict[str, str] = {}
    for comp in catalog["components"]:
        if comp["status"] != "generated":
            continue
        if domain_filter and comp["category"] != domain_filter:
            continue
        path = OUT_BASE / domain_slug(comp["category"]) / f"{comp['slug']}.md"
        pages[str(path.relative_to(ROOT))] = render_page(comp)
    return pages


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true",
                        help="verify committed pages match the catalog; exit 1 on drift")
    parser.add_argument("--domain", help="restrict to a single category name")
    args = parser.parse_args()

    catalog = json.loads(CATALOG.read_text())
    domains = [args.domain] if args.domain else catalog.get("pilot_domains", [])
    if not domains:
        print("no pilot_domains configured in catalog/catalog.json — nothing to generate")
        return 0

    drift: list[str] = []
    for domain in domains:
        pages = expected_pages(catalog, domain)
        for rel, content in pages.items():
            path = ROOT / rel
            if args.check:
                current = path.read_text() if path.exists() else None
                if current != content:
                    drift.append(rel)
            else:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content)
                print(f"wrote {rel}")

    if args.check:
        if drift:
            print("STALE generated component reference pages (run the generator):")
            for rel in drift:
                print(f"  - {rel}")
            return 1
        print(f"component reference pages up to date ({len(domains)} domain(s))")
    return 0


if __name__ == "__main__":
    sys.exit(main())
