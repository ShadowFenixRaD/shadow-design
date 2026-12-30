#!/usr/bin/env nu
# Description: Mechanical re-gating of `crate/src/lib.rs` module declarations for the issue #316
#   domain umbrellas: every folded per-module `#[cfg(feature = "<module>")]` gate on
#   `pub mod <module>;` and its prelude re-export becomes `#[cfg(feature = "<umbrella>")]`.
#   The mapping table below is the single source of truth (separation audit §2 tables). Only
#   Kind-A (umbrella-exclusive) modules are remapped; shared-component features keep their own gate.
# Usage: nu scripts/AI/15-feature-umbrella-remap.nu [--dry-run]
# Reused modules: scripts/AI/1-lib.nu (apply-replacements via CLI dispatch, see `lib-run`)

# Helpers live in scripts/AI/1-lib.nu and are reached through its CLI dispatch
# (nushell `source` resolves parse-time paths against the caller CWD; issue #110).
def lib-run [
    command: string
    files: string
    rules: string
    --dry-run
    --label: string = "Replacements"
] {
    let dry_flag = if $dry_run { ["--dry-run"] } else { [] }
    let out = (nu ($env.FILE_PWD | path join "1-lib.nu") $command $files $rules ...$dry_flag "--label" $label | complete)
    if ($out.stdout | str trim | is-not-empty) {
        print ($out.stdout | str trim)
    }
    if $out.exit_code != 0 {
        error make { msg: $"1-lib.nu ($command) failed \(exit $($out.exit_code)\): ($out.stderr | str trim)" }
    }
}

# Resolve workspace root by walking up from FILE_PWD/PWD (same rule as 1-lib.nu).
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

# module -> owning umbrella (Kind-A members only; issue #316 audit §2).
def umbrella-map [] {
    {
        # forms
        form: forms, fieldset: forms, input: forms, checkbox: forms, radio: forms,
        switch: forms, number_input: forms, pin_input: forms, slider: forms,
        rating: forms, select: forms, date_picker: forms, color_picker: forms,
        transfer_list: forms, chip: forms, segmented_control: forms,
        # overlays
        modal: overlays, drawer: overlays, context_menu: overlays, hover_card: overlays,
        coachmark: overlays, speed_dial: overlays, command_palette: overlays,
        alert_dialog: overlays,
        # navigation
        navbar: navigation, tabs: navigation, breadcrumbs: navigation, nav_link: navigation,
        bottom_navigation: navigation, stepper: navigation, menubar: navigation,
        app_shell: navigation, navigation_menu: navigation, overflow_set: navigation,
        # feedback_status
        alert: feedback_status, notification: feedback_status, skeleton: feedback_status,
        indicator: feedback_status,
        # data_display
        card: data_display, list: data_display, tree: data_display, table: data_display,
        virtual_list: data_display, timeline: data_display, masonry: data_display,
        media_card: data_display, document_card: data_display, attachment_card: data_display,
        contact_card: data_display, facepile: data_display, activity_feed: data_display,
        # content_media
        spoiler: content_media, accordion: content_media, carousel: content_media,
        chat: content_media, highlight: content_media, code_highlight: content_media,
        # layout_primitives
        grid: layout_primitives, group: layout_primitives, stack: layout_primitives,
        center: layout_primitives, divider: layout_primitives,
        # interaction
        resizable: interaction, scroll_area: interaction, affix: interaction, keytip: interaction,
    }
}

def main [--dry-run] {
    let lib = ((workspace-root) | path join "crate" "src" "lib.rs")
    if not ($lib | path exists) {
        error make { msg: $"lib.rs not found at ($lib)" }
    }

    let map = (umbrella-map)
    let q = '"'
    mut rules = []
    for m in ($map | columns) {
        let u = ($map | get $m)
        let cfg_old = "#[cfg(feature = " + $q + $m + $q + ")]"
        let cfg_new = "#[cfg(feature = " + $q + $u + $q + ")]"
        # `pub mod` declaration site + prelude re-export site (4-space indent).
        $rules = ($rules | append {
            pattern: ($cfg_old + "\npub mod " + $m + ";"),
            replacement: ($cfg_new + "\npub mod " + $m + ";"),
            mode: "literal",
        })
        $rules = ($rules | append {
            pattern: ($cfg_old + "\n    pub use crate::" + $m + "::*;"),
            replacement: ($cfg_new + "\n    pub use crate::" + $m + "::*;"),
            mode: "literal",
        })
    }

    lib-run "apply-replacements" ([$lib] | to json) ($rules | to json) --dry-run=$dry_run --label "umbrella re-gating"

    if not $dry_run {
        # Post-check: no Kind-A module may keep its own cfg gate in lib.rs anymore.
        let text = (open --raw $lib)
        let q2 = '"'
        mut stale = []
        for m in ($map | columns) {
            let pat = "#[cfg(feature = " + $q2 + $m + $q2 + ")]"
            if ($text | str contains $pat) {
                $stale = ($stale | append $m)
            }
        }
        if ($stale | is-not-empty) {
            error make { msg: $"stale per-module cfg gates remain for: ($stale | str join ', ')" }
        }
        print "post-check OK: no stale Kind-A cfg gates in lib.rs"
    }
}
