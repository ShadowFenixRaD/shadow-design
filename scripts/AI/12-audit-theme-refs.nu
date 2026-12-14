#!/usr/bin/env nu
# Description: Audits remaining references to legacy theme types in crate/ and showcase/.
# Usage: nu scripts/AI/12-audit-theme-refs.nu

def main [] {
    let patterns = ["PrimaryColor", "GlowMode", "ElevationStyle", "RadiusScale", "ComponentOverride", "Theme::", "sd-theme-obsidian", "sd-theme-crimson", "sd-theme-cyan", "sd-theme-emerald", "cartoon"]
    for pat in $patterns {
        let matches = (rg -l $pat crate/src crate/tests showcase/src 2>/dev/null | lines | length)
        print $"($pat): ($matches) files"
    }
}
