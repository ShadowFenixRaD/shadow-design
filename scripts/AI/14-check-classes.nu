#!/usr/bin/env nu
# Description: CI anti-regression check — cross-references `sd-*` class tokens emitted from Rust
#   (string literals in crate/src/**/*.rs) against `.sd-*` selectors defined in crate/scss/**/*.scss,
#   reporting orphans in both directions (Rust classes with no SCSS rule, SCSS rules with no Rust usage).
#   Pure-text scan: no SCSS compilation, no cargo.
# Usage: nu scripts/AI/14-check-classes.nu [--strict]
#   (with --strict, exits 1 on Rust-only orphans; default is report-only, exit 0)
# Reused modules: scripts/AI/1-lib.nu (workspace-root, crate-rs-files)

source 1-lib.nu

# Collect `.sd-*` class selectors defined in SCSS sources (crate/scss/**/*.scss).
# SCSS uses BEM nesting (`&__element`, `&--modifier`), so full class names are
# reconstructed by walking each file line by line while tracking a selector
# stack. At-rule blocks (`@keyframes`, `@font-face`) are skipped as opaque
# regions via a depth counter so their braces never desync the selector stack.
# `@layer`/`@media`/`@supports` are transparent wrappers (sentinel-pushed).
# SCSS interpolation `#{$var}` inside selectors is expanded using the most
# recent `@each $var in (a, b, c)` list found in the same file.
# NOTE: nushell `or` short-circuits — keep compound conditions as separate `if`s.

# Expand `#{$var}` occurrences in a selector using `@each` variable lists
# (record of var name -> list of values). Returns one expanded selector per
# combination (single-var lists produce one result per value).
def expand-interpolations [selector: string, each_vars: record] {
    let vars = ($each_vars | columns)
    mut results: list<string> = [$selector]
    for var in $vars {
        let values = ($each_vars | get $var)
        let pattern = ('#{$' + $var + '}')
        mut next: list<string> = []
        for sel in $results {
            if ($sel | str contains $pattern) {
                for val in $values {
                    $next = ($next | append ($sel | str replace -a $pattern $val))
                }
            } else {
                $next = ($next | append $sel)
            }
        }
        $results = $next
    }
    $results
}

def scss-class-set [scss_dir: string] {
    glob $"($scss_dir)/**/*.scss"
        | each {|f|
            let raw = (open --raw $f)
            mut stack: list<string> = []
            mut skip_depth: int = 0
            mut classes: list<string> = []
            mut each_vars: record = {}
            for line in ($raw | lines) {
                let trimmed = ($line | str trim)
                if (($trimmed | str starts-with "//") or ($trimmed | is-empty)) {
                    continue
                }
                # Structural brace counting: strip `#{$var}` interpolations first so
                # their `{`/`}` do not desync the block tracking.
                let structural = ($trimmed | str replace --regex '#\{[^}]*\}' '')
                let opens = ($structural | str contains "{")
                let closes = ($structural | str contains "}")

                # Track `@each $var in (a, b, c)` lists for interpolation expansion.
                if ($trimmed | str starts-with "@each") {
                    let m = ($trimmed | parse --regex r#'@each \$(?<v>[A-Za-z0-9_\-]+) in \((?<vals>[^)]*)\)'#)
                    if ($m | is-not-empty) {
                        let row = ($m | first)
                        $each_vars = ($each_vars | insert $row.v (($row.vals | split row "," | each { str trim } | where $it != "")))
                    }
                }

                if ($skip_depth > 0) {
                    # Inside an opaque at-rule block (@keyframes/@font-face): count braces only.
                    if $opens {
                        $skip_depth = ($skip_depth + 1)
                    }
                    if $closes {
                        $skip_depth = ($skip_depth - 1)
                    }
                    continue
                }
                if ($trimmed | str starts-with "@") and $opens {
                    # Opaque blocks: contents are keyframe steps / font descriptors, never selectors.
                    if ($trimmed | str starts-with "@keyframes") or ($trimmed | str starts-with "@font-face") {
                        $skip_depth = 1
                    } else {
                        # Transparent wrappers (@layer, @media, @supports, @each, …):
                        # push a sentinel so their closing brace pops cleanly.
                        $stack = ($stack | append "@")
                    }
                    continue
                }

                # Closing brace ends the innermost tracked selector block.
                if ($closes and not $opens) and (($stack | length) > 0) {
                    $stack = ($stack | drop 1)
                    continue
                }

                # Selector block: `.sd-x {`, `&--mod {`, `.a, .b {`, `&:hover {`.
                # Single-line rules (`sel { prop: v; }`) both open and close on the
                # same line: record the class but do not push the stack.
                # SCSS interpolation `#{$var}` is expanded when present: the `@each $status
                # in (a, b, c)` list right above binds `$status`, mirroring `&--#{$status}`
                # into one class per list item.
                if $opens and (($trimmed | str starts-with ".") or ($trimmed | str starts-with "&")) {
                    # Strip only the trailing ` {` (not `#{$var}` interpolations).
                    let sel = ($trimmed | str replace --regex ' \{$' '' | str trim)
                    mut full = $sel
                    if ($sel | str starts-with "&") {
                        let parent = (if (($stack | length) > 0) { $stack | last } else { "" })
                        $full = (($parent | str replace -a '&' '') + ($sel | str replace -a '&' ''))
                    }
                    for cls in (($full | parse --regex '\.(?<c>sd-[A-Za-z0-9_\-]+)' | get c? | default [])) {
                        $classes = ($classes | append $cls)
                    }
                    if ($full | str contains "#{") {
                        for expansion in (expand-interpolations $full $each_vars) {
                            for cls in (($expansion | parse --regex '\.(?<c>sd-[A-Za-z0-9_\-]+)' | get c? | default [])) {
                                $classes = ($classes | append $cls)
                            }
                        }
                    }
                    if not $closes {
                        $stack = ($stack | append $full)
                    }
                }
            }
            { file: $f, classes: $classes }
        }
        | reduce --fold [] {|it, acc| $acc | append $it.classes }
        | uniq
        | sort
}

# Collect `sd-*` string-literal tokens emitted from Rust sources (crate/src/**/*.rs).
# Strips `:pseudoclass` / `[attr]` suffixes and keeps only well-formed BEM-ish
# tokens (`sd-base`, `sd-base--mod`, `sd-base__elem`).
def rust-class-set [rs_files: list<string>] {
    $rs_files
        | each { open --raw }
        | str join "\n"
        | parse --regex '"(?<val>sd-[A-Za-z0-9_\-:%\[\]\.]+)"'
        | get val
        | each {|v|
            let base = ($v | split row ':' | first)
            if ($base =~ '^sd-[a-z0-9]+(-{1,2}[a-z0-9]+)*$') { $base } else { null }
        }
        | where $it != null
        | uniq
        | sort
}

# NOTE: known limitation (TODO): selectors nested directly inside `@each` bodies
# resolve their `&` parent to the `@` at-rule sentinel instead of the enclosing
# class, so interpolated classes (e.g. `sd-alert--success`) may still be listed
# as rust-only orphans. Report-only tool; refine the parent walk if --strict is
# ever required for interpolated selectors.

def main [--strict] {
    let root = (workspace-root)
    let scss_dir = ($root | path join "crate" "scss")
    let scss_classes = (scss-class-set $scss_dir)
    let rust_classes = (rust-class-set (crate-rs-files))

    let rust_only = ($rust_classes | where {|c| not ($scss_classes | any {|s| $s == $c }) })
    let scss_only = ($scss_classes | where {|c| not ($rust_classes | any {|s| $s == $c }) })

    print $"Rust sd-* tokens: ($rust_classes | length) | SCSS .sd-* selectors: ($scss_classes | length)"
    print $"Orphan in Rust \(no SCSS rule\): ($rust_only | length) | Orphan in SCSS \(no Rust usage\): ($scss_only | length)"
    for c in $rust_only {
        print $"  rust-only: ($c)"
    }
    for c in $scss_only {
        print $"  scss-only: ($c)"
    }

    if $strict and (not ($rust_only | is-empty)) {
        exit 1
    }
}