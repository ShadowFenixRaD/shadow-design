#!/usr/bin/env nu
# Description: Compile SCSS and verify RSX class/class_modifiers tokens exist in compiled CSS.
# Usage: nu scripts/AI/3-check-classes.nu
# Reused modules: scripts/AI/1-lib.nu (via CLI dispatch, see `lib` below), scripts/AI/2-compile-scss.nu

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

def extract-css-set [css_path: string] {
    let raw = (open --raw $css_path)
    let matches = ($raw | parse --regex r#'\.(?<cls>[a-zA-Z0-9_\-\\\/\[\]\.\:\#\(\)]+)'# | get cls)
    let nul = (char nul)
    let classes = ($matches
        | each {|c|
            $c
            | str replace -a '\:' $nul
            | split row ':'
            | first
            | str replace -a $nul ':'
            | str replace -a '\' ''
        }
        | where $it != ""
        | uniq
    )
    $classes | wrap k | insert v true | transpose -r -d
}

def non-test-class-lines [file: string] {
    let text = (open --raw $file)
    if not ($text | str contains "class") {
        return []
    }
    let lines = ($text | lines | enumerate)
    if not ($text | str contains "#[cfg(test)]") {
        return ($lines | where {|r| $r.item =~ 'class(?:_modifiers)?\s*:\s*"' })
    }

    mut out = []
    mut in_test = false
    mut test_started = false
    mut depth = 0

    for r in $lines {
        let line = $r.item
        if not $in_test {
            if ($line | str trim | str starts-with "#[cfg(test)]") {
                $in_test = true
                $test_started = false
                $depth = 0
            } else if ($line =~ 'class(?:_modifiers)?\s*:\s*"') {
                $out = ($out | append $r)
            }
        } else {
            let len = ($line | str length)
            let opens = $len - ($line | str replace -a "{" "" | str length)
            let closes = $len - ($line | str replace -a "}" "" | str length)
            if $opens > 0 { $test_started = true }
            $depth = $depth + $opens - $closes
            if $test_started and $depth <= 0 {
                $in_test = false
                $test_started = false
                $depth = 0
            }
        }
    }
    $out
}

def main [] {
    let root = (lib workspace-root)
    nu ((lib ai-dir) | path join "2-compile-scss.nu")

    let css_path = ($root | path join "target" "compiled_styles.css")
    let css_set = (extract-css-set $css_path)
    let css_count = ($css_set | columns | length)

    let rs_files = ((lib crate-rs-files | from json) | append (lib showcase-rs-files | from json) | where {|f| ($f | path basename) != "nav.rs" })
    mut missing = []

    for file in $rs_files {
        let rel = ($file | path relative-to $root)
        let rows = (non-test-class-lines $file)
        for r in $rows {
            let line_no = ($r.index + 1)
            let vals = ($r.item | parse --regex r#'class(?:_modifiers)?\s*:\s*"(?<val>[^"]+)"'# | get val)
            for val in $vals {
                let tokens = ($val | split row -r '\s+' | where $it != "")
                for tok in $tokens {
                    if ($tok | str contains "{") or ($tok | str contains "}") {
                        continue
                    }
                    if ($tok | str starts-with "lucide") or ($tok | str starts-with "rsx") {
                        continue
                    }
                    let css_keys = ($css_set | columns)
                    let direct = ($tok in $css_keys)
                    let base = if ($tok | str contains ":") { ($tok | split row ":" | last) } else { $tok }
                    let stripped = ($base in $css_keys)
                    if not ($direct or $stripped) {
                        $missing = ($missing | append { class: $tok, loc: $"($rel):($line_no)" })
                    }
                }
            }
        }
    }

    print $"CSS selectors: ($css_count) | Missing RSX classes: ($missing | length)"
    if ($missing | is-not-empty) {
        for m in ($missing | sort-by loc class) {
            print $"($m.class) -> ($m.loc)"
        }
        exit 1
    }
}
