#!/usr/bin/env nu
# Description: Audit feature docs/nav parity, version parity (README + workspace member lockstep), IconKind counts, CHANGELOG mirror pointer, and residual Italian text.
# Usage: nu scripts/AI/5-audit-docs-and-i18n.nu [--strict] [--samples <n>]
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

def doc-table-features [path: string, prefix: string] {
    open --raw $path
    | lines
    | where {|l| ($l | str trim | str starts-with $prefix) }
    # Feature names may contain hyphens (`rich-text`, `chart-*`, …), so the
    # character class must include `-` or hyphenated features are never seen.
    | each {|l| $l | parse --regex r#'\|\s*`(?<f>[a-z0-9_-]+)`\s*\|'# | get f }
    | flatten
    | uniq
}

def nav-mapped-features [path: string] {
    open --raw $path
    | lines
    | where {|l| $l =~ 'features\s*:\s*&\[' }
    | each {|l| $l | parse --regex r#'"(?<f>[a-z0-9_-]+)"'# | get f }
    | flatten
    | uniq
}

def strip-italian-locale-fn [text: string] {
    let lines = ($text | lines | enumerate)
    mut out = []
    mut in_fn = false
    mut started = false
    mut depth = 0
    for r in $lines {
        let line = $r.item
        if not $in_fn and ($line =~ 'pub fn italian\s*\(') {
            $in_fn = true
            $started = false
            $depth = 0
        }
        if $in_fn {
            let len = ($line | str length)
            let opens = $len - ($line | str replace -a "{" "" | str length)
            let closes = $len - ($line | str replace -a "}" "" | str length)
            if $opens > 0 { $started = true }
            $depth = $depth + $opens - $closes
            if $started and $depth <= 0 {
                $in_fn = false
                $started = false
                $depth = 0
            }
        } else {
            $out = ($out | append $r)
        }
    }
    $out
}

def main [--strict, --samples: int = 5] {
    let root = (lib workspace-root)
    let cargo = (open ($root | path join "crate" "Cargo.toml"))
    let cargo_ver = $cargo.package.version
    # Only `default`/`all` are aliases; every other feature is canonical —
    # including hyphenated ones (`rich-text`, `number-input`, `chart-*`, …),
    # which used to be excluded here and therefore never audited (#110 item 3).
    let non_alias = ($cargo.features | columns | where {|k|
        $k != "default" and $k != "all"
    })

    mut issues = 0

    # (1) Feature parity across lib.rs, README.md, crate/README.md, showcase/src/components/nav.rs
    let lib_feats = (doc-table-features ($root | path join "crate" "src" "lib.rs") "//! |")
    let root_readme_feats = (doc-table-features ($root | path join "README.md") "|")
    let crate_readme_feats = (doc-table-features ($root | path join "crate" "README.md") "|")
    let nav_feats = (nav-mapped-features ($root | path join "showcase" "src" "components" "nav.rs"))

    let miss_lib = ($non_alias | where {|f| not ($f in $lib_feats) })
    let miss_root_rd = ($non_alias | where {|f| not ($f in $root_readme_feats) })
    let miss_crate_rd = ($non_alias | where {|f| not ($f in $crate_readme_feats) })
    let miss_nav = ($non_alias | where {|f| not ($f in $nav_feats) })

    print $"[1] Cargo features \(($non_alias | length) canonical\):"
    for pair in [
        { label: "crate/src/lib.rs", missing: $miss_lib },
        { label: "README.md", missing: $miss_root_rd },
        { label: "crate/README.md", missing: $miss_crate_rd },
        { label: "showcase/src/components/nav.rs", missing: $miss_nav },
    ] {
        let cnt = ($pair.missing | length)
        if $cnt > 0 { $issues = $issues + 1 }
        let preview = if $cnt == 0 { "ok" } else {
            let s = ($pair.missing | first $samples | str join ", ")
            let ex = if $cnt > $samples { $" ... \(+($cnt - $samples)\)" } else { "" }
            $"missing ($cnt): ($s)($ex)"
        }
        print $"  ($pair.label): ($preview)"
    }

    # (2) Version parity
    let root_ver = (open --raw ($root | path join "README.md") | parse --regex r#'version\s*=\s*"(?<v>[^"]+)"'# | get v | uniq)
    let crate_ver = (open --raw ($root | path join "crate" "README.md") | parse --regex r#'version\s*=\s*"(?<v>[^"]+)"'# | get v | uniq)
    let ver_ok_root = ($root_ver | all {|v| $v == $cargo_ver }) and ($root_ver | is-not-empty)
    let ver_ok_crate = ($crate_ver | all {|v| $v == $cargo_ver }) and ($crate_ver | is-not-empty)
    if not ($ver_ok_root and $ver_ok_crate) { $issues = $issues + 1 }
    print $"[2] Version parity \(Cargo=($cargo_ver)\): README.md=($root_ver | str join ',') | crate/README.md=($crate_ver | str join ',')"

    # (2b) Workspace member lockstep: every member manifest must declare the
    # same package version as the facade crate (issue #318 — stale versions like
    # showcase 0.5.0 slipped through unnoticed). The package version is the
    # first `version = "..."` line of each manifest ([package] comes first).
    let root_cargo = (open ($root | path join "Cargo.toml"))
    mut member_versions = []
    for m in ($root_cargo.workspace.members | default []) {
        let manifest = ($root | path join $m "Cargo.toml")
        if ($manifest | path exists) {
            let mv = (
                open --raw $manifest
                | parse --regex r#'version\s*=\s*"(?<v>[^"]+)"'#
                | get v
                | first
            )
            $member_versions = ($member_versions | append { member: $m, version: $mv })
        }
    }
    let member_drift = ($member_versions | where {|r| $r.version != $cargo_ver })
    if not ($member_drift | is-empty) { $issues = $issues + 1 }
    let drift_txt = if ($member_drift | is-empty) {
        "ok"
    } else {
        $member_drift | each {|r| $"($r.member)=($r.version)" } | str join ", "
    }
    print $"[2b] Member version lockstep \(vs ($cargo_ver)\): ($drift_txt)"

    # (3) IconKind count parity
    # The IconKind enum lives in the shadow-icons crate (`icons/src/lib.rs`);
    # `crate/src/icon.rs` no longer exists, and `open` on a missing file used
    # to abort the whole script before checks [3]–[5] (#110 item 4).
    let icon_kind_path = ($root | path join "icons" "src" "lib.rs")
    mut icon_count = 0
    let icon_skipped = not ($icon_kind_path | path exists)
    if $icon_skipped {
        print $"[3] IconKind count: SKIPPED — ($icon_kind_path | path relative-to $root) not found"
    } else {
        mut in_icon_enum = false
        for line in (open --raw $icon_kind_path | lines) {
            let trimmed = ($line | split row "//" | first | str trim)
            if not $in_icon_enum {
                if ($trimmed | str starts-with "pub enum IconKind") and ($trimmed | str contains "{") {
                    $in_icon_enum = true
                }
            } else {
                if ($trimmed | str starts-with "}") {
                    break
                }
                if $trimmed != "" {
                    $icon_count = $icon_count + 1
                }
            }
        }
    }

    if not $icon_skipped {
        let icon_checks = [
            { file: "README.md", nums: (open --raw ($root | path join "README.md") | parse --regex r#'(?<n>\d+)\s*`?IconKind'# | get n) },
            { file: "crate/README.md", nums: (open --raw ($root | path join "crate" "README.md") | parse --regex r#'(?<n>\d+)\s*`?IconKind'# | get n) },
            { file: "showcase/src/components/nav.rs", nums: (open --raw ($root | path join "showcase" "src" "components" "nav.rs") | parse --regex r#'(?<n>\d+)\s+(?:icone|icons)\b'# | get n) },
            { file: "showcase/src/pages/icons.rs", nums: (open --raw ($root | path join "showcase" "src" "pages" "icons.rs") | parse --regex r#'(?<n>\d+)\s+(?:icone|icons)\b'# | get n) },
        ]
        mut icon_mismatches = []
        for c in $icon_checks {
            let bad = ($c.nums | where {|n| ($n | into int) != $icon_count })
            if ($bad | is-not-empty) or ($c.nums | is-empty) {
                $icon_mismatches = ($icon_mismatches | append $"($c.file)=($c.nums | str join ',')")
            }
        }
        if ($icon_mismatches | is-not-empty) { $issues = $issues + 1 }
        print $"[3] IconKind count \(actual=($icon_count)\): (if ($icon_mismatches | is-empty) { 'ok' } else { $icon_mismatches | str join ' | ' })"
    }

    # (4) CHANGELOG: root CHANGELOG.md is now a stub pointer to crate/CHANGELOG.md
    # (single source of truth). Verify the pointer instead of byte-equality.
    let ch_root = (open --raw ($root | path join "CHANGELOG.md"))
    let ch_crate = (open --raw ($root | path join "crate" "CHANGELOG.md"))
    let ch_ptr_ok = ($ch_root | str contains "crate/CHANGELOG.md")
    let ch_crate_ok = (($ch_crate | str length) > 0) and not ($ch_crate | str contains "Moved")
    let ch_ok = ($ch_ptr_ok and $ch_crate_ok)
    if not $ch_ok { $issues = $issues + 1 }
    print $"[4] CHANGELOG stub -> crate/CHANGELOG.md: (if $ch_ok { 'ok' } else { 'BROKEN POINTER' })"

    # (5) Residual Italian text
    let it_re = '(?i)([àèéìòù]|\b(della|delle|degli|dello|nella|nelle|negli|alla|alle|agli|dalla|dalle|sulla|sulle|puoi|tutti|tutte|oppure|esempio|esempi|componenti|componente|pulsante|pulsanti|scheda|schede|finestra|finestre|pannello|pannelli|ricerca|cerca|seleziona|caricamento|errore|successo|chiudi|nessuna|nessun|opzione|opzioni|dimensione|dimensioni|colore|colori|sfondo|testo|icone|icona|utilizzo|avviare|espositore|libreria|struttura|inserimento|navigazione|grafici|valore|valori|stile|stili|stato|stati|senza|tramite|predefinito|predefinita|personalizzazione|aggiungi|rimuovi|copiato|appunti|sicurezza|questo|questa|questi|queste|anche|molto|ogni|altri|altro|altra|altre|nuovo|nuova|nuovi|nuove)\b)'

    let md_files = (
        (glob $"($root)/*.md")
        | append (glob $"($root)/crate/*.md")
        | append (glob $"($root)/showcase/*.md")
        | where {|f| (($f | path type) != "symlink") }
    )
    let all_files = ((lib crate-rs-files | from json) | append (lib showcase-rs-files | from json) | append $md_files | uniq | sort)

    mut it_hits = []
    mut it_files = 0
    for f in $all_files {
        let rel = ($f | path relative-to $root)
        # locale.rs moved to the extracted shadow-a11y crate in issue #81.
        let rows = if $rel == "a11y/src/locale.rs" {
            strip-italian-locale-fn (open --raw $f)
        } else {
            (open --raw $f | lines | enumerate)
        }
        let matched = ($rows | where {|r| $r.item =~ $it_re })
        if ($matched | is-not-empty) {
            $it_files = $it_files + 1
            for m in $matched {
                $it_hits = ($it_hits | append $"($rel):($m.index + 1)")
            }
        }
    }
    if ($it_hits | is-not-empty) { $issues = $issues + 1 }
    let it_sample = if ($it_hits | is-empty) { "ok" } else {
        let s = ($it_hits | first $samples | str join ", ")
        let ex = if ($it_hits | length) > $samples { $" ... \(+(($it_hits | length) - $samples)\)" } else { "" }
        $"($s)($ex)"
    }
    print $"[5] Residual Italian \(excluding Locale::italian\): ($it_hits | length) lines across ($it_files) files | ($it_sample)"

    if $strict and $issues > 0 {
        exit 1
    }
}
