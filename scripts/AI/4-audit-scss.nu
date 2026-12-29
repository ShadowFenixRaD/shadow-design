#!/usr/bin/env nu
# Description: Audit crate/scss/components/*.scss for theme leaks, z-index, font, radius, and border tokens.
# Usage: nu scripts/AI/4-audit-scss.nu [--strict] [--samples <n>]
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

def main [--strict, --samples: int = 5] {
    let root = (lib workspace-root)
    let files = (lib scss-component-files | from json)

    mut violet_leaks = []
    mut overlay_z = []
    mut bad_fonts = []
    mut bad_radius = []
    mut neutral_borders = []

    for file in $files {
        let rel = ($file | path relative-to $root)
        let lines = (open --raw $file | lines | enumerate)

        mut in_violet_variant = false
        mut variant_depth = 0
        mut in_block_comment = false

        for r in $lines {
            let line_no = ($r.index + 1)
            let raw = $r.item
            let trimmed = ($raw | str trim)

            if $in_block_comment {
                if ($trimmed | str contains "*/") { $in_block_comment = false }
                continue
            }
            if ($trimmed | str starts-with "/*") {
                if not ($trimmed | str contains "*/") { $in_block_comment = true }
                continue
            }
            if ($trimmed | str starts-with "//") or ($trimmed == "") {
                continue
            }

            # Track explicit --violet variant blocks (e.g. &--violet { ... }, &--glow-violet { ... }, &--selected-violet { ... })
            let len = ($raw | str length)
            let opens = $len - ($raw | str replace -a "{" "" | str length)
            let closes = $len - ($raw | str replace -a "}" "" | str length)

            if not $in_violet_variant and ($trimmed =~ '--([a-z]+-)*violet\b') and ($opens > 0) {
                $in_violet_variant = true
                $variant_depth = ($opens - $closes)
                if $variant_depth <= 0 { $in_violet_variant = false; $variant_depth = 0 }
                continue
            } else if $in_violet_variant {
                $variant_depth = $variant_depth + $opens - $closes
                if $variant_depth <= 0 { $in_violet_variant = false; $variant_depth = 0 }
                continue
            }

            let code = ($trimmed | split row "//" | first | str trim)
            let loc = $"($rel):($line_no)"

            # (1) Hardcoded purple/violet leaks
            if not ($code =~ '--([a-z]+-)*violet\b') and ($code =~ '(?i)(168,\s*85,\s*247|#a855f7|#c084fc|#d8b4fe|#3b0764|59,\s*7,\s*100|\$violet-)') {
                $violet_leaks = ($violet_leaks | append $loc)
            }

            # (2) Hardcoded overlay z-index >= 10 not using z(...) or var(...)
            if ($code =~ 'z-index\s*:') and not ($code | str contains "z(") and not ($code | str contains "var(") {
                let m = ($code | parse --regex r#'z-index\s*:\s*(?<num>-?\d+)'#)
                if ($m | is-not-empty) {
                    let zval = ($m | first | get num | into int)
                    if $zval >= 10 {
                        $overlay_z = ($overlay_z | append $"($loc) \(z=($zval)\)")
                    }
                }
            }

            # (3) Non-standard font-family (not var(--sd-font-*) or inherit)
            if ($code =~ 'font-family\s*:') {
                let val = ($code | split row ":" | skip 1 | str join ":" | str replace -a ";" "" | str trim)
                if not (($val | str contains "var(--sd-font-") or ($val == "inherit")) {
                    $bad_fonts = ($bad_fonts | append $"($loc) \(($val)\)")
                }
            }

            # (4) Hardcoded border-radius px/rem (ignoring 0, 50%, inherit, var(--sd-radius-*))
            if ($code =~ 'border-radius\s*:') and not ($code | str contains "var(--sd-radius-") {
                let val = ($code | split row ":" | skip 1 | str join ":" | str replace -a ";" "" | str trim)
                if not ($val in ["0", "0px", "0rem", "50%", "inherit"]) and ($val =~ '(?i)[1-9][0-9.]*(px|rem)|0\.[0-9]+(px|rem)') {
                    $bad_radius = ($bad_radius | append $"($loc) \(($val)\)")
                }
            }

            # (5) Hardcoded neutral border colors
            if ($code =~ 'border[^:]*:') and not ($code | str contains "var(--sd-border-") {
                if ($code =~ 'rgba\(\s*255\s*,\s*255\s*,\s*255|\$zinc-') {
                    $neutral_borders = ($neutral_borders | append $loc)
                }
            }
        }
    }

    let report = [
        { name: "violet_leaks", items: $violet_leaks },
        { name: "overlay_z_index", items: $overlay_z },
        { name: "non_standard_font", items: $bad_fonts },
        { name: "hardcoded_radius", items: $bad_radius },
        { name: "neutral_borders", items: $neutral_borders },
    ]

    mut total = 0
    print $"SCSS audit across ($files | length) component files:"
    for cat in $report {
        let cnt = ($cat.items | length)
        $total = $total + $cnt
        let sample_str = if $cnt == 0 {
            "ok"
        } else {
            let shown = ($cat.items | first $samples | str join ", ")
            let extra = if $cnt > $samples { $" ... \(+($cnt - $samples)\)" } else { "" }
            $"($shown)($extra)"
        }
        print $"  ($cat.name): ($cnt) | ($sample_str)"
    }

    if $strict and $total > 0 {
        exit 1
    }
}
