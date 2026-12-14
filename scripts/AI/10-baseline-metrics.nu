#!/usr/bin/env nu
# Description: Measures SCSS size, cargo llvm-lines for shadow-design and showcase.
# Usage: nu scripts/AI/10-baseline-metrics.nu

def main [] {
    let scss_files = (glob crate/scss/**/*.scss)
    let total_bytes = ($scss_files | each { |f| (ls $f | get 0.size) } | math sum)
    print $"=== SCSS METRICS ==="
    print $"Files: ($scss_files | length) | Total bytes: ($total_bytes)"

    print "\n=== LLVM-LINES: shadow-design --lib ==="
    ^cargo llvm-lines -p shadow-design --lib | lines | first 15 | each { |l| print $l }

    print "\n=== LLVM-LINES: showcase ==="
    ^cargo llvm-lines -p showcase | lines | first 15 | each { |l| print $l }
}
