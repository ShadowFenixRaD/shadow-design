//! Pure context-menu action model for node-targeted context menus
//! (issue #204).
//!
//! The graph stack provides the *mechanism*; consumers express their own
//! semantics. Entries are generic (id, label, disabled flag) and nothing
//! here interprets them: whether an entry means "delete", "duplicate", or
//! anything else is entirely up to the consumer. Every piece is optional
//! and a consumer that never touches this module sees unchanged behavior.
//!
//! Three pieces of pure logic live here, all headless and unit tested:
//!
//! * [`resolve_menu`] turns consumer-supplied entries into an openable
//!   menu and returns `None` for an empty entry list, so an empty menu
//!   never opens.
//! * [`MenuNav`] is the keyboard focus state machine over the entries: it
//!   opens on the first enabled entry, arrow navigation skips disabled
//!   entries and wraps, and activation only targets enabled entries.
//! * [`place_menu`] clamps a menu anchor so the menu stays inside the
//!   visible viewport.
//!
//! DOM rendering is intentionally not part of this crate: the rendering
//! layers (shadow-design's context menu component, driven programmatically
//! via its handle) consume these types as plain data, following the same
//! projection pattern as [`crate::canvas_bridge`].

/// One consumer-supplied action entry of a context menu.
///
/// The library never interprets an entry's meaning; `id` and `label` are
/// consumer-owned strings.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MenuEntry {
    /// Stable consumer identifier, echoed back when the entry activates.
    pub id: String,
    /// User-visible label.
    pub label: String,
    /// Disabled entries stay visible but cannot take focus and cannot be
    /// activated.
    pub disabled: bool,
}

impl MenuEntry {
    /// Convenience constructor for an enabled entry.
    #[must_use]
    pub fn new(id: &str, label: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            disabled: false,
        }
    }

    /// Convenience constructor for a disabled entry.
    #[must_use]
    pub fn disabled(id: &str, label: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            disabled: true,
        }
    }

    /// `true` when the entry can take keyboard focus and be activated.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        !self.disabled
    }
}

/// Resolves consumer-supplied entries into an openable menu.
///
/// Returns `None` when `entries` is empty: an empty menu does not open
/// (issue #204 acceptance criterion). Callers should still decide whether
/// *something* may open; this only enforces the empty-list rule.
#[must_use]
pub fn resolve_menu(entries: &[MenuEntry]) -> Option<&[MenuEntry]> {
    if entries.is_empty() {
        None
    } else {
        Some(entries)
    }
}

/// Keyboard navigation state over a resolved menu's entries.
///
/// The invariant is that the menu is always non-empty after
/// [`MenuNav::open`] and `focus` is always a valid index into `entries`.
/// Disabled entries are skipped by navigation and can never be activated,
/// but they remain in the list so consumers can render them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuNav {
    entries: Vec<MenuEntry>,
    focus: usize,
}

impl MenuNav {
    /// Opens a menu from consumer entries.
    ///
    /// Returns `None` when the entry list is empty (an empty menu does not
    /// open). Otherwise focuses the first enabled entry; if every entry is
    /// disabled, entry `0` is focused so `focus` stays valid, and
    /// [`MenuNav::activate`] keeps returning `None` until an enabled entry
    /// is focused.
    #[must_use]
    pub fn open(entries: &[MenuEntry]) -> Option<MenuNav> {
        resolve_menu(entries)?;
        let focus = entries.iter().position(|e| e.is_enabled()).unwrap_or(0);
        Some(MenuNav {
            entries: entries.to_vec(),
            focus,
        })
    }

    /// All entries of the open menu, in the consumer's original order.
    #[must_use]
    pub fn entries(&self) -> &[MenuEntry] {
        &self.entries
    }

    /// Index of the focused entry; always valid while the menu is open.
    #[must_use]
    pub fn focused_index(&self) -> usize {
        self.focus
    }

    /// The focused entry, enabled or disabled.
    #[must_use]
    pub fn focused(&self) -> Option<&MenuEntry> {
        self.entries.get(self.focus)
    }

    /// The focused entry when it is enabled; `None` otherwise. Activation
    /// must go through this method so disabled entries never fire.
    #[must_use]
    pub fn activate(&self) -> Option<&MenuEntry> {
        self.focused().filter(|e| e.is_enabled())
    }

    /// Moves focus to the next enabled entry, wrapping around.
    pub fn focus_next(&mut self) {
        self.move_focus(1);
    }

    /// Moves focus to the previous enabled entry, wrapping around.
    pub fn focus_prev(&mut self) {
        self.move_focus(-1);
    }

    /// Moves focus `dir` steps, skipping disabled entries and wrapping.
    /// Always lands on an enabled entry when one exists.
    fn move_focus(&mut self, dir: i32) {
        let len = self.entries.len();
        if len == 0 {
            return;
        }
        // Start at step 1: step 0 would be the current entry, and moving
        // focus must always land on a *different* entry when one exists.
        for step in 1..len {
            let next = (self.focus as i32 + dir * step as i32).rem_euclid(len as i32) as usize;
            if self.entries[next].is_enabled() {
                self.focus = next;
                return;
            }
        }
        // Every entry is disabled: keep the current focus.
    }
}

/// Clamps a menu's top-left `anchor` so a menu of `menu_size` stays fully
/// inside a viewport of `viewport_size`.
///
/// Anchors below the viewport origin clamp to `0`; anchors beyond the far
/// edge pull the menu back so its bottom-right corner stays visible. When
/// the menu is larger than the viewport in one axis, that axis clamps to
/// the origin. Pure placement mechanism: callers choose the anchor (for
/// example the right-click point) and the viewport size.
#[must_use]
pub fn place_menu(
    anchor: (f64, f64),
    menu_size: (f64, f64),
    viewport_size: (f64, f64),
) -> (f64, f64) {
    let max_x = (viewport_size.0 - menu_size.0).max(0.0);
    let max_y = (viewport_size.1 - menu_size.1).max(0.0);
    (
        anchor.0.clamp(0.0, max_x),
        anchor.1.clamp(0.0, max_y),
    )
}

#[cfg(test)]
mod tests {
    use super::{place_menu, resolve_menu, MenuEntry, MenuNav};

    fn entries() -> Vec<MenuEntry> {
        vec![
            MenuEntry::new("inspect", "Inspect"),
            MenuEntry::new("duplicate", "Duplicate"),
            MenuEntry::new("delete", "Delete"),
        ]
    }

    #[test]
    fn empty_entry_list_does_not_resolve() {
        assert!(resolve_menu(&[]).is_none());
        assert!(MenuNav::open(&[]).is_none());
    }

    #[test]
    fn non_empty_entry_list_resolves_to_same_slice() {
        let list = entries();
        let resolved = resolve_menu(&list).expect("non-empty resolves");
        assert_eq!(resolved, list.as_slice());
    }

    #[test]
    fn open_keeps_consumer_order_and_focuses_first() {
        let nav = MenuNav::open(&entries()).expect("opens");
        assert_eq!(nav.entries(), entries().as_slice());
        assert_eq!(nav.focused_index(), 0);
        assert_eq!(nav.focused().map(|e| e.id.as_str()), Some("inspect"));
    }

    #[test]
    fn open_skips_leading_disabled_entries() {
        let list = vec![
            MenuEntry::disabled("a", "A"),
            MenuEntry::new("b", "B"),
            MenuEntry::new("c", "C"),
        ];
        let nav = MenuNav::open(&list).expect("opens");
        assert_eq!(nav.focused().map(|e| e.id.as_str()), Some("b"));
    }

    #[test]
    fn all_disabled_menu_still_opens_without_activatable_focus() {
        let list = vec![MenuEntry::disabled("a", "A"), MenuEntry::disabled("b", "B")];
        let mut nav = MenuNav::open(&list).expect("non-empty menu opens");
        assert_eq!(nav.focused_index(), 0);
        assert!(nav.activate().is_none());
        // Navigation keeps focus put when nothing is enabled.
        nav.focus_next();
        assert_eq!(nav.focused_index(), 0);
    }

    #[test]
    fn focus_next_skips_disabled_and_wraps() {
        let list = vec![
            MenuEntry::new("a", "A"),
            MenuEntry::disabled("b", "B"),
            MenuEntry::new("c", "C"),
        ];
        let mut nav = MenuNav::open(&list).expect("opens");
        nav.focus_next();
        assert_eq!(nav.focused().map(|e| e.id.as_str()), Some("c"));
        nav.focus_next();
        // Wraps to the first enabled entry.
        assert_eq!(nav.focused().map(|e| e.id.as_str()), Some("a"));
    }

    #[test]
    fn focus_prev_skips_disabled_and_wraps() {
        let list = vec![
            MenuEntry::new("a", "A"),
            MenuEntry::new("b", "B"),
            MenuEntry::disabled("c", "C"),
        ];
        let mut nav = MenuNav::open(&list).expect("opens");
        nav.focus_prev();
        // Wraps backwards past the disabled entry to the last enabled one.
        assert_eq!(nav.focused().map(|e| e.id.as_str()), Some("b"));
        nav.focus_prev();
        assert_eq!(nav.focused().map(|e| e.id.as_str()), Some("a"));
    }

    #[test]
    fn activate_only_returns_enabled_entries() {
        let list = vec![
            MenuEntry::disabled("a", "A"),
            MenuEntry::new("b", "B"),
        ];
        let mut nav = MenuNav::open(&list).expect("opens");
        assert_eq!(nav.activate().map(|e| e.id.as_str()), Some("b"));
        // Force focus onto the disabled entry (e.g. a consumer restoring
        // focus state): activation must refuse.
        nav = MenuNav {
            entries: nav.entries().to_vec(),
            focus: 0,
        };
        assert!(nav.activate().is_none());
    }

    #[test]
    fn place_menu_pulls_oversized_anchors_back() {
        // 200x120 menu in an 800x600 viewport: anchors near the far edge
        // pull back so the menu stays fully visible.
        assert_eq!(
            place_menu((750.0, 550.0), (200.0, 120.0), (800.0, 600.0)),
            (600.0, 480.0)
        );
    }

    #[test]
    fn place_menu_leaves_in_bounds_anchors_untouched() {
        assert_eq!(
            place_menu((120.0, 80.0), (200.0, 120.0), (800.0, 600.0)),
            (120.0, 80.0)
        );
    }

    #[test]
    fn place_menu_clamps_negative_anchors_to_origin() {
        assert_eq!(
            place_menu((-40.0, -10.0), (200.0, 120.0), (800.0, 600.0)),
            (0.0, 0.0)
        );
    }

    #[test]
    fn place_menu_with_oversized_menu_clamps_to_origin() {
        // Menu larger than the viewport on both axes: clamps to (0, 0).
        assert_eq!(
            place_menu((500.0, 500.0), (900.0, 700.0), (800.0, 600.0)),
            (0.0, 0.0)
        );
    }
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::MenuEntry;

    #[test]
    fn menu_entry_round_trips_through_json() {
        let entry = MenuEntry::disabled("delete", "Delete");
        let json = serde_json::to_string(&entry).expect("serialize");
        let back: MenuEntry = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(entry, back);
    }
}