#!/usr/bin/env nu
# Description: Compile crate/scss/main.scss to target/compiled_styles.css.
# Usage: nu scripts/AI/2-compile-scss.nu
# Reused modules: scripts/AI/1-lib.nu

source 1-lib.nu

def main [] {
    let root = (workspace-root)
    let src = ($root | path join "crate" "scss" "main.scss")
    let out_dir = ($root | path join "target")
    let out = ($out_dir | path join "compiled_styles.css")
    mkdir $out_dir

    let cmd = (sass-cmd)
    run-external ($cmd | first) ...($cmd | skip 1) "--no-source-map" $src $out
    print $"Compiled ($src | path relative-to $root) -> ($out | path relative-to $root)"
}
