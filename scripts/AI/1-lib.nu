# Description: Shared Nushell helpers for shadow-design AI verification scripts.
# Usage: source scripts/AI/1-lib.nu (or `source 1-lib.nu` from scripts/AI/)
# Reused modules: none (base library)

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

# List component SCSS files under crate/scss/components/*.scss.
def scss-component-files [] {
    let dir = ((workspace-root) | path join "crate" "scss" "components")
    glob $"($dir)/*.scss" | sort
}

# List Rust source files under crate/src/.
def crate-rs-files [] {
    let dir = ((workspace-root) | path join "crate" "src")
    glob $"($dir)/**/*.rs" | sort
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
