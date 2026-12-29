#!/usr/bin/env nu
# Description: Mechanically migrate crate/scss/components/*.scss onto unified --sd-* tokens and z() layers.
# Usage: nu scripts/AI/7-fix-scss-tokens.nu [--dry-run]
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

def alpha-pct [alpha: string] {
    ((($alpha | into float) * 100.0) | math round | into int)
}

def replace-regex-all [input: string, pattern: string, replacer: closure] {
    mut s = $input
    loop {
        let matches = ($s | parse --regex $pattern)
        if ($matches | is-empty) { break }
        let m = ($matches | first)
        let next = (do $replacer $m $s)
        if $next == $s { break }
        $s = $next
    }
    $s
}

def fix-violet [code: string] {
    if not ($code =~ '(?i)(168|192|147|124|139|59|#a855f7|#c084fc|#d8b4fe|#9333ea|#7c3aed|#8b5cf6|#7e22ce|#3b0764|\$violet-|\$color-accent)') {
        return $code
    }
    mut s = $code

    # 1. rgba(var(--sd-accent-rgb, 168, 85, 247), alpha) -> color-mix
    $s = (replace-regex-all $s '(?<full>rgba\(\s*var\(--sd-accent-rgb\s*,\s*168\s*,\s*85\s*,\s*247\s*\)\s*,\s*(?<alpha>[0-9.]+)\s*\))' {|m, cur|
        let pct = (alpha-pct $m.alpha)
        $cur | str replace $m.full $"color-mix\(in srgb, var\(--sd-accent\) ($pct)%, transparent\)"
    })

    # 2. var(--sd-(accent*|focus-ring|ring-color|highlight-color), <violet fallback>) -> var(--sd-*)
    $s = ($s | str replace -ra 'var\(\s*(--sd-(?:accent[a-z-]*|focus-ring|ring-color|highlight-color))\s*,\s*rgba\(\s*168\s*,\s*85\s*,\s*247\s*,\s*[0-9.]+\s*\)\s*\)' 'var($1)')
    $s = ($s | str replace -ra '(?i)var\(\s*(--sd-(?:accent[a-z-]*|focus-ring|ring-color|highlight-color))\s*,\s*(?:#a855f7|#c084fc|#d8b4fe|#9333ea|#7c3aed|#8b5cf6|\$violet-[a-z-]+)\s*\)' 'var($1)')

    # 3. Standalone violet rgba(...) -> color-mix / --sd-accent-soft-bg
    $s = (replace-regex-all $s '(?<full>rgba\(\s*(?:168\s*,\s*85\s*,\s*247|147\s*,\s*51\s*,\s*234|124\s*,\s*58\s*,\s*237|139\s*,\s*92\s*,\s*246)\s*,\s*(?<alpha>[0-9.]+)\s*\))' {|m, cur|
        let pct = (alpha-pct $m.alpha)
        $cur | str replace $m.full $"color-mix\(in srgb, var\(--sd-accent\) ($pct)%, transparent\)"
    })
    $s = (replace-regex-all $s '(?<full>rgba\(\s*192\s*,\s*132\s*,\s*252\s*,\s*(?<alpha>[0-9.]+)\s*\))' {|m, cur|
        let pct = (alpha-pct $m.alpha)
        $cur | str replace $m.full $"color-mix\(in srgb, var\(--sd-accent-strong\) ($pct)%, transparent\)"
    })
    $s = ($s | str replace -ra 'rgba\(\s*59\s*,\s*7\s*,\s*100\s*,\s*[0-9.]+\s*\)' 'var(--sd-accent-soft-bg)')

    # 4. Raw violet hexes and $violet-* / $color-accent* variables
    $s = ($s | str replace -ra '(?i)(#a855f7|#9333ea|#7c3aed|#8b5cf6|#7e22ce|#3b0764)\b' 'var(--sd-accent)')
    $s = ($s | str replace -ra '(?i)(#c084fc|#d8b4fe)\b' 'var(--sd-accent-strong)')
    $s = ($s | str replace -ra '\$(?:violet-(?:accent|primary)|color-accent(?:-[a-z-]+)?)\b' 'var(--sd-accent)')
    $s = ($s | str replace -ra '\$violet-highlight\b' 'var(--sd-accent-strong)')
    $s = ($s | str replace -ra '\$violet-glow\b' 'var(--sd-accent-glow)')
    $s
}

def fix-font [code: string] {
    if not ($code =~ 'font-family\s*:') { return $code }
    let parts = ($code | split row ":")
    let prop = ($parts | first)
    let rest = ($parts | skip 1 | str join ":" | str replace -a ";" "" | str trim)
    if ($rest | str contains "var(--sd-font-") or ($rest == "inherit") { return $code }
    let tok = if ($rest =~ '(?i)mono') { "var(--sd-font-mono)" } else { "var(--sd-font-sans)" }
    $"($prop): ($tok);"
}

def fix-border [code: string] {
    if not ($code =~ 'border[^:]*:') or ($code | str contains "var(--sd-border-") { return $code }
    mut s = $code
    $s = (replace-regex-all $s '(?<full>rgba\(\s*255\s*,\s*255\s*,\s*255\s*,\s*(?<alpha>[0-9.]+)\s*\))' {|m, cur|
        let a = ($m.alpha | into float)
        let tok = if $a <= 0.12 {
            "var(--sd-border-subtle)"
        } else if $a <= 0.22 {
            "var(--sd-border-default)"
        } else {
            "var(--sd-border-strong)"
        }
        $cur | str replace $m.full $tok
    })
    $s = ($s | str replace -ra '\$zinc-800\b' 'var(--sd-border-subtle)')
    $s = ($s | str replace -ra '\$(?:zinc-700|zinc-600)\b' 'var(--sd-border-default)')
    $s
}

def radius-token [num: float, unit: string] {
    let px = if ($unit | str downcase) == "rem" { $num * 16.0 } else { $num }
    if $px >= 999.0 {
        "var(--sd-radius-full)"
    } else if $px <= 5.0 {
        "var(--sd-radius-xs)"
    } else if $px <= 10.0 {
        "var(--sd-radius-sm)"
    } else if $px <= 14.0 {
        "var(--sd-radius-md)"
    } else {
        "var(--sd-radius-lg)"
    }
}

def fix-radius [code: string] {
    if not ($code =~ 'border-radius\s*:') or ($code | str contains "var(--sd-radius-") { return $code }
    let parts = ($code | split row ":")
    let val = ($parts | skip 1 | str join ":" | str replace -a ";" "" | str trim)
    if ($val in ["0", "0px", "0rem", "50%", "inherit"]) { return $code }
    if not ($val =~ '(?i)[1-9][0-9.]*(px|rem)|0\.[0-9]+(px|rem)') { return $code }

    let rhs = (replace-regex-all $val '(?<full>(?<num>[1-9][0-9.]*|0\.[0-9]+)(?<unit>px|rem))' {|m, cur|
        let tok = (radius-token ($m.num | into float) $m.unit)
        $cur | str replace $m.full $tok
    })
    $"($parts | first): ($rhs);"
}

def z-layer-name [zval: int, fname: string] {
    match $zval {
        10 => "local-overlay",
        20 => "sticky",
        25 => "sidebar",
        30 => "header",
        40 => (if $fname == "_menubar.scss" { "menubar" } else { "marquee" }),
        50 => "loading-overlay",
        56 | 60 => (if $fname == "_affix.scss" { "affix" } else { "speed-dial" }),
        65 => "drawer-back",
        70 => "drawer",
        75 => "modal-back",
        80 => "modal",
        85 => "modal-content",
        90 => "notification",
        95 => "coachmark",
        100 => "tooltip",
        989 => "popover-back",
        990 | 999 => (if $fname == "_date_picker.scss" { "calendar" } else { "popover" }),
        995 => (if $fname == "_context_menu.scss" { "context-menu-back" } else { "dropdown-back" }),
        1000 => (if $fname == "_context_menu.scss" { "context-menu" } else { "dropdown" }),
        1050 => "command-palette",
        _ => ""
    }
}

def fix-zindex [code: string, fname: string] {
    if not ($code =~ 'z-index\s*:') or ($code | str contains "z(") or ($code | str contains "var(") { return $code }
    let m = ($code | parse --regex '(?<full>z-index\s*:\s*(?<num>-?\d+))')
    if ($m | is-empty) { return $code }
    let first_m = ($m | first)
    let zval = ($first_m.num | into int)
    if $zval < 10 { return $code }
    let layer = (z-layer-name $zval $fname)
    if $layer == "" { return $code }
    $code | str replace $first_m.full $"z-index: z\('($layer)'\)"
}

def split-inline-comment [raw: string] {
    if ($raw | str contains "://") or not ($raw | str contains "//") {
        return { code: $raw, comment: "" }
    }
    let idx = ($raw | str index-of "//")
    {
        code: ($raw | str substring 0..<$idx),
        comment: ($raw | str substring $idx..),
    }
}

def ensure-zindex-use [text: string] {
    if not ($text =~ '\bz\(') or ($text =~ "@use\\s+['\"]\\.\\./zindex['\"]") {
        return $text
    }
    if ($text | str contains "@use '../variables' as *;") {
        return ($text | str replace "@use '../variables' as *;" "@use '../variables' as *;\n@use '../zindex' as *;")
    }
    "@use '../zindex' as *;\n" + $text
}

def transform-file [file: string] {
    let fname = ($file | path basename)
    let raw_text = (open --raw $file)
    let had_trailing_nl = ($raw_text | str ends-with "\n")
    let lines = ($raw_text | lines)

    mut out = []
    mut changes = 0
    mut in_violet_variant = false
    mut variant_depth = 0
    mut in_block_comment = false

    for raw in $lines {
        let trimmed = ($raw | str trim)
        if $in_block_comment {
            if ($trimmed | str contains "*/") { $in_block_comment = false }
            $out = ($out | append $raw)
            continue
        }
        if ($trimmed | str starts-with "/*") {
            if not ($trimmed | str contains "*/") { $in_block_comment = true }
            $out = ($out | append $raw)
            continue
        }
        if ($trimmed | str starts-with "//") or ($trimmed == "") {
            $out = ($out | append $raw)
            continue
        }

        let len = ($raw | str length)
        let opens = $len - ($raw | str replace -a "{" "" | str length)
        let closes = $len - ($raw | str replace -a "}" "" | str length)
        let is_violet_sel = ($trimmed =~ '(--violet\b|--purple\b|--glow-violet\b|--selected-violet\b)')

        if not $in_violet_variant and $is_violet_sel and ($opens > 0) {
            $in_violet_variant = true
            $variant_depth = ($opens - $closes)
            if $variant_depth <= 0 { $in_violet_variant = false; $variant_depth = 0 }
            $out = ($out | append $raw)
            continue
        } else if $in_violet_variant {
            $variant_depth = $variant_depth + $opens - $closes
            if $variant_depth <= 0 { $in_violet_variant = false; $variant_depth = 0 }
            $out = ($out | append $raw)
            continue
        }

        let parts = (split-inline-comment $raw)
        let lead_len = ($parts.code | str length) - ($parts.code | str trim --left | str length)
        let indent = if $lead_len > 0 { $parts.code | str substring 0..<$lead_len } else { "" }
        let trail_len = ($parts.code | str length) - ($parts.code | str trim --right | str length)
        let trail_ws = if $trail_len > 0 {
            let start = ($parts.code | str length) - $trail_len
            $parts.code | str substring $start..
        } else { "" }
        let orig_code = ($parts.code | str trim)
        mut code = $orig_code

        if not $is_violet_sel {
            $code = (fix-violet $code)
        }
        $code = (fix-font $code)
        $code = (fix-border $code)
        $code = (fix-radius $code)
        $code = (fix-zindex $code $fname)

        let rebuilt = if $code == $orig_code {
            $raw
        } else {
            $"($indent)($code)($trail_ws)($parts.comment)"
        }
        if $rebuilt != $raw { $changes = $changes + 1 }
        $out = ($out | append $rebuilt)
    }

    let joined = ($out | str join "\n") + (if $had_trailing_nl { "\n" } else { "" })
    let final_text = (ensure-zindex-use $joined)
    { text: $final_text, changes: $changes, modified: ($final_text != $raw_text) }
}

def main [--dry-run] {
    let root = (lib workspace-root)
    let files = (lib scss-component-files | from json)
    mut modified_files = 0
    mut total_lines = 0

    for file in $files {
        let res = (transform-file $file)
        if $res.modified {
            $modified_files = $modified_files + 1
            $total_lines = $total_lines + $res.changes
            let rel = ($file | path relative-to $root)
            print $"  ($rel): ($res.changes) lines"
            if not $dry_run {
                $res.text | save --force $file
            }
        }
    }

    let mode = if $dry_run { "dry-run" } else { "applied" }
    print $"SCSS token migration \(($mode)\): ($modified_files)/($files | length) files, ($total_lines) lines updated"
}
