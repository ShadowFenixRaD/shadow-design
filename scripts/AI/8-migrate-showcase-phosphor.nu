# Description: Migrate showcase IconKind usages to crate::phosphor::phosphor(...)
# Usage: nu scripts/AI/8-migrate-showcase-phosphor.nu
# Reused modules: none

def main [] {
    let files = (glob "showcase/src/**/*.rs" | where {|f| not ($f ends-with "phosphor.rs") and not ($f ends-with "pages/icon.rs") })
    mut changed = 0
    for file in $files {
        let content = (open --raw $file)
        let updated = ($content
            | str replace --all --regex 'SvgIcon::Kind\(IconKind::([A-Za-z0-9_]+)\)' 'crate::phosphor::phosphor(IconKind::$1)'
            | str replace --all --regex 'Icon \{\s*kind:\s*IconKind::([A-Za-z0-9_]+)' 'RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::$1)'
        )
        if $updated != $content {
            $updated | save --force $file
            $changed = $changed + 1
        }
    }
    print $"Updated ($changed) files."
}
