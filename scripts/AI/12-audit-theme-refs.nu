#!/usr/bin/env nu
# Description: Audits remaining references to legacy theme types in crate/ and showcase/.
# Usage: nu scripts/AI/12-audit-theme-refs.nu
# Reused modules: scripts/AI/1-lib.nu (via CLI dispatch, see `lib` below)

# Helpers live in scripts/AI/1-lib.nu and are reached through its CLI dispatch:
# nushell `source` only accepts parse-time constant paths, so `source 1-lib.nu`
# breaks whenever this script runs from a different CWD (`nu scripts/AI/<script>.nu`
# from the workspace root, as documented). `lib` returns the helper's stdout as a
# string and raises on failure (scalar helpers print plain strings, list helpers
# print JSON).
def lib [...args: string] {
    let out = (nu ($env.FILE_PWD | path join "1-lib.nu") ...$args | complete)
    if $out.exit_code != 0 {
        error make { msg: $"1-lib.nu ($args | str join ' ') failed \(exit $($out.exit_code)\): ($out.stderr | str trim)" }
    }
    $out.stdout | str trim
}

def main [] {
    # Paths resolve from the workspace root, never from the caller's CWD.
    let root = (lib workspace-root)
    let search_paths = [
        ($root | path join "crate" "src"),
        ($root | path join "crate" "tests"),
        ($root | path join "showcase" "src"),
    ]
    let patterns = ["PrimaryColor", "GlowMode", "ElevationStyle", "RadiusScale", "ComponentOverride", "Theme::", "sd-theme-obsidian", "sd-theme-crimson", "sd-theme-cyan", "sd-theme-emerald", "cartoon"]
    for pat in $patterns {
        # grep-files prefers ripgrep and falls back to `grep -rIl`; real errors
        # are raised instead of being silenced with `2>/dev/null`, which used to
        # turn a missing `rg` into fake zero counts (#110 item 2).
        let matches = (lib grep-files ($pat | to json) ($search_paths | to json) | from json)
        print $"($pat): ($matches | length) files"
    }
}
