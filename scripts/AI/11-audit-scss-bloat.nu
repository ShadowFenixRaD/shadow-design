#!/usr/bin/env nu
# Description: Audits SCSS files for @import, !important, and per-file byte sizes.
# Usage: nu scripts/AI/11-audit-scss-bloat.nu

def main [] {
    let files = (glob crate/scss/**/*.scss)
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
