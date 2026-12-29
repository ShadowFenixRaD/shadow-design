#!/usr/bin/env nu
# Description: Deploy the built showcase web bundle to the web root.
#   Safety model (issue #110 item 8): the live target is NEVER deleted before
#   the new bundle is fully staged. The build is copied into a staging sibling
#   directory, ownership/permissions are fixed there, and the swap uses two
#   atomic renames (target -> timestamped backup, staging -> target) with
#   automatic rollback if the second rename fails. The previous version did
#   `rm -rf <webroot>` BEFORE copying, so a failing `cp` left the site empty.
# Usage: nu deploy.nu [--target <dir>] [--dist <dir>] [--owner <user[:group]>] [--skip-build]
#   --target      web root to deploy into (default: $env.DEPLOY_WEB_ROOT or
#                 /var/www/shadow-design; previously hardcoded)
#   --dist        built bundle directory (default: <repo>/target/dx/showcase/
#                 release/web/public, resolved from the script location, not CWD)
#   --owner       chown owner for the deployed tree (default: $env.DEPLOY_WEB_OWNER
#                 or nginx:nginx, preserving the previous behavior)
#   --skip-build  do not run `dx build`; deploy the existing --dist as-is
# Reused modules: none (standalone; paths resolve from $env.FILE_PWD)

# Runs an external command and raises on failure, surfacing stderr. Used instead
# of bare calls + LAST_EXIT_CODE checks, whose semantics differ across nushell
# versions (on current versions a bare failing external command aborts the script
# before rollback/cleanup can run, and LAST_EXIT_CODE can read as 0 after pipes).
def run-checked [
    what: string
    ...cmd: string
] {
    let r = (run-external ...$cmd | complete)
    if $r.exit_code != 0 {
        error make { msg: $"($what) failed \(exit $($r.exit_code)\): ($r.stderr | str trim)" }
    }
}

def main [
    --target: string = ""
    --dist: string = ""
    --owner: string = ""
    --skip-build
] {
    # This script lives at the repository root, and $env.FILE_PWD is its
    # directory no matter where `nu` was invoked from (the old version read
    # the bundle from $env.PWD, i.e. whatever CWD the operator happened to be in).
    let repo_root = ($env.FILE_PWD | path expand)
    let target = if ($target | is-not-empty) { $target } else { ($env.DEPLOY_WEB_ROOT? | default "/var/www/shadow-design") }
    let dist = if ($dist | is-not-empty) { $dist } else { ($repo_root | path join "target" "dx" "showcase" "release" "web" "public") }
    let owner = if ($owner | is-not-empty) { $owner } else { ($env.DEPLOY_WEB_OWNER? | default "nginx:nginx") }

    if not $skip_build {
        print "(ansi green_bold)[1/5](ansi reset) Building Dioxus web bundle in release mode..."
        # Captured (not streamed) so the exit code can be checked reliably on
        # both old and new nushell: a bare failing external command aborts the
        # script on current versions, and LAST_EXIT_CODE is unreliable there.
        let build = (dx build --platform web --release --package showcase | complete)
        if $build.exit_code != 0 {
            error make { msg: $"`dx build` failed \(exit $($build.exit_code)\); nothing was deployed:\n($build.stderr | str trim)" }
        }
    } else {
        print "[1/5] Build skipped (--skip-build); deploying the existing dist directory."
    }

    if not ($dist | path exists) {
        error make { msg: $"Dist directory not found: ($dist). Aborting before touching ($target)." }
    }
    if ((ls $dist | is-empty)) {
        error make { msg: $"Dist directory is empty: ($dist). Aborting before touching ($target)." }
    }

    let stamp = (date now | format date "%Y%m%d-%H%M%S")
    let staging = $"($target).staging-($stamp)"
    let backup = $"($target).backup-($stamp)"

    print $"[2/5] Staging new bundle in ($staging) \(live target untouched\)..."
    let target_parent = ($target | path dirname)
    run-checked "Preparing the target parent directory" sudo mkdir "-p" $target_parent
    run-checked "Creating the staging directory" sudo mkdir "-p" $staging
    let cp = (sudo cp -rT $dist $staging | complete)
    if $cp.exit_code != 0 {
        sudo rm "-rf" $staging | ignore
        error make { msg: $"Copying the bundle into staging failed \(exit $($cp.exit_code)\): ($cp.stderr | str trim)\nNothing was deployed." }
    }
    # Ownership and permissions are fixed on the staging copy, never on the live tree.
    let chown = (sudo chown "-R" $owner $staging | complete)
    if $chown.exit_code != 0 {
        sudo rm "-rf" $staging | ignore
        error make { msg: $"chown ($owner) on staging failed \(exit $($chown.exit_code)\): ($chown.stderr | str trim)\nNothing was deployed." }
    }
    run-checked "Setting permissions" sudo chmod "-R" 755 $staging

    print "[3/5] Swapping in the new bundle (atomic renames)..."
    let had_target = ($target | path exists)
    if $had_target {
        run-checked "Moving the existing target aside" sudo mv $target $backup
    }
    let swap = (sudo mv $staging $target | complete)
    if $swap.exit_code != 0 {
        if $had_target {
            # Rollback: restore the previous tree so the site is never left empty.
            let restore = (sudo mv $backup $target | complete)
            if $restore.exit_code != 0 {
                error make { msg: $"Swap failed \(exit $($swap.exit_code)\) AND rollback failed \(exit $($restore.exit_code)\); manual recovery needed: previous tree is at ($backup)." }
            }
            error make { msg: $"Swap failed \(exit $($swap.exit_code)\): previous deployment restored at ($target), backup kept at ($backup)." }
        }
        error make { msg: $"Swap failed \(exit $($swap.exit_code)\); staging kept at ($staging) for inspection." }
    }

    print "[4/5] Cleaning up old backups (keeping the 3 most recent)..."
    let parent = ($target | path dirname)
    let base = ($target | path basename)
    let backups = (
        ls $parent
        | where {|e| (($e.name | path basename) | str starts-with $"($base).backup-") }
        | sort-by {|e| $e.name }
    )
    let keep = 3
    if (($backups | length) > $keep) {
        for old in ($backups | first (($backups | length) - $keep)) {
            # `ls` yields full paths in .name on current nu; join defensively.
            let stale = if ($old.name | path exists) { $old.name } else { $parent | path join ($old.name | path basename) }
            sudo rm "-rf" $stale | ignore
        }
    }

    print $"[5/5] Deploy complete. Site updated at ($target) \(owner: ($owner)\)."
}
