# Description: Shared Nushell helpers for shadow-design AI verification scripts.
# Usage: `nu scripts/AI/1-lib.nu <command> [args]` (CLI dispatch, CWD-independent)
#   or `source 1-lib.nu` from scripts/AI/ for interactive/manual use.
# Reused modules: none (base library)
#
# Why CLI dispatch: nushell resolves `source` paths at PARSE time against the
# caller's CWD, so `source 1-lib.nu` breaks when a sibling script is invoked
# the documented way (`nu scripts/AI/<script>.nu` from the workspace root).
# Consumer scripts therefore locate this file at runtime via `$env.FILE_PWD`
# (the directory of the running script) and call helpers as subprocesses:
# scalar results print as plain strings, list results print as JSON.

# Resolve workspace root by walking up from FILE_PWD or PWD until Cargo.toml + crate/Cargo.toml exist.
def workspace-root [] {
    let start = ($env.FILE_PWD? | default $env.PWD | path expand)
    mut cur = $start
    loop {
        if (($cur | path join "Cargo.toml" | path exists) and ($cur | path join "crate" "Cargo.toml" | path exists)) {
            return $cur
        }
        let parent = ($cur | path dirname)
        if $parent == $cur {
            error make { msg: $"Could not locate shadow-design workspace root from ($start)" }
        }
        $cur = $parent
    }
}

# Return the scripts/AI directory path.
def ai-dir [] {
    (workspace-root) | path join "scripts" "AI"
}

# Return the SCSS compiler command list, preferring native `sass` then `npx --yes sass`.
def sass-cmd [] {
    if (which sass | is-not-empty) {
        ["sass"]
    } else if (which npx | is-not-empty) {
        ["npx" "--yes" "sass"]
    } else {
        error make { msg: "Neither `sass` nor `npx` found in PATH (run inside `nix develop`)." }
    }
}

# Return the graphify binary path, preferring `.tools/graphify/bin/graphify` then `graphify` in PATH.
def graphify-bin [] {
    let local = ((workspace-root) | path join ".tools" "graphify" "bin" "graphify")
    if ($local | path exists) {
        $local
    } else {
        let sys = (which graphify)
        if ($sys | is-not-empty) {
            ($sys | first | get path)
        } else {
            error make { msg: "Neither `.tools/graphify/bin/graphify` nor `graphify` found." }
        }
    }
}

# List files under `paths` containing the fixed-string `pattern`.
# Prefers ripgrep (`rg`), falls back to `grep -rIl`. Paths that do not exist
# are skipped. Both tools use exit code 1 for "no matches", which is treated
# as an empty result; any other nonzero exit is a real error and is raised —
# never silenced with `2>/dev/null` (that produced fake zero counts, see #110).
def grep-files [pattern: string, paths: list<string>] {
    let existing = ($paths | where {|p| $p | path exists })
    if ($existing | is-empty) {
        return []
    }
    let tool = if ((which rg) | is-not-empty) {
        "rg"
    } else if ((which grep) | is-not-empty) {
        "grep"
    } else {
        error make { msg: "Neither `rg` (ripgrep) nor `grep` found in PATH (run inside `nix develop`)." }
    }
    let tool_args = if $tool == "rg" {
        ["--files-with-matches", "--fixed-strings"]
    } else {
        ["-rIl", "--fixed-strings"]
    }
    let out = (run-external $tool ...$tool_args $pattern ...$existing | complete)
    if $out.exit_code > 1 {
        error make { msg: $"($tool) failed \(exit $($out.exit_code)\): ($out.stderr | str trim)" }
    }
    $out.stdout | lines | where {|l| ($l | str trim) != "" }
}

# List component SCSS files under crate/scss/components/*.scss.
def scss-component-files [] {
    let dir = ((workspace-root) | path join "crate" "scss" "components")
    glob $"($dir)/*.scss" | sort
}

# List Rust source files under crate/src/ and the foundation crates extracted
# from it in issue #81 (a11y/, tokens/, hooks/) so audits keep full coverage.
def crate-rs-files [] {
    let root = workspace-root
    [
        ($root | path join "crate" "src")
        ($root | path join "a11y" "src")
        ($root | path join "tokens" "src")
        ($root | path join "hooks" "src")
    ] | each {|dir| glob $"($dir)/**/*.rs" } | flatten | sort
}

# List Rust source files under showcase/src/.
def showcase-rs-files [] {
    let dir = ((workspace-root) | path join "showcase" "src")
    glob $"($dir)/**/*.rs" | sort
}

# Apply a table/list of replacement rules ({ pattern, replacement, mode?: "literal"|"regex" } or [pattern replacement mode?]) to files.
def apply-replacements [
    files: list<string>
    rules: list<any>
    --dry-run
    --label: string = "Replacements"
] {
    let root = (workspace-root)
    let normalized = ($rules | each {|r|
        if ($r | describe | str starts-with "record") {
            { pattern: $r.pattern, replacement: $r.replacement, mode: ($r.mode? | default "literal") }
        } else {
            { pattern: ($r | get 0), replacement: ($r | get 1), mode: (if ($r | length) > 2 { $r | get 2 } else { "literal" }) }
        }
    })

    mut modified_files = 0
    mut total_lines = 0

    for file in $files {
        let raw = (open --raw $file)
        mut text = $raw
        for rule in $normalized {
            if $rule.mode == "regex" {
                $text = ($text | str replace -ra $rule.pattern $rule.replacement)
            } else if ($text | str contains $rule.pattern) {
                $text = ($text | str replace -a $rule.pattern $rule.replacement)
            }
        }
        if $text != $raw {
            let orig_lines = ($raw | lines)
            let new_lines = ($text | lines)
            let common = ([($orig_lines | length), ($new_lines | length)] | math min)
            mut changed = (($orig_lines | length) - ($new_lines | length) | math abs)
            if $common > 0 {
                for i in 0..<($common) {
                    if ($orig_lines | get $i) != ($new_lines | get $i) {
                        $changed = $changed + 1
                    }
                }
            }
            $modified_files = $modified_files + 1
            $total_lines = $total_lines + $changed
            let rel = ($file | path relative-to $root)
            print $"  ($rel): ($changed) lines"
            if not $dry_run {
                $text | save --force $file
            }
        }
    }

    let mode = if $dry_run { "dry-run" } else { "applied" }
    print $"($label) \(($mode)\): ($modified_files)/($files | length) files, ($total_lines) lines updated"
    { modified_files: $modified_files, changed_lines: $total_lines, total_files: ($files | length) }
}

# CLI dispatch (see header note). Sourcing this file never runs `main`, so the
# `def`s above stay usable via `source` exactly as before (zero-config compat).
def main [
    command: string
    ...args: string
    --dry-run
    --label: string = "Replacements"
] {
    match $command {
        "workspace-root" => { print (workspace-root) }
        "ai-dir" => { print (ai-dir) }
        "graphify-bin" => { print (graphify-bin) }
        "sass-cmd" => { print (sass-cmd | to json) }
        "scss-component-files" => { print (scss-component-files | to json) }
        "crate-rs-files" => { print (crate-rs-files | to json) }
        "showcase-rs-files" => { print (showcase-rs-files | to json) }
        "grep-files" => {
            # grep-files <pattern-json> <paths-json> — prints a JSON list of files
            # containing the fixed-string pattern (see grep-files above).
            let pattern = if ($args | is-empty) { "" } else { $args | first | from json }
            let paths = if (($args | skip 1) | is-empty) { [] } else { $args | skip 1 | first | from json }
            print (grep-files $pattern $paths | to json)
        }
        "apply-replacements" => {
            # apply-replacements <files-json> <rules-json> [--dry-run] [--label <label>]
            # --dry-run/--label are parsed as flags of `main` itself (nu would
            # otherwise reject unknown flags at the entry point). Progress output
            # goes to stdout (same look as the sourced version); no result JSON is
            # printed — callers of this CLI mode only need the exit code and the
            # progress lines.
            let files = if ($args | is-empty) { [] } else { $args | first | from json }
            let rules = if (($args | skip 1) | is-empty) { [] } else { $args | skip 1 | first | from json }
            apply-replacements $files $rules --dry-run=$dry_run --label $label | ignore
        }
        $other => {
            error make { msg: $"Unknown 1-lib.nu command: ($other) (try: workspace-root, ai-dir, graphify-bin, sass-cmd, scss-component-files, crate-rs-files, showcase-rs-files, grep-files, apply-replacements)" }
        }
    }
}
