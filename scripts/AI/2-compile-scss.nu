#!/usr/bin/env nu
# Description: Compile crate/scss/main.scss to target/compiled_styles.css.
# Usage: nu scripts/AI/2-compile-scss.nu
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
    let root = (lib workspace-root)
    let src = ($root | path join "crate" "scss" "main.scss")
    let out_dir = ($root | path join "target")
    let out = ($out_dir | path join "compiled_styles.css")
    mkdir $out_dir

    let cmd = (lib sass-cmd | from json)
    run-external ($cmd | first) ...($cmd | skip 1) "--no-source-map" $src $out
    print $"Compiled ($src | path relative-to $root) -> ($out | path relative-to $root)"
}
