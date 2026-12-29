#!/usr/bin/env nu
# Description: Run full shadow-design verification suite (classes, SCSS, docs/i18n, cargo check/clippy/test, feature isolation, optional graphify update).
# Usage: nu scripts/AI/6-verify.nu [--strict] [--update-graph]
# Reused modules: scripts/AI/1-lib.nu (via CLI dispatch, see `lib` below), scripts/AI/3-check-classes.nu, scripts/AI/4-audit-scss.nu, scripts/AI/5-audit-docs-and-i18n.nu

# Helpers live in scripts/AI/1-lib.nu and are reached through its CLI dispatch:
# nushell `source` only accepts parse-time constant paths, so `source 1-lib.nu`
# breaks whenever this script runs from a different CWD (`nu scripts/AI/<script>.nu`
# from the workspace root, as documented). `lib` returns the helper's stdout as a
# string and raises on failure; run-step below turns that into a reported FAIL.
def lib [...args: string] {
    let out = (nu ($env.FILE_PWD | path join "1-lib.nu") ...$args | complete)
    if $out.exit_code != 0 {
        error make { msg: $"1-lib.nu ($args | str join ' ') failed \(exit $($out.exit_code)\): ($out.stderr | str trim)" }
    }
    $out.stdout | str trim
}

def run-step [name: string, action: closure] {
    print $"==> ($name)"
    let ok = (try { do $action; true } catch { false })
    if not $ok {
        print $"[FAIL] ($name)"
    }
    { step: $name, ok: $ok }
}

def main [--strict, --update-graph] {
    let root = (lib workspace-root)
    let ai = (lib ai-dir)
    cd $root

    mut results = []

    $results = ($results | append (run-step "3-check-classes" {
        nu ($ai | path join "3-check-classes.nu")
    }))

    $results = ($results | append (run-step "4-audit-scss" {
        if $strict {
            nu ($ai | path join "4-audit-scss.nu") --strict
        } else {
            nu ($ai | path join "4-audit-scss.nu")
        }
    }))

    $results = ($results | append (run-step "5-audit-docs-and-i18n" {
        if $strict {
            nu ($ai | path join "5-audit-docs-and-i18n.nu") --strict
        } else {
            nu ($ai | path join "5-audit-docs-and-i18n.nu")
        }
    }))

    $results = ($results | append (run-step "cargo check --workspace" {
        cargo check --workspace
    }))

    $results = ($results | append (run-step "cargo clippy --workspace" {
        cargo clippy --workspace
    }))

    $results = ($results | append (run-step "cargo test --workspace" {
        cargo test --workspace
    }))

    for feat in ["rich_text", "button", "tabs", "theme", "contact_card", "masonry"] {
        $results = ($results | append (run-step $"feature-isolation: ($feat)" {
            cargo check -p shadow-design --no-default-features --features $feat
        }))
    }

    if $update_graph {
        $results = ($results | append (run-step "graphify update" {
            run-external (lib graphify-bin) "update" "."
        }))
    }

    let failed = ($results | where not ok)
    print $"\nSummary: (($results | length) - ($failed | length))/($results | length) passed"
    if ($failed | is-not-empty) {
        print $"Failed: ($failed | get step | str join ', ')"
        exit 1
    }
}
