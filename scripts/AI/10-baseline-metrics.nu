#!/usr/bin/env nu
# Description: Measures SCSS size, cargo llvm-lines for shadow-design and showcase.
# Usage: nu scripts/AI/10-baseline-metrics.nu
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
    cd $root

    let scss_files = (glob ($root | path join "crate" "scss" "**" "*.scss"))
    let total_bytes = ($scss_files | each { |f| (ls $f | get 0.size) } | math sum)
    print $"=== SCSS METRICS ==="
    print $"Files: ($scss_files | length) | Total bytes: ($total_bytes)"

    print "\n=== LLVM-LINES: shadow-design --lib ==="
    ^cargo llvm-lines -p shadow-design --lib | lines | first 15 | each { |l| print $l }

    print "\n=== LLVM-LINES: showcase ==="
    ^cargo llvm-lines -p showcase | lines | first 15 | each { |l| print $l }
}
