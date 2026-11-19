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
