#!/usr/bin/env nu
# Description: Audits SCSS files for @import, !important, and per-file byte sizes.
# Usage: nu scripts/AI/11-audit-scss-bloat.nu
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
    # Resolve every path from the workspace root, never from the caller's CWD
    # (relative globs used to silently match nothing outside the repo root).
    let root = (lib workspace-root)
    let files = (glob ($root | path join "crate" "scss" "**" "*.scss"))
    mut imports = 0
    mut importants = 0
    mut total_bytes = 0b

    for f in $files {
        let size = (ls $f | get 0.size)
        $total_bytes = $total_bytes + $size
        let content = (open --raw $f)
        let imp_count = ($content | lines | where { |l| ($l | str trim | str starts-with "@import") } | length)
        let excl_count = ($content | split row "!important" | length) - 1
        $imports = $imports + $imp_count
        $importants = $importants + $excl_count
    }

    print $"SCSS files: ($files | length) | Total bytes: ($total_bytes) | @import: ($imports) | !important: ($importants)"
}
