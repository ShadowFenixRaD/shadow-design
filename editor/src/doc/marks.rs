//! Inline formatting marks as a hand-rolled bitflag set.
//!
//! Representation decision (report §B1): marks are *structure*, not embedded
//! marker characters. [`Marks`] is a small const-bit set (bold / italic /
//! underline / strike / code / highlight) implemented without the `bitflags`
//! crate — the type is a 20-line newtype over `u8` and keeping the dependency
//! count at zero matters for the wasm build of this crate. The `bitflags`
//! crate exists in `Cargo.lock` only as a transitive dependency, so pulling it
//! in as a direct dependency would still be a new declared dep.

use std::fmt;

/// A set of inline formatting marks (bold, italic, …) stored as a bit set.
///
/// Marks are immutable values: [`Marks::insert`], [`Marks::remove`] and
/// [`Marks::toggle`] return new sets instead of mutating, matching the
/// clone-only mutation model of the whole document tree (report §B1).
#[derive(Copy, Clone, Default, PartialEq, Eq, Hash, Debug)]
pub struct Marks(u8);

impl Marks {
    /// The empty mark set (plain text).
    pub const NONE: Self = Self(0);

    pub const BOLD: Self = Self(1 << 0);
    pub const ITALIC: Self = Self(1 << 1);
    pub const UNDERLINE: Self = Self(1 << 2);
    pub const STRIKE: Self = Self(1 << 3);
    pub const CODE: Self = Self(1 << 4);
    pub const HIGHLIGHT: Self = Self(1 << 5);

    /// Every mark defined by this type (used by tests and future UIs).
    pub const ALL: [Self; 6] = [
        Self::BOLD,
        Self::ITALIC,
        Self::UNDERLINE,
        Self::STRIKE,
        Self::CODE,
        Self::HIGHLIGHT,
    ];

    /// Raw bit representation (escape hatch for future serialization).
    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// Whether the set carries no marks at all.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Whether *all* marks in `other` are present in this set.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// This set plus `other`.
    #[must_use]
    pub const fn insert(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// This set minus `other`.
    #[must_use]
    pub const fn remove(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Add `other` if absent, remove it if present (toolbar toggles).
    #[must_use]
    pub const fn toggle(self, other: Self) -> Self {
        Self(self.0 ^ other.0)
    }

    /// This set with [`Marks::BOLD`] added.
    #[must_use]
    pub const fn with_bold(self) -> Self {
        self.insert(Self::BOLD)
    }

    /// This set with [`Marks::ITALIC`] added.
    #[must_use]
    pub const fn with_italic(self) -> Self {
        self.insert(Self::ITALIC)
    }

    /// This set with [`Marks::UNDERLINE`] added.
    #[must_use]
    pub const fn with_underline(self) -> Self {
        self.insert(Self::UNDERLINE)
    }

    /// This set with [`Marks::STRIKE`] added.
    #[must_use]
    pub const fn with_strike(self) -> Self {
        self.insert(Self::STRIKE)
    }

    /// This set with [`Marks::CODE`] added.
    #[must_use]
    pub const fn with_code(self) -> Self {
        self.insert(Self::CODE)
    }

    /// This set with [`Marks::HIGHLIGHT`] added.
    #[must_use]
    pub const fn with_highlight(self) -> Self {
        self.insert(Self::HIGHLIGHT)
    }

    /// Canonical lowercase name of a single mark (for [`fmt::Display`]).
    fn name(mark: Self) -> &'static str {
        match mark {
            Self::BOLD => "bold",
            Self::ITALIC => "italic",
            Self::UNDERLINE => "underline",
            Self::STRIKE => "strike",
            Self::CODE => "code",
            Self::HIGHLIGHT => "highlight",
            _ => "",
        }
    }
}

impl fmt::Display for Marks {
    /// Renders the present marks as pipe-separated canonical names in
    /// [`Marks::ALL`] order (`"bold|italic"`); the empty set renders as the
    /// empty string. Deterministic regardless of construction order, since
    /// the bit set has a canonical iteration order.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for mark in Self::ALL {
            if self.contains(mark) {
                if !first {
                    f.write_str("|")?;
                }
                first = false;
                f.write_str(Self::name(mark))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Marks;

    #[test]
    fn default_is_empty() {
        assert!(Marks::default().is_empty());
        assert_eq!(Marks::default(), Marks::NONE);
        assert_eq!(Marks::NONE.bits(), 0);
    }

    #[test]
    fn constants_are_distinct_bits() {
        let mut seen = 0u8;
        for mark in Marks::ALL {
            assert_eq!(mark.bits() & seen, 0, "mark bits must not overlap");
            seen |= mark.bits();
        }
        assert_eq!(seen, 0b0011_1111);
    }

    #[test]
    fn insert_remove_toggle_round_trip() {
        let m = Marks::NONE.with_bold().with_italic();
        assert!(m.contains(Marks::BOLD));
        assert!(m.contains(Marks::ITALIC));
        assert!(!m.contains(Marks::CODE));

        let removed = m.remove(Marks::BOLD);
        assert_eq!(removed, Marks::ITALIC);

        let toggled_on = removed.toggle(Marks::BOLD);
        assert_eq!(toggled_on, m);
        let toggled_off = m.toggle(Marks::BOLD);
        assert_eq!(toggled_off, removed);
    }

    #[test]
    fn toggle_is_involution() {
        let m = Marks::NONE.with_strike().with_highlight();
        assert_eq!(m.toggle(Marks::CODE).toggle(Marks::CODE), m);
    }

    #[test]
    fn display_renders_canonical_pipe_list() {
        assert_eq!(Marks::NONE.to_string(), "");
        assert_eq!(Marks::BOLD.to_string(), "bold");
        // Construction order must not matter: canonical ALL order.
        assert_eq!(
            Marks::CODE.with_italic().with_bold().to_string(),
            "bold|italic|code"
        );
        assert_eq!(
            Marks::HIGHLIGHT.with_strike().to_string(),
            "strike|highlight"
        );
    }
}
