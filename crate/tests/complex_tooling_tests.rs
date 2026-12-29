#![cfg(feature = "all")]

use std::cell::RefCell;

use dioxus::prelude::*;
use shadow_design::code_highlight::{tokenize_line, SyntaxTokenKind};
use shadow_design::command_palette::CommandAction;
use shadow_design::date_picker::Date;
use shadow_design::dropzone::FileMetadata;
use shadow_design::resizable::{
    ResizableDirection, ResizableHandle, ResizablePanel, ResizablePanelGroup,
};
use shadow_icons::IconKind;

/// Collect `(name, value)` pairs of text-valued attributes set during a render
/// pass; dynamic rsx attributes (`data-*`, `class`, `style`, ...) are emitted
/// as `SetAttribute` mutations when elements mount or change.
fn rendered_text_attrs(muts: &dioxus::core::Mutations) -> Vec<(&'static str, String)> {
    muts.edits
        .iter()
        .filter_map(|m| match m {
            dioxus::core::Mutation::SetAttribute {
                name,
                value: dioxus::core::AttributeValue::Text(value),
                ..
            } => Some((*name, value.clone())),
            _ => None,
        })
        .collect()
}

/// Number of `click` event listeners registered by a render pass. Proves that
/// interactive elements are actually wired to handlers, not just rendered.
fn click_listener_count(muts: &dioxus::core::Mutations) -> usize {
    muts
        .edits
        .iter()
        .filter(|m| {
            matches!(m, dioxus::core::Mutation::NewEventListener { name, .. } if name == "click")
        })
        .count()
}

thread_local! {
    /// Parameters `(default, min, max)` for the clamping probe panel, set
    /// before each render. (`VirtualDom::new` requires a plain `fn`, so the
    /// parameters cannot be captured by a closure.)
    static PANEL_CLAMP_PARAMS: RefCell<(f64, f64, f64)> = const { RefCell::new((50.0, 10.0, 90.0)) };
    /// Handle to the toggle app's direction signal, captured on first render.
    static CAPTURED_RESIZE_DIR: RefCell<Option<Signal<ResizableDirection>>> =
        const { RefCell::new(None) };
}

fn clamp_probe_panel() -> Element {
    let (default_size, min_size, max_size) = PANEL_CLAMP_PARAMS.with(|p| *p.borrow());
    rsx! {
        ResizablePanel {
            default_size: default_size,
            min_size: min_size,
            max_size: max_size,
            "Panel"
        }
    }
}

fn resizable_toggle_app() -> Element {
    let mut dir = use_signal(|| ResizableDirection::Horizontal);
    CAPTURED_RESIZE_DIR.with(|cell| *cell.borrow_mut() = Some(dir));
    rsx! {
        button {
            onclick: move |_| dir.set(ResizableDirection::Vertical),
            "Toggle"
        }
        ResizablePanelGroup {
            direction: dir(),
            ResizablePanel { "P1" }
            ResizableHandle {}
            ResizablePanel { "P2" }
        }
    }
}

#[test]
fn test_date_leap_year_calculation() {
    assert!(Date::is_leap_year(2024));
    assert!(Date::is_leap_year(2000));
    assert!(!Date::is_leap_year(2026));
    assert!(!Date::is_leap_year(1900));
    assert!(!Date::is_leap_year(2023));
}

#[test]
fn test_date_days_in_month() {
    assert_eq!(Date::days_in_month(2026, 1), 31);
    assert_eq!(Date::days_in_month(2026, 2), 28);
    assert_eq!(Date::days_in_month(2024, 2), 29);
    assert_eq!(Date::days_in_month(2026, 4), 30);
    assert_eq!(Date::days_in_month(2026, 12), 31);
}

#[test]
fn test_date_day_of_week() {
    // 2026-10-22 è un Giovedì (0=Lun, 1=Mar, 2=Mer, 3=Gio, 4=Ven, 5=Sab, 6=Dom)
    let d = Date::new(2026, 10, 22);
    assert_eq!(d.day_of_week(), 3);

    // 2026-10-19 è Lunedì (0)
    let d_mon = Date::new(2026, 10, 19);
    assert_eq!(d_mon.day_of_week(), 0);

    // 2026-10-25 è Domenica (6)
    let d_sun = Date::new(2026, 10, 25);
    assert_eq!(d_sun.day_of_week(), 6);
}

#[test]
fn test_date_formatting_and_parsing() {
    let d = Date::new(2026, 5, 8);
    assert_eq!(d.format_iso(), "2026-05-08");
    assert_eq!(d.format_it(), "08/05/2026");

    let parsed = Date::parse_iso("2026-05-08");
    assert_eq!(parsed, Some(d));

    assert_eq!(Date::parse_iso("invalid-date"), None);
    assert_eq!(Date::parse_iso("2026-13-01"), None);
}

#[test]
fn test_date_prev_and_next_month_transitions() {
    let jan = Date::new(2026, 1, 15);
    let prev = jan.prev_month();
    assert_eq!(prev.year, 2025);
    assert_eq!(prev.month, 12);

    let dec = Date::new(2025, 12, 10);
    let next = dec.next_month();
    assert_eq!(next.year, 2026);
    assert_eq!(next.month, 1);

    // Month-length edges: transitions starting from the longest valid day of a
    // month (29/30/31) must land on the first of the target month, so no
    // implementation can carry an overflowing day into a shorter month
    // (e.g. an invalid "February 31").
    // 31 -> February, non-leap year.
    let feb = Date::new(2026, 1, 31).next_month();
    assert_eq!((feb.year, feb.month, feb.day), (2026, 2, 1));
    // 31 -> February, leap year.
    let feb_leap = Date::new(2024, 1, 31).next_month();
    assert_eq!((feb_leap.year, feb_leap.month, feb_leap.day), (2024, 2, 1));
    // 31 -> 30 (March -> April, October -> November).
    let apr = Date::new(2026, 3, 31).next_month();
    assert_eq!((apr.year, apr.month, apr.day), (2026, 4, 1));
    let nov = Date::new(2026, 10, 31).next_month();
    assert_eq!((nov.year, nov.month, nov.day), (2026, 11, 1));
    // Same edges in the previous-month direction (July -> June, May -> April).
    let jun_prev = Date::new(2026, 7, 31).prev_month();
    assert_eq!((jun_prev.year, jun_prev.month, jun_prev.day), (2026, 6, 1));
    let apr_prev = Date::new(2026, 5, 31).prev_month();
    assert_eq!((apr_prev.year, apr_prev.month, apr_prev.day), (2026, 4, 1));
    // 31 -> February backwards (non-leap and leap year).
    let feb_prev = Date::new(2026, 3, 31).prev_month();
    assert_eq!((feb_prev.year, feb_prev.month, feb_prev.day), (2026, 2, 1));
    let feb_prev_leap = Date::new(2024, 3, 31).prev_month();
    assert_eq!(
        (feb_prev_leap.year, feb_prev_leap.month, feb_prev_leap.day),
        (2024, 2, 1)
    );
    // Year wrap from January.
    let dec_prev = Date::new(2026, 1, 31).prev_month();
    assert_eq!((dec_prev.year, dec_prev.month, dec_prev.day), (2025, 12, 1));

    // Systematic invariant over every month of a leap and a non-leap year:
    // both transitions produce a valid date of the neighbouring month, always
    // landing on day 1 (a day-preserving implementation would fail this).
    for year in [2024, 2026] {
        for month in 1..=12 {
            let d = Date::new(year, month, 31); // clamped to the month length
            assert!(d.day <= Date::days_in_month(year, month));
            for t in [d.next_month(), d.prev_month()] {
                assert!(
                    t.day <= Date::days_in_month(t.year, t.month),
                    "invalid transition date {t:?} from {d:?}"
                );
                assert_eq!(t.day, 1, "transition must land on the first of the month");
            }
        }
    }
}

#[test]
fn test_command_action_builder() {
    let action = CommandAction::new("settings", "Impostazioni di Sistema")
        .with_description("Configura parametri utente e workspace")
        .with_category("Sistema")
        .with_shortcut("Ctrl+,")
        .with_icon(IconKind::Settings)
        .with_keywords(["opzioni", "preferenze"]);

    assert_eq!(action.id, "settings");
    assert_eq!(action.title, "Impostazioni di Sistema");
    assert_eq!(
        action.description.as_deref(),
        Some("Configura parametri utente e workspace")
    );
    assert_eq!(action.category.as_deref(), Some("Sistema"));
    assert_eq!(action.shortcut.as_deref(), Some("Ctrl+,"));
    assert_eq!(action.icon, Some(IconKind::Settings));
    assert_eq!(action.keywords.len(), 2);
}

#[test]
fn test_file_metadata_format_size() {
    let f1 = FileMetadata {
        name: "small.txt".to_string(),
        size_bytes: 512,
        mime_type: Some("text/plain".to_string()),
    };
    assert_eq!(f1.format_size(), "512 B");

    let f2 = FileMetadata {
        name: "image.png".to_string(),
        size_bytes: 1024 * 350,
        mime_type: Some("image/png".to_string()),
    };
    assert_eq!(f2.format_size(), "350.0 KB");

    let f3 = FileMetadata {
        name: "video.mp4".to_string(),
        size_bytes: 1024 * 1024 * 15,
        mime_type: Some("video/mp4".to_string()),
    };
    assert_eq!(f3.format_size(), "15.0 MB");
}

#[test]
fn test_code_highlight_tokenizer() {
    let tokens = tokenize_line("pub fn test_run() -> bool {", "rust");
    assert!(!tokens.is_empty());
    assert_eq!(tokens[0].kind, SyntaxTokenKind::Keyword);
    assert_eq!(tokens[0].text, "pub");

    let comment_tokens = tokenize_line("// Questo è un commento", "rust");
    assert_eq!(comment_tokens.len(), 1);
    assert_eq!(comment_tokens[0].kind, SyntaxTokenKind::Comment);
}

#[test]
fn test_resizable_direction_default() {
    assert_eq!(
        ResizableDirection::default(),
        ResizableDirection::Horizontal
    );
    assert_ne!(ResizableDirection::Horizontal, ResizableDirection::Vertical);
}

#[test]
fn test_resizable_panel_clamping() {
    // Probe the real `ResizablePanel` clamping through its rendered output:
    // the clamped size is published as `data-default-size` and mirrored in the
    // panel's inline style. (The private `clamp_panel_size` helper is exercised
    // indirectly through the component's observable rendering.)
    let render_panel = |default_size: f64, min_size: f64, max_size: f64, attr: &str| -> String {
        PANEL_CLAMP_PARAMS.with(|p| *p.borrow_mut() = (default_size, min_size, max_size));
        let mut dom = VirtualDom::new(clamp_probe_panel);
        let muts = dom.rebuild_to_vec();
        rendered_text_attrs(&muts)
            .into_iter()
            .find(|(name, _)| *name == attr)
            .map(|(_, value)| value)
            .unwrap_or_else(|| panic!("attribute {attr:?} not rendered"))
    };

    // Below min: clamped up to the minimum.
    assert_eq!(render_panel(10.0, 20.0, 70.0, "data-default-size"), "20.00");
    // Above max: clamped down to the maximum.
    assert_eq!(render_panel(85.0, 20.0, 70.0, "data-default-size"), "70.00");
    // In range and exactly at the bounds: unchanged.
    assert_eq!(render_panel(45.0, 20.0, 70.0, "data-default-size"), "45.00");
    assert_eq!(render_panel(20.0, 20.0, 70.0, "data-default-size"), "20.00");
    assert_eq!(render_panel(70.0, 20.0, 70.0, "data-default-size"), "70.00");
    // Swapped bounds are normalized: min > max behaves as the sorted interval.
    assert_eq!(render_panel(45.0, 70.0, 20.0, "data-default-size"), "45.00");
    assert_eq!(render_panel(10.0, 70.0, 20.0, "data-default-size"), "20.00");

    // The raw bounds are exposed unclamped for the resize script.
    assert_eq!(render_panel(10.0, 20.0, 70.0, "data-min-size"), "20");
    assert_eq!(render_panel(10.0, 20.0, 70.0, "data-max-size"), "70");

    // The clamped value also drives the inline style percentage.
    let style = render_panel(10.0, 20.0, 70.0, "style");
    assert!(
        style.starts_with("flex: 0 1 20.00%;"),
        "unexpected style for clamped panel: {style:?}"
    );
}

#[test]
fn test_resizable_component_render() {
    use dioxus::prelude::*;
    use shadow_design::resizable::{ResizableHandle, ResizablePanel, ResizablePanelGroup};
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ResizablePanelGroup {
                ResizablePanel { "Panel 1" }
                ResizableHandle {}
                ResizablePanel { "Panel 2" }
            }
        }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_resizable_rerender_on_click() {
    let mut dom = VirtualDom::new(resizable_toggle_app);
    let initial = dom.rebuild_to_vec();

    // The toggle button is actually wired to a click handler.
    assert_eq!(click_listener_count(&initial), 1);

    // The initial render lays the group out horizontally.
    let attrs = rendered_text_attrs(&initial);
    assert!(
        attrs
            .iter()
            .any(|(name, value)| *name == "data-direction" && value == "true"),
        "initial data-direction not rendered; attrs: {attrs:?}"
    );
    assert!(
        attrs
            .iter()
            .any(|(name, value)| *name == "class"
                && value.contains("sd-resizable-group--horizontal")),
        "initial horizontal class not rendered; attrs: {attrs:?}"
    );

    // Simulate the click. The headless test runtime cannot synthesize real
    // platform mouse events, so instead of a mere comment we drive the exact
    // state change the button handler performs (`dir.set(Vertical)`) through
    // the captured signal, then assert the group actually re-renders.
    let mut dir = CAPTURED_RESIZE_DIR.with(|cell| cell.borrow().expect("root scope rendered"));
    dir.set(ResizableDirection::Vertical);
    let rerender = dom.render_immediate_to_vec();

    let attrs = rendered_text_attrs(&rerender);
    assert!(
        attrs
            .iter()
            .any(|(name, value)| *name == "data-direction" && value == "false"),
        "data-direction did not update after click; attrs: {attrs:?}"
    );
    assert!(
        attrs.iter().any(
            |(name, value)| *name == "class" && value.contains("sd-resizable-group--vertical")
        ),
        "group class did not update to vertical after click; attrs: {attrs:?}"
    );
}

#[test]
fn test_calendar_view_mode_defaults() {
    use shadow_design::date_picker::CalendarViewMode;
    assert_eq!(CalendarViewMode::default(), CalendarViewMode::Day);
    assert_ne!(CalendarViewMode::Month, CalendarViewMode::Year);
}
