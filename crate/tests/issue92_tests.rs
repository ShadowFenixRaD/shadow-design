//! Regression tests for issue #92: hardcoded EN/IT UI strings must stay
//! routed through `Locale`/`use_locale()`.
//!
//! Part 1 builds both locale presets and asserts the new keys introduced by
//! the fix are populated and their templates behave.
//! Part 2 scans the component sources for the previously hardcoded literals
//! so a regression (re-introducing a literal instead of a Locale key) fails
//! the test suite instead of shipping silently.

// The facade `shadow_design::locale` module is cfg-gated behind the default-on
// `a11y` foundation feature (issues #81/#313), so this test only compiles when
// that feature is enabled; keeps zero-feature clippy/test gates clean.
#![cfg(feature = "a11y")]

use shadow_design::locale::Locale;

/// Reads a crate source file relative to the crate manifest directory.
fn src(rel: &str) -> String {
    let path = format!("{}/src/{rel}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {path} for issue #92 guard: {e}"))
}

#[test]
fn locale_presets_populate_issue92_keys() {
    for (name, locale) in [
        ("english", Locale::english()),
        ("italian", Locale::italian()),
    ] {
        let string_keys = [
            "step_of",
            "back",
            "next",
            "previous",
            "finish",
            "menu",
            "carousel_label",
            "previous_slide",
            "next_slide",
            "go_to_slide",
            "download",
            "share",
            "drop_files_title",
            "accepted_formats",
            "back_to_top",
            "presence_online",
            "presence_offline",
            "presence_busy",
            "presence_direct_p2p",
            "delivery_sending",
            "delivery_sent",
            "delivery_delivered",
            "delivery_failed",
            "toggle_suggestions",
            "move_all_right",
            "move_selected_right",
            "move_selected_left",
            "move_all_left",
            "collapse_path",
            "notifications",
        ];
        let values = [
            &locale.step_of,
            &locale.back,
            &locale.next,
            &locale.previous,
            &locale.finish,
            &locale.menu,
            &locale.carousel_label,
            &locale.previous_slide,
            &locale.next_slide,
            &locale.go_to_slide,
            &locale.download,
            &locale.share,
            &locale.drop_files_title,
            &locale.accepted_formats,
            &locale.back_to_top,
            &locale.presence_online,
            &locale.presence_offline,
            &locale.presence_busy,
            &locale.presence_direct_p2p,
            &locale.delivery_sending,
            &locale.delivery_sent,
            &locale.delivery_delivered,
            &locale.delivery_failed,
            &locale.toggle_suggestions,
            &locale.move_all_right,
            &locale.move_selected_right,
            &locale.move_selected_left,
            &locale.move_all_left,
            &locale.collapse_path,
            &locale.notifications,
        ];
        for (key, value) in string_keys.iter().zip(values) {
            assert!(
                !value.trim().is_empty(),
                "Locale::{name}.{key} must not be empty"
            );
        }

        assert_eq!(
            locale.month_names.len(),
            12,
            "Locale::{name}.month_names must hold 12 entries"
        );
        assert!(
            locale.month_names.iter().all(|m| !m.trim().is_empty()),
            "Locale::{name}.month_names entries must not be empty"
        );
        assert_eq!(
            locale.weekday_short.len(),
            7,
            "Locale::{name}.weekday_short must hold 7 entries (Monday first)"
        );
        assert!(
            locale.weekday_short.iter().all(|d| !d.trim().is_empty()),
            "Locale::{name}.weekday_short entries must not be empty"
        );
    }
}

#[test]
fn locale_templates_fill_placeholders() {
    let en = Locale::english();
    let it = Locale::italian();

    let en_step = en.format_step_of(2, 5);
    assert!(
        en_step.contains('2') && en_step.contains('5'),
        "got {en_step}"
    );
    assert!(
        !en_step.contains("{step}") && !en_step.contains("{total}"),
        "placeholders left unfilled: {en_step}"
    );
    let it_step = it.format_step_of(2, 5);
    assert!(
        it_step.contains('2') && it_step.contains('5'),
        "got {it_step}"
    );
    assert_ne!(en_step, it_step, "presets must not share template text");

    let en_slide = en.format_go_to_slide(3);
    assert!(en_slide.contains('3'), "got {en_slide}");
    assert!(
        !en_slide.contains("{slide}"),
        "placeholder left unfilled: {en_slide}"
    );
    let it_slide = it.format_go_to_slide(3);
    assert!(it_slide.contains('3'), "got {it_slide}");
    assert_ne!(en_slide, it_slide, "presets must not share template text");
}

#[test]
fn components_have_no_hardcoded_ui_strings() {
    // (source file, forbidden literal) pairs from the issue #92 audit.
    // Quoted forms are used where the bare word also appears in identifiers
    // (e.g. `IconKind::Download` must keep working, `title: "Download"` must not).
    let banned: &[(&str, &str)] = &[
        // Italian hardcoded labels (issue: chat.rs, avatar.rs, dropzone.rs, affix.rs)
        ("chat.rs", "In invio"),
        ("chat.rs", "Inviato"),
        ("chat.rs", "Consegnato"),
        ("chat.rs", "Invio non riuscito"),
        ("avatar.rs", "Occupato"),
        ("dropzone.rs", "Formati accettati"),
        ("dropzone.rs", "Drop files here"),
        ("affix.rs", "Torna in cima"),
        // English hardcoded strings outside Locale
        ("coachmark.rs", "Step {step}"),
        ("coachmark.rs", "\"Back\""),
        ("coachmark.rs", "\"Finish\""),
        ("coachmark.rs", "\"Next\""),
        ("dropdown.rs", "\"Menu\""),
        ("carousel.rs", "Content carousel"),
        ("carousel.rs", "Previous slide"),
        ("carousel.rs", "Next slide"),
        ("carousel.rs", "Go to slide"),
        ("date_picker.rs", "\"Previous\""),
        ("date_picker.rs", "\"Next\""),
        ("date_picker.rs", "\"Mo\","),
        ("document_card.rs", "\"Download\""),
        ("document_card.rs", "\"Share\""),
        ("attachment_card.rs", "\"Download\""),
        ("attachment_card.rs", "\"Share\""),
        ("select/shared.rs", "Toggle suggestions"),
        ("transfer_list.rs", "Move all right"),
        ("transfer_list.rs", "Move selected right"),
        ("transfer_list.rs", "Move selected left"),
        ("transfer_list.rs", "Move all left"),
        ("breadcrumbs/mod.rs", "Collapse path"),
        // notification.rs duplicated injected titles
        ("notification.rs", "\"Info\","),
        ("notification.rs", "\"Success\","),
        ("notification.rs", "\"Warning\","),
        ("notification.rs", "\"Error\","),
        ("notification.rs", "\"Notifications\""),
    ];

    for (file, literal) in banned {
        let source = src(file);
        assert!(
            !source.contains(literal),
            "regression: {file} contains hardcoded UI string {literal:?}; \
             route it through Locale/use_locale() instead (issue #92)"
        );
    }
}
