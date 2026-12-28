//! Position mapping layer: `StepMap` / `Mapping` / `MapResult`
//! (issue #165, Fase 2b).
//!
//! A pure-Rust port of `prosemirror-transform`'s `map.ts` (see report §B2 of
//! the overhaul analysis): every edit that changes document content produces
//! a [`StepMap`] of changed ranges, and a [`Mapping`] chains those maps so
//! selection/cursor positions can be carried from the pre-edit document to
//! the post-edit one — with ProseMirror-exact semantics for association
//! bias (`assoc`) and deletion flags (needed by selection mapping and by
//! the Fase 5 undo work, #169).
//!
//! # Chosen Step abstraction (seam for Fase 4, #168)
//!
//! The mapping layer is generic over *position deltas*: a `StepMap` is a
//! list of `[start, old_size, new_size]` triples over `usize` positions.
//! This is exactly the shape a `ReplaceStep` produces, so when transactions
//! and concrete `Step`s land in #168, each `Step` only needs to expose its
//! change as `StepMap` (e.g. a `fn step_map(&self) -> StepMap` method);
//! `Mapping::append_map` consumes it unchanged. No `Step` trait exists yet —
//! adding one later is non-breaking for this module.
//!
//! # Position basis
//!
//! Positions are plain `usize` indices into the document's plain-text
//! projection ([`Doc::text`](crate::doc::Doc::text), byte offsets), the
//! offset basis defined by the #164 doc model
//! ([`Doc::block_text_offsets`](crate::doc::Doc::block_text_offsets)).
//! Nothing in this module depends on the doc tree itself, so it stays testable
//! and reusable over any `usize` position space.
//!
//! # Port notes vs `map.ts`
//!
//! - `MapResult.recover` (a packed `index + offset * 2^16` number in the JS
//!   original) is a plain `Option<(range_index, offset)>` tuple here — Rust
//!   has no reason to pack two `usize` into one float.
//! - `Mappable` is expressed as inherent methods (`map` / `map_result`);
//!   `assoc` is `i32` (`1` after / `-1` before) instead of a defaulted JS
//!   argument, exposed via `map_assoc` / `map_result_assoc`.
//! - Deferred from `map.ts` (unused by selection mapping or undo): `touches`
//!   (decoration bookkeeping), `Mapping::slice`/`from`-`to` sub-ranges
//!   (rebasing), and the shared-array `ownData` optimization. Each can be
//!   added later without breaking this API.

/// Deletion-info bit: the token *before* the position was deleted.
const DEL_BEFORE: u8 = 1;
/// Deletion-info bit: the token *after* the position was deleted.
const DEL_AFTER: u8 = 2;
/// Deletion-info bit: deletions cover both sides of the position.
const DEL_ACROSS: u8 = 4;
/// Deletion-info bit: the token on the queried (`assoc`) side was deleted.
const DEL_SIDE: u8 = 8;

/// Association side: the position sticks to the content *after* it (moves
/// forward when content is inserted at the mapped position). Port of
/// ProseMirror's default `assoc = 1`.
pub const ASSOC_AFTER: i32 = 1;
/// Association side: the position sticks to the content *before* it (moves
/// backward when content is inserted at the mapped position).
pub const ASSOC_BEFORE: i32 = -1;

/// A mapped position with extra information about deletions.
///
/// Port of `map.ts`'s `MapResult` class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapResult {
    /// The mapped version of the position.
    pos: usize,
    /// Bit flags from the `DEL_*` constants above.
    del_info: u8,
    /// `(range_index, offset_in_old_range)` recovery pair for mirror-based
    /// mapping through inverted steps (see [`Mapping`]).
    recover: Option<(usize, usize)>,
}

impl MapResult {
    /// The mapped position.
    #[must_use]
    pub fn pos(&self) -> usize {
        self.pos
    }

    /// Whether the position was deleted — that is, whether the mapped step
    /// removed the token on the queried (`assoc`) side from the document.
    #[must_use]
    pub fn deleted(&self) -> bool {
        self.del_info & DEL_SIDE > 0
    }

    /// Whether the token *before* the mapped position was deleted.
    #[must_use]
    pub fn deleted_before(&self) -> bool {
        self.del_info & (DEL_BEFORE | DEL_ACROSS) > 0
    }

    /// Whether the token *after* the mapped position was deleted.
    #[must_use]
    pub fn deleted_after(&self) -> bool {
        self.del_info & (DEL_AFTER | DEL_ACROSS) > 0
    }

    /// Whether any mapped step deletes *across* the position (both the token
    /// before and the token after it).
    #[must_use]
    pub fn deleted_across(&self) -> bool {
        self.del_info & DEL_ACROSS > 0
    }
}

/// A map describing the deletions and insertions made by one edit, used to
/// find the correspondence between positions in the pre-edit document and
/// the same positions in the post-edit document.
///
/// Port of `map.ts`'s `StepMap` class. The modifications are stored as
/// triples `[start, old_size, new_size]`: the range `[start, start +
/// old_size)` in the old document is replaced by `new_size` units of new
/// content starting at the mapped `start`. The `inverted` flag swaps which
/// side of each triple is "old" and which is "new", so [`StepMap::invert`]
/// is a cheap flag flip.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct StepMap {
    /// The changed ranges as `[start, old_size, new_size]` triples.
    ranges: Vec<[usize; 3]>,
    /// When set, the map maps positions from the *post*-edit side back to
    /// the *pre*-edit side (see [`StepMap::invert`]).
    inverted: bool,
}

impl StepMap {
    /// Create a position map from `[start, old_size, new_size]` triples.
    #[must_use]
    pub fn new(ranges: Vec<[usize; 3]>) -> Self {
        Self {
            ranges,
            inverted: false,
        }
    }

    /// A map that inserts `size` units of content at `pos`.
    #[must_use]
    pub fn insert(pos: usize, size: usize) -> Self {
        Self::new(vec![[pos, 0, size]])
    }

    /// A map that deletes `size` units of content starting at `pos`.
    #[must_use]
    pub fn delete(pos: usize, size: usize) -> Self {
        Self::new(vec![[pos, size, 0]])
    }

    /// A map that replaces `[start, start + old_size)` with `new_size` units
    /// of new content. This is the shape a `ReplaceStep` (Fase 4, #168)
    /// will produce.
    #[must_use]
    pub fn replace(start: usize, old_size: usize, new_size: usize) -> Self {
        Self::new(vec![[start, old_size, new_size]])
    }

    /// A map that contains no changed ranges (maps every position to itself).
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Whether this map contains no changed ranges.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    /// The `[start, old_size, new_size]` triples this map was built from.
    #[must_use]
    pub fn ranges(&self) -> &[[usize; 3]] {
        &self.ranges
    }

    /// Create an inverted version of this map, usable to map positions from
    /// the post-edit document back to the pre-edit document.
    #[must_use]
    pub fn invert(&self) -> Self {
        Self {
            ranges: self.ranges.clone(),
            inverted: !self.inverted,
        }
    }

    /// Map a position through this map (assoc [`ASSOC_AFTER`]).
    #[must_use]
    pub fn map(&self, pos: usize) -> usize {
        self.map_assoc(pos, ASSOC_AFTER)
    }

    /// Map a position through this map with an explicit association side
    /// (port of `map(pos, assoc)`).
    #[must_use]
    pub fn map_assoc(&self, pos: usize, assoc: i32) -> usize {
        self.map_inner(pos, assoc, true).pos
    }

    /// Map a position and return the full [`MapResult`] (assoc
    /// [`ASSOC_AFTER`]).
    #[must_use]
    pub fn map_result(&self, pos: usize) -> MapResult {
        self.map_result_assoc(pos, ASSOC_AFTER)
    }

    /// Map a position and return the full [`MapResult`] with an explicit
    /// association side (port of `mapResult(pos, assoc)`).
    #[must_use]
    pub fn map_result_assoc(&self, pos: usize, assoc: i32) -> MapResult {
        self.map_inner(pos, assoc, false)
    }

    /// Call `f` on each changed range as
    /// `(old_start, old_end, new_start, new_end)`.
    pub fn for_each(&self, mut f: impl FnMut(usize, usize, usize, usize)) {
        let (old_index, new_index) = if self.inverted { (2, 1) } else { (1, 2) };
        let mut diff: i64 = 0;
        for range in &self.ranges {
            let start = range[0] as i64 - i64::from(self.inverted) * diff;
            let old_size = range[old_index];
            let new_size = range[new_index];
            let new_start = range[0] as i64 + i64::from(!self.inverted) * diff;
            f(
                start as usize,
                start as usize + old_size,
                new_start as usize,
                new_start as usize + new_size,
            );
            diff += new_size as i64 - old_size as i64;
        }
    }

    /// Port of `map.ts`'s `_map`. `simple` skips the deletion/recovery
    /// bookkeeping (fast path for plain position mapping).
    #[must_use]
    fn map_inner(&self, pos: usize, assoc: i32, simple: bool) -> MapResult {
        let (old_index, new_index) = if self.inverted { (2, 1) } else { (1, 2) };
        let mut diff: i64 = 0;
        for (i, range) in self.ranges.iter().enumerate() {
            let start_i = range[0] as i64 - if self.inverted { diff } else { 0 };
            debug_assert!(
                start_i >= 0,
                "inconsistent StepMap: inverted ranges went below position 0"
            );
            let start = start_i as usize;
            if start > pos {
                break;
            }
            let old_size = range[old_index];
            let new_size = range[new_index];
            let end = start + old_size;
            if pos <= end {
                let side = if old_size == 0 {
                    assoc
                } else if pos == start {
                    -1
                } else if pos == end {
                    1
                } else {
                    assoc
                };
                // PM `map.ts` `_map`: `start + diff + (side < 0 ? 0 : newSize)`,
                // where PM's `start` is `ranges[i] - (inverted ? diff : 0)` —
                // exactly `start_i` here. The `+ diff` converts the queried-
                // space range start to the result-space range start; dropping
                // it corrupts every range after a size-changing one (#165
                // review E1).
                let result = (start_i + diff) as usize + if side < 0 { 0 } else { new_size };
                if simple {
                    return MapResult {
                        pos: result,
                        del_info: 0,
                        recover: None,
                    };
                }
                let recover = if pos == if assoc < 0 { start } else { end } {
                    None
                } else {
                    Some((i / 3, pos - start))
                };
                let mut del = if pos == start {
                    DEL_AFTER
                } else if pos == end {
                    DEL_BEFORE
                } else {
                    DEL_ACROSS
                };
                if if assoc < 0 { pos != start } else { pos != end } {
                    del |= DEL_SIDE;
                }
                return MapResult {
                    pos: result,
                    del_info: del,
                    recover,
                };
            }
            diff += new_size as i64 - old_size as i64;
        }
        let mapped = pos as i64 + diff;
        debug_assert!(
            mapped >= 0,
            "inconsistent StepMap: mapped position went below 0"
        );
        MapResult {
            pos: mapped as usize,
            del_info: 0,
            recover: None,
        }
    }

    /// Port of `map.ts`'s `recover`: turn a `(range_index, offset)` pair
    /// into the position the pair recovers to in this map's *old* space.
    #[must_use]
    fn recover(&self, value: (usize, usize)) -> usize {
        let (index, offset) = value;
        let mut diff: i64 = 0;
        if !self.inverted {
            for range in self.ranges.iter().take(index) {
                diff += range[2] as i64 - range[1] as i64;
            }
        }
        let pos = self.ranges[index][0] as i64 + diff + offset as i64;
        debug_assert!(pos >= 0, "recovery produced a negative position");
        pos as usize
    }
}

/// A pipeline of zero or more [`StepMap`]s: map positions through a whole
/// sequence of edits at once.
///
/// Port of `map.ts`'s `Mapping` class, including the mirror provisions for
/// losslessly mapping through step sequences where a later step inverts an
/// earlier one (rebasing for collaboration/history). Fase 4 (#168) will
/// build a `Transaction`'s mapping by appending each step's `StepMap`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Mapping {
    /// The step maps, in application order.
    maps: Vec<StepMap>,
    /// Mirror pairs `[a, b]`: mapping position through `a` can be recovered
    /// losslessly by jumping to `b` (and vice versa).
    mirror: Vec<usize>,
}

impl Mapping {
    /// An empty mapping (maps every position to itself).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A mapping over the given step maps, in order.
    #[must_use]
    pub fn from_maps(maps: Vec<StepMap>) -> Self {
        Self {
            maps,
            mirror: Vec::new(),
        }
    }

    /// The step maps in this mapping.
    #[must_use]
    pub fn maps(&self) -> &[StepMap] {
        &self.maps
    }

    /// Add a step map to the end of this mapping. If `mirror` is given, it
    /// should be the index of the step map that is the mirror image of this
    /// one.
    pub fn append_map(&mut self, map: StepMap, mirror: Option<usize>) {
        let index = self.maps.len();
        self.maps.push(map);
        if let Some(m) = mirror {
            self.set_mirror(index, m);
        }
    }

    /// Add all the step maps of `mapping` to this one, preserving mirroring
    /// information (port of `appendMapping`).
    pub fn append_mapping(&mut self, mapping: &Mapping) {
        let start_size = self.maps.len();
        for (i, map) in mapping.maps.iter().enumerate() {
            let mirr = mapping.get_mirror(i);
            self.append_map(map.clone(), mirr.filter(|&m| m < i).map(|m| start_size + m));
        }
    }

    /// Append the inverse of `mapping`, in reverse order, to this one
    /// (port of `appendMappingInverted`).
    fn append_mapping_inverted(&mut self, mapping: &Mapping) {
        let total_size = self.maps.len() + mapping.maps.len();
        for i in (0..mapping.maps.len()).rev() {
            let mirr = mapping.get_mirror(i);
            let mirror_arg = mirr.filter(|&m| m > i).map(|m| total_size - m - 1);
            self.append_map(mapping.maps[i].invert(), mirror_arg);
        }
    }

    /// Create an inverted version of this mapping: it maps positions from
    /// the post-edit document back to the pre-edit document.
    #[must_use]
    pub fn invert(&self) -> Self {
        let mut inverse = Self::new();
        inverse.append_mapping_inverted(self);
        inverse
    }

    /// Map a position through this mapping (assoc [`ASSOC_AFTER`]).
    #[must_use]
    pub fn map(&self, pos: usize) -> usize {
        self.map_assoc(pos, ASSOC_AFTER)
    }

    /// Map a position through this mapping with an explicit association side.
    #[must_use]
    pub fn map_assoc(&self, pos: usize, assoc: i32) -> usize {
        self.map_impl(pos, assoc).pos
    }

    /// Map a position through this mapping and return the full
    /// [`MapResult`] (assoc [`ASSOC_AFTER`]). Deletion flags are the union
    /// of the flags of every mapped-through step.
    #[must_use]
    pub fn map_result(&self, pos: usize) -> MapResult {
        self.map_result_assoc(pos, ASSOC_AFTER)
    }

    /// Map a position through this mapping and return the full
    /// [`MapResult`] with an explicit association side.
    #[must_use]
    pub fn map_result_assoc(&self, pos: usize, assoc: i32) -> MapResult {
        self.map_impl(pos, assoc)
    }

    /// Port of `map.ts`'s `Mapping._map`.
    #[must_use]
    fn map_impl(&self, pos: usize, assoc: i32) -> MapResult {
        let mut del_info = 0u8;
        let mut pos = pos;
        let mut i = 0;
        while i < self.maps.len() {
            let result = self.maps[i].map_result_assoc(pos, assoc);
            if let Some(recover) = result.recover {
                if let Some(corr) = self.get_mirror(i) {
                    if corr > i && corr < self.maps.len() {
                        // Lossless path: jump to the mirror map and recover
                        // the original position there (mirrors PM's
                        // `i = corr; pos = recover; continue`).
                        pos = self.maps[corr].recover(recover);
                        i = corr + 1;
                        continue;
                    }
                }
            }
            del_info |= result.del_info;
            pos = result.pos;
            i += 1;
        }
        MapResult {
            pos,
            del_info,
            recover: None,
        }
    }

    /// Offset of the step map that mirrors the map at index `n` (port of
    /// `getMirror`: scans the mirror pairs for one *containing* `n` and
    /// returns its partner, in either position — pairs are pushed in
    /// `(appended_index, mirrored_index)` order by `set_mirror`).
    fn get_mirror(&self, n: usize) -> Option<usize> {
        self.mirror.as_chunks::<2>().0.iter().find_map(|pair| {
            if pair[0] == n {
                Some(pair[1])
            } else if pair[1] == n {
                Some(pair[0])
            } else {
                None
            }
        })
    }

    /// Port of `setMirror` (internal; the public path is
    /// [`Mapping::append_map`]'s `mirror` argument). PM pushes the pair as
    /// `(n, m)`; we keep the same push order but `get_mirror` searches both
    /// slots, which is what PM's `getMirror` effectively does when called
    /// with either index of the pair.
    fn set_mirror(&mut self, n: usize, m: usize) {
        self.mirror.push(n);
        self.mirror.push(m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- Ported test harness (adapted from
    //      prosemirror-transform-master/test/test-mapping.ts) ----

    /// `(from, to, assoc, lossy)` cases; lossy cases skip the inverted
    /// round-trip assertion (same convention as the PM suite).
    fn test_mapping(mapping: &Mapping, cases: &[(usize, usize, i32, bool)]) {
        let inverted = mapping.invert();
        for &(from, to, assoc, lossy) in cases {
            assert_eq!(mapping.map_assoc(from, assoc), to, "map({from}, {assoc})");
            if !lossy {
                assert_eq!(
                    inverted.map_assoc(to, assoc),
                    from,
                    "inverted.map({to}, {assoc})"
                );
            }
        }
    }

    /// Assert the deleted-flag string ("d"eleted, "d"eleted"B"efore,
    /// "d"eleted"A"fter, deletedAcro"ss"x") like PM's `testDel`.
    fn test_del(mapping: &Mapping, pos: usize, side: i32, flags: &str) {
        let r = mapping.map_result_assoc(pos, side);
        let mut found = String::new();
        if r.deleted() {
            found.push('d');
        }
        if r.deleted_before() {
            found.push('b');
        }
        if r.deleted_after() {
            found.push('a');
        }
        if r.deleted_across() {
            found.push('x');
        }
        assert_eq!(found, flags, "flags at pos {pos}, side {side}");
    }

    // ---- PM test-suite ports (test-mapping.ts) ----

    #[test]
    fn pm_can_map_through_a_single_insertion() {
        let mapping = Mapping::from_maps(vec![StepMap::new(vec![[2, 0, 4]])]);
        test_mapping(
            &mapping,
            &[
                (0, 0, ASSOC_AFTER, false),
                (2, 6, ASSOC_AFTER, false),
                (2, 2, ASSOC_BEFORE, false),
                (3, 7, ASSOC_AFTER, false),
            ],
        );
    }

    #[test]
    fn pm_can_map_through_a_single_deletion() {
        let mapping = Mapping::from_maps(vec![StepMap::new(vec![[2, 4, 0]])]);
        test_mapping(
            &mapping,
            &[
                (0, 0, ASSOC_AFTER, false),
                (2, 2, ASSOC_BEFORE, false),
                (3, 2, ASSOC_AFTER, true),
                (6, 2, ASSOC_AFTER, false),
                (6, 2, ASSOC_BEFORE, true),
                (7, 3, ASSOC_AFTER, false),
            ],
        );
    }

    #[test]
    fn pm_can_map_through_a_single_replace() {
        let mapping = Mapping::from_maps(vec![StepMap::new(vec![[2, 4, 4]])]);
        test_mapping(
            &mapping,
            &[
                (0, 0, ASSOC_AFTER, false),
                (2, 2, ASSOC_AFTER, false),
                (4, 6, ASSOC_AFTER, true),
                (4, 2, ASSOC_BEFORE, true),
                (6, 6, ASSOC_BEFORE, false),
                (8, 8, ASSOC_AFTER, false),
            ],
        );
    }

    #[test]
    fn pm_can_map_through_a_mirrored_delete_insert() {
        // [2,4,0] then [2,0,4], mirror: 0 <-> 1. The mirror-recovery jump
        // keeps the equal-size delete/insert pair lossless at every
        // position.
        let mut mapping = Mapping::new();
        mapping.append_map(StepMap::delete(2, 4), None);
        mapping.append_map(StepMap::insert(2, 4), Some(0));
        test_mapping(
            &mapping,
            &[
                (0, 0, ASSOC_AFTER, false),
                (2, 2, ASSOC_AFTER, false),
                (4, 4, ASSOC_AFTER, false),
                (6, 6, ASSOC_AFTER, false),
                (7, 7, ASSOC_AFTER, false),
            ],
        );
    }

    #[test]
    fn pm_can_map_through_a_mirrored_insert_delete() {
        // [2,0,4] then [2,4,0], mirror: 0 <-> 1.
        let mut mapping = Mapping::new();
        mapping.append_map(StepMap::insert(2, 4), None);
        mapping.append_map(StepMap::delete(2, 4), Some(0));
        test_mapping(
            &mapping,
            &[
                (0, 0, ASSOC_AFTER, false),
                (2, 2, ASSOC_AFTER, false),
                (3, 3, ASSOC_AFTER, false),
            ],
        );
    }

    #[test]
    fn pm_can_map_through_a_delete_insert_with_an_insert_in_between() {
        // [2,4,0], [1,0,1], [3,0,4], mirror: 0 <-> 2.
        let mut mapping = Mapping::new();
        mapping.append_map(StepMap::delete(2, 4), None);
        mapping.append_map(StepMap::insert(1, 1), None);
        mapping.append_map(StepMap::insert(3, 4), Some(0));
        test_mapping(
            &mapping,
            &[
                (0, 0, ASSOC_AFTER, false),
                (1, 2, ASSOC_AFTER, false),
                (4, 5, ASSOC_AFTER, false),
                (6, 7, ASSOC_AFTER, false),
                (7, 8, ASSOC_AFTER, false),
            ],
        );
    }

    #[test]
    fn pm_assigns_the_correct_deleted_flags_when_deletions_happen_before() {
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(0, 2)]),
            2,
            ASSOC_BEFORE,
            "db",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(0, 2)]),
            2,
            ASSOC_AFTER,
            "b",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::new(vec![[0, 2, 2]])]),
            2,
            ASSOC_BEFORE,
            "db",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(0, 1), StepMap::delete(0, 1)]),
            2,
            ASSOC_BEFORE,
            "db",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(0, 1)]),
            2,
            ASSOC_BEFORE,
            "",
        );
    }

    #[test]
    fn pm_assigns_the_correct_deleted_flags_when_deletions_happen_after() {
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(2, 2)]),
            2,
            ASSOC_BEFORE,
            "a",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(2, 2)]),
            2,
            ASSOC_AFTER,
            "da",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::new(vec![[2, 2, 2]])]),
            2,
            ASSOC_AFTER,
            "da",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(2, 1), StepMap::delete(2, 1)]),
            2,
            ASSOC_AFTER,
            "da",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(3, 2)]),
            2,
            ASSOC_BEFORE,
            "",
        );
    }

    #[test]
    fn pm_assigns_the_correct_deleted_flags_when_deletions_happen_across() {
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(0, 4)]),
            2,
            ASSOC_BEFORE,
            "dbax",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(0, 4)]),
            2,
            ASSOC_AFTER,
            "dbax",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(0, 4)]),
            2,
            ASSOC_AFTER,
            "dbax",
        );
        test_del(
            &Mapping::from_maps(vec![
                StepMap::delete(0, 1),
                StepMap::delete(4, 1),
                StepMap::delete(0, 3),
            ]),
            2,
            ASSOC_AFTER,
            "dbax",
        );
    }

    #[test]
    fn pm_assigns_the_correct_deleted_flags_when_deletions_happen_around() {
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(4, 1), StepMap::delete(0, 1)]),
            2,
            ASSOC_BEFORE,
            "",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(2, 1), StepMap::delete(0, 2)]),
            2,
            ASSOC_BEFORE,
            "dba",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(2, 1), StepMap::delete(0, 1)]),
            2,
            ASSOC_BEFORE,
            "a",
        );
        test_del(
            &Mapping::from_maps(vec![StepMap::delete(3, 1), StepMap::delete(0, 2)]),
            2,
            ASSOC_BEFORE,
            "db",
        );
    }

    // ---- Composition identity (plan acceptance: map(map(p)) == p) ----

    #[test]
    fn empty_mapping_is_the_identity() {
        let mapping = Mapping::new();
        for pos in 0..16usize {
            assert_eq!(mapping.map(pos), pos);
            assert_eq!(mapping.map_assoc(pos, ASSOC_BEFORE), pos);
        }
        let step = StepMap::empty();
        assert!(step.is_empty());
        for pos in 0..16usize {
            assert_eq!(step.map(pos), pos);
        }
    }

    #[test]
    fn composed_map_and_inverse_is_identity_for_lossless_maps() {
        // Pure insertions are lossless (nothing is deleted), so composing a
        // map with its inverse is exactly `map(map(p)) == p` for every
        // position and both assoc sides.
        let mapping = Mapping::from_maps(vec![StepMap::insert(3, 5), StepMap::insert(10, 2)]);
        let inverse = mapping.invert();
        for pos in 0..=20usize {
            for assoc in [ASSOC_AFTER, ASSOC_BEFORE] {
                let forward = mapping.map_assoc(pos, assoc);
                assert_eq!(
                    inverse.map_assoc(forward, assoc),
                    pos,
                    "inverse round trip failed at {pos}/{assoc})"
                );
            }
        }
        // Direct map(map(p)) composition through the two maps and their
        // inverses, in mapping order.
        for pos in 0..=20usize {
            assert_eq!(inverse.map(mapping.map(pos)), pos);
        }
    }

    #[test]
    fn append_mapping_and_invert_preserve_mirrors() {
        // Append a mirrored delete/insert pair (lossless at every position
        // thanks to the recover-based mirror jump) into another mapping and
        // verify `append_mapping` preserves the mirror information and the
        // combined mapping round-trips through its inverse.
        let mut inner = Mapping::new();
        inner.append_map(StepMap::delete(2, 4), None);
        inner.append_map(StepMap::insert(2, 4), Some(0));
        let mut outer = Mapping::new();
        outer.append_map(StepMap::insert(0, 1), None);
        outer.append_mapping(&inner);
        // Inner mirror pair (1, 0) shifted by the outer map at index 0.
        assert_eq!(outer.get_mirror(1), Some(2));
        assert_eq!(outer.get_mirror(2), Some(1));
        let inverted = outer.invert();
        for pos in 0..=8usize {
            assert_eq!(inverted.map(outer.map(pos)), pos, "round trip at {pos}");
        }
    }

    // ---- StepMap-level behavior ----

    #[test]
    fn invert_maps_ranges_back() {
        let map = StepMap::replace(2, 4, 4);
        let inverted = map.invert();
        // Equal-size replace: boundaries map to themselves; the interior
        // maps to the range end for assoc-after and to the start for
        // assoc-before, and the inverted map swaps the roles.
        assert_eq!(map.map(0), 0);
        assert_eq!(map.map(3), 6);
        assert_eq!(map.map_assoc(3, ASSOC_BEFORE), 2);
        assert_eq!(inverted.map(6), 6);
        assert_eq!(inverted.map_assoc(3, ASSOC_BEFORE), 2);
        assert_eq!(inverted.invert(), map);
    }

    // ---- Integration with the #164 doc model's position basis ----

    use crate::doc::{Block, Cell, Doc, Inline, List, ListItem, Row, Table};

    #[test]
    fn positions_map_through_a_table_cell_structure() {
        let doc = Doc::from_blocks(vec![
            Block::text("alpha"),
            Block::Table(Table::new(vec![
                Row::body_row(vec![Cell::text("one"), Cell::text("two")]),
                Row::body_row(vec![Cell::text("three"), Cell::text("four")]),
            ])),
            Block::text("omega"),
        ]);
        let text = doc.text();
        assert_eq!(text, "alpha\none | two\nthree | four\nomega");
        // Top-level blocks: "alpha" at 0, the table at 6, "omega" at 29
        // (the table projects to 22 chars: "one | two\nthree | four").
        let offsets = doc.block_text_offsets();
        assert_eq!(offsets, vec![0, 6, 29]);
        let table_start = offsets[1];
        let row2_start = table_start + "one | two\n".len(); // start of "three"

        // Replace the first cell's text "one" with "1": every later
        // position shifts by -2.
        let mapping = Mapping::from_maps(vec![StepMap::replace(table_start, 3, 1)]);
        let after = "alpha\n1 | two\nthree | four\nomega";
        let mapped = mapping.map(row2_start);
        assert_eq!(mapped, 14);
        assert!(after[mapped..].starts_with("three"));
        // A position inside the replaced cell is flagged as deleted-across.
        let result = mapping.map_result(table_start + 1);
        assert!(result.deleted_across());

        // Chain a second edit: insert "XXX" at the cell start. Positions
        // map through both maps in order.
        let mapping = Mapping::from_maps(vec![
            StepMap::replace(table_start, 3, 1),
            StepMap::insert(table_start, 3),
        ]);
        let after = "alpha\nXXX1 | two\nthree | four\nomega";
        let mapped = mapping.map(row2_start);
        assert_eq!(mapped, 17);
        assert!(after[mapped..].starts_with("three"));
        assert_eq!(mapping.map(text.len() - "omega".len()), 30);
        assert!(after[30..].starts_with("omega"));
    }

    #[test]
    fn positions_map_through_nested_quotes_and_lists() {
        let doc = Doc::from_blocks(vec![
            Block::quote(vec![Block::text("q1"), Block::text("q2")]),
            Block::List(List::bullet(vec![
                ListItem::text("a"),
                ListItem::text("bb"),
            ])),
            Block::text("tail"),
            Block::paragraph(vec![Inline::text("end")]),
        ]);
        let text = doc.text();
        assert_eq!(text, "q1\nq2\na\nbb\ntail\nend");
        // Quote "q1\nq2" at 0, list "a\nbb" at 6, "tail" at 11, "end" at 16.
        let offsets = doc.block_text_offsets();
        assert_eq!(offsets, vec![0, 6, 11, 16]);
        let a_start = offsets[1];
        let tail_start = offsets[2];

        // Delete "\nq2\n" (offsets 2..6: the second quote block plus both
        // separator newlines): later blocks shift by -4.
        let mapping = Mapping::from_maps(vec![StepMap::replace(2, 4, 0)]);
        let after = "q1a\nbb\ntail\nend";
        assert_eq!(mapping.map(a_start), 2);
        assert!(after[mapping.map(a_start)..].starts_with("a"));
        assert_eq!(mapping.map(tail_start), 7);
        assert!(after[7..].starts_with("tail"));
        assert!(!mapping.map_result(a_start).deleted());

        // Compose with an insertion at the quote boundary: "q1XXXa...".
        let mapping = Mapping::from_maps(vec![StepMap::replace(2, 4, 0), StepMap::insert(2, 3)]);
        let after = "q1XXXa\nbb\ntail\nend";
        assert_eq!(mapping.map(a_start), 5);
        assert!(after[5..].starts_with("a"));
        assert_eq!(mapping.map(tail_start), 10);
        assert!(after[10..].starts_with("tail"));
        // The caret right after "q1" (position 2, assoc after) moves with
        // the inserted content.
        assert_eq!(mapping.map_assoc(2, ASSOC_AFTER), 5);
        assert_eq!(mapping.map_assoc(2, ASSOC_BEFORE), 2);
    }

    #[test]
    fn for_each_visits_old_and_new_ranges() {
        let map = StepMap::new(vec![[2, 4, 1], [8, 0, 3]]);
        let mut seen = Vec::new();
        map.for_each(|os, oe, ns, ne| seen.push((os, oe, ns, ne)));
        // Range starts are stored in old coordinates (non-inverted): the
        // second range starts at old 8, which after the first range shrank
        // the document by 3 lands at new 5.
        assert_eq!(seen, vec![(2, 6, 2, 3), (8, 8, 5, 8)]);
    }

    // ---- #165 review E1 regression: multi-range StepMap ----
    //
    // Pre-fix, `map_inner`'s matched-range branch omitted PM's `+ diff` term
    // (map.ts: `result = start + diff + (side < 0 ? 0 : newSize)`), so every
    // position falling in a range after a size-changing range was shifted by
    // the accumulated size delta of the earlier ranges. Expected values below
    // are the literal ProseMirror `_map` results (cross-checked against the
    // reviewer's executed replica: pos 4 maps to 7, inverted pos 7 to 4).

    /// `[[0,0,3],[4,2,2]]`: insert 3 at 0, then replace old `[4,6)` with 2.
    fn multi_range_map() -> StepMap {
        StepMap::new(vec![[0, 0, 3], [4, 2, 2]])
    }

    #[test]
    fn stepmap_multi_range_maps_positions_correctly() {
        let map = multi_range_map();
        // (pos, assoc_after, assoc_before) per PM `_map`.
        let cases = [
            (0usize, 3usize, 0usize),
            (1, 4, 4),
            (2, 5, 5),
            (3, 6, 6),
            (4, 7, 7),
            (5, 9, 7),
            (6, 9, 9),
            (7, 10, 10),
            (8, 11, 11),
        ];
        for (pos, after, before) in cases {
            assert_eq!(map.map_assoc(pos, ASSOC_AFTER), after, "map({pos}, after)");
            assert_eq!(
                map.map_assoc(pos, ASSOC_BEFORE),
                before,
                "map({pos}, before)"
            );
            // The full MapResult path must agree with the simple path.
            assert_eq!(
                map.map_result_assoc(pos, ASSOC_AFTER).pos(),
                after,
                "map_result({pos}, after)"
            );
            assert_eq!(
                map.map_result_assoc(pos, ASSOC_BEFORE).pos(),
                before,
                "map_result({pos}, before)"
            );
        }
        // A position strictly inside the replaced range is deleted across
        // (and on the queried side).
        let r = map.map_result_assoc(5, ASSOC_AFTER);
        assert!(r.deleted() && r.deleted_across());
        // Equivalence: one multi-range map == the same edits applied as a
        // sequence of single-range maps, with each later range start shifted
        // into the accumulated new coordinates (old start 4 -> 4 + 3).
        let chain = Mapping::from_maps(vec![StepMap::insert(0, 3), StepMap::replace(7, 2, 2)]);
        for pos in 0..=16usize {
            for assoc in [ASSOC_AFTER, ASSOC_BEFORE] {
                assert_eq!(
                    chain.map_assoc(pos, assoc),
                    map.map_assoc(pos, assoc),
                    "chain vs multi-range at {pos}/{assoc}"
                );
            }
        }
    }

    #[test]
    fn stepmap_multi_range_inverted_maps_positions_correctly() {
        // Undo path: mapping post-edit positions back through the inverted
        // multi-range map. Pre-fix the inverted branch subtracted `diff` at
        // the range start but never re-added it, so inverted maps were wrong
        // from the second range on (e.g. pos 7 mapped to 7 instead of 4).
        let map = multi_range_map().invert();
        // Post-edit space: inserted content at [0,3), kept old content at
        // [3,7), replacement content at [7,9). Positions 4..7 fall through
        // (the loop breaks before accumulating the second range's diff),
        // positions >= 7 match the inverted second range.
        let cases = [
            (0usize, 0usize, 0usize),
            (1, 0, 0),
            (2, 0, 0),
            (3, 0, 0),
            (4, 1, 1),
            (5, 2, 2),
            (6, 3, 3),
            (7, 4, 4),
            (8, 6, 4),
        ];
        for (pos, after, before) in cases {
            assert_eq!(
                map.map_assoc(pos, ASSOC_AFTER),
                after,
                "inverted.map({pos}, after)"
            );
            assert_eq!(
                map.map_assoc(pos, ASSOC_BEFORE),
                before,
                "inverted.map({pos}, before)"
            );
            assert_eq!(
                map.map_result_assoc(pos, ASSOC_AFTER).pos(),
                after,
                "inverted.map_result({pos}, after)"
            );
            assert_eq!(
                map.map_result_assoc(pos, ASSOC_BEFORE).pos(),
                before,
                "inverted.map_result({pos}, before)"
            );
        }
        // Round trip: forward-then-inverted is the identity for every
        // position the forward map does not delete on the queried side
        // (deletions are lossy — PM's suite marks those `lossy` too).
        let forward = multi_range_map();
        for pos in 0..=16usize {
            for assoc in [ASSOC_AFTER, ASSOC_BEFORE] {
                let f = forward.map_result_assoc(pos, assoc);
                if !f.deleted() {
                    assert_eq!(
                        map.map_result_assoc(f.pos(), assoc).pos(),
                        pos,
                        "round trip at {pos}/{assoc}"
                    );
                }
            }
        }
    }

    #[test]
    fn multi_range_stepmap_maps_end_to_end_through_mapping() {
        // A multi-range StepMap inside a Mapping (as #168 steps will append
        // it), followed by a second multi-range map, must map every position
        // identically to the equivalent sequence of single-range maps:
        // [[0,0,3],[4,2,2]] == insert(0,3) + replace(7,2,2), and
        // [[2,0,2],[6,2,0]] (in post-first-edit coordinates) ==
        // insert(2,2) + delete(8,2).
        let composed = Mapping::from_maps(vec![
            StepMap::new(vec![[0, 0, 3], [4, 2, 2]]),
            StepMap::new(vec![[2, 0, 2], [6, 2, 0]]),
        ]);
        let chain = Mapping::from_maps(vec![
            StepMap::insert(0, 3),
            StepMap::replace(7, 2, 2),
            StepMap::insert(2, 2),
            StepMap::delete(8, 2),
        ]);
        for pos in 0..=20usize {
            for assoc in [ASSOC_AFTER, ASSOC_BEFORE] {
                assert_eq!(
                    composed.map_assoc(pos, assoc),
                    chain.map_assoc(pos, assoc),
                    "composed vs chain at {pos}/{assoc}"
                );
            }
        }
        // Spot checks on the composed result (assoc after): pos 2 clears the
        // second map's insert (+2 -> 7); pos 3 lands exactly on the second
        // map's deleted-range start (6 + 2 diff -> 8); pos 5 passes beyond
        // both ranges of the second map and nets to itself (9).
        assert_eq!(composed.map(2), 7);
        assert_eq!(composed.map(3), 8);
        assert_eq!(composed.map(5), 9);
        // Round trip through the inverted composed mapping is lossless for
        // positions the composed map does not delete on the queried side.
        let inverted = composed.invert();
        for pos in 0..=20usize {
            let f = composed.map_result(pos);
            if !f.deleted() {
                assert_eq!(inverted.map(f.pos()), pos, "composed round trip at {pos}");
            }
        }
    }
}
