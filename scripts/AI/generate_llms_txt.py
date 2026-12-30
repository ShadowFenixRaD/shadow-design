#!/usr/bin/env python3
# Description: Render docs/llms.txt (AI-facing export) from catalog/catalog.json.
#   One source of truth for humans AND AI (issue #317): human wiki pages and the
#   llms.txt both derive from the same catalog. Stub-quality by design — richer
#   per-component context blocks are a follow-up, not this issue's scope.
# Usage:
#   python3 scripts/AI/generate_llms_txt.py           # write docs/llms.txt
#   python3 scripts/AI/generate_llms_txt.py --check   # exit 1 if stale
# Requirements: Python >= 3.11 (stdlib only). No cargo, no Node.js.

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CATALOG = ROOT / "catalog" / "catalog.json"
OUT = ROOT / "docs" / "llms.txt"

BANNER = (
    "# GENERATED FILE — do not edit by hand.\n"
    "# Source of truth: catalog/catalog.json (issue #317).\n"
    "# Regenerate: python3 scripts/AI/generate_llms_txt.py\n\n"
)


def render(catalog: dict) -> str:
    lines = [BANNER, f"# Shadow Design {catalog['workspace_version']}", ""]
    lines.append(
        "> Dioxus component library. Machine-readable catalog: catalog/catalog.json."
    )
    lines.append("")
    category_order: list[str] = []
    by_cat: dict[str, list[dict]] = {}
    for comp in catalog["components"]:
        if comp["category"] not in by_cat:
            category_order.append(comp["category"])
            by_cat[comp["category"]] = []
        by_cat[comp["category"]].append(comp)
    for cat in category_order:
        lines.append(f"## {cat}")
        for comp in by_cat[cat]:
            feats = ", ".join(comp["features"]) or "no dedicated feature flag"
            ref = " [reference](docs/component-reference)" if comp["status"] == "generated" else ""
            lines.append(
                f"- [{comp['name']}]({comp['route']}): {comp['description']} "
                f"(features: {feats}){ref}"
            )
        lines.append("")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true",
                        help="verify docs/llms.txt matches the catalog; exit 1 on drift")
    args = parser.parse_args()

    catalog = json.loads(CATALOG.read_text())
    content = render(catalog)
    if args.check:
        current = OUT.read_text() if OUT.exists() else None
        if current != content:
            print("STALE docs/llms.txt (run python3 scripts/AI/generate_llms_txt.py)")
            return 1
        print("docs/llms.txt up to date")
        return 0
    OUT.write_text(content)
    print(f"wrote {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
