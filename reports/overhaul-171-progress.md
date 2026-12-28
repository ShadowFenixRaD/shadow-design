# Issue #171 Final Report — Markdown Input Rules + Selection Preservation

- Branch: `parallel/issue-171-input-rules` (based on `43b855b`)
- Worktree: `/root/.openclaw/workspace/coordinator/wt/issue-171-parallel`
- Status: **DONE** (all acceptance criteria and gates passed)

## Summary of Changes

1. **`editor/src/input_rules.rs`** (new):
   - Pure-Rust Markdown input-rule engine (`prosemirror-inputrules` semantics, report §B7):
     - `# ` through `###### ` → `BlockKind::Heading(1..=6)`
     - `- ` and `* ` → `BlockKind::BulletList`
     - `N. ` → `BlockKind::OrderedList { start }` (multi-digit supported, preserves `start`)
     - `> ` → `BlockKind::Quote`
     - ```` ``` ```` → `BlockKind::CodeBlock { lang: None }`
   - Each rule fires only on a collapsed caret at block offset `0` + trigger length inside a `Block::Paragraph`. Never fires inside existing `Block::CodeBlock`, mid-block, on non-collapsed selections, or on 7+ hashes (`####### `).
   - Transforms the block **in place** via a single `Transaction` containing:
     1. `Step::Replace` deleting `[0, trigger_len)` while preserving trailing text and inline marks.
     2. `Step::SetBlockKind` converting the block to the target `BlockKind`.
   - Sets caret to `block_flat_start(tx.doc(), block_index)`.
   - `apply_input_rule_with_history` integrates directly with `History::record` (#169). Because the transaction mixes `Step::Replace` and `Step::SetBlockKind`, `HistoryCategory::of` (`editor/src/history.rs:103`) classifies it as `HistoryCategory::Block`, which never merges — one `History::undo` reverts the entire shortcut in **one step** (`undoInputRule` semantics).
   - Factored `RuleMatch` and `RuleMatcher` type aliases to satisfy `clippy::type_complexity`.
   - **13 unit tests** covering all shortcut rules, trailing marks preservation, code-block/mid-block/non-collapsed no-fire cases, multi-block caret positioning, one-step undo/redo across all rule kinds, and non-merging with preceding typing within the 500ms delay window.

2. **`editor/src/selection.rs`** (new):
   - Pure-Rust doc-position selection model (report §B9):
     - `Selection { anchor, head }` over UTF-8 byte offsets into `Doc::text()`.
     - `Selection::normalize(&self, doc: &Doc)` clamps to `0..=doc.text().len()` and snaps mid-character byte offsets down to valid UTF-8 char boundaries via `floor_char_boundary`.
     - `Selection::map` and `Selection::map_composed` map through `StepMap`/`Mapping` (`ASSOC_AFTER`) and normalize.
     - `byte_to_utf16` and `utf16_to_byte` isolate UTF-16 conversion at the textarea/DOM boundary; surrogate-pair offsets inside emoji snap cleanly back to the start of the character without splitting or panicking.
     - `SelectionBookmark { anchor_block, anchor_offset, head_block, head_offset }` captures block-relative offsets via `block_at` / `block_flat_start` (`editor/src/transform/step.rs:555-575`) and resolves safely with clamping and char-boundary normalization.
     - `Selection::preserve_across_mode_switch` preserves carets across `WYSIWYG <-> Markdown <-> Split` (round-tripping through `doc_to_markdown` / `markdown_to_doc` when crossing the Markdown boundary).
     - `Selection::from_markdown_utf16` / `Selection::to_markdown_utf16` map between Markdown textarea UTF-16 offsets and doc positions, skipping block prefixes, inline delimiters, escapes, and inline HTML tags (`<u>`, `<mark>`).
     - `Selection::after_command` delegates post-command selection calculation to `RichTextCommand::transaction`.
   - **9 unit tests** covering `floor_char_boundary`, UTF-16 surrogate pair snapping, `normalize`, `StepMap` mapping, bookmark round-trips across emoji/CJK, all `WYSIWYG <-> Markdown <-> Split` switches, Markdown UTF-16 round-trips with headings/emoji/bold, and `after_command`.

3. **`editor/src/lib.rs`** (modified):
   - Added `pub mod input_rules;` and `pub mod selection;`.
   - Re-exported `apply_input_rule`, `apply_input_rule_with_history`, `default_input_rules`, `is_in_code_block`, `match_input_rule`, `match_input_rule_with`, `InputRule`, `InputRuleKind`, `InputRuleMatch`, `DEFAULT_INPUT_RULES`, `byte_to_utf16`, `floor_char_boundary`, `utf16_to_byte`, `Selection`, `SelectionBookmark`.

4. **`editor/src/logic.rs`** (modified):
   - Updated `compute_markdown_command_edit` (`editor/src/logic.rs:89-112`) to delegate UTF-16 offset counting to `crate::selection::byte_to_utf16` instead of duplicating raw `.encode_utf16().count()`. Public/internal signature unchanged.

5. **`editor/src/history.rs`** (unchanged):
   - No modifications needed; existing `HistoryCategory::Block` non-merging classification already enforces one-step undo for mixed-step input-rule transactions.

6. **`editor/src/types.rs`** (unchanged):
   - `empty_selection_cursor_offset` (`editor/src/types.rs:139-152`) kept intact for backwards compatibility with `compute_markdown_command_edit` (called by `editor/src/editor.rs`); new doc-position callers should use `Selection::after_command`.

## Facts / Assumptions / Opinions

- **Facts (verified in codebase and gate runs):**
  - `editor/src/history.rs:103` classifies any mixed step sequence (`Replace` + `SetBlockKind`) as `HistoryCategory::Block` (`merges() == false`).
  - `editor/src/transform/step.rs:317-335` preserves inline content when converting a paragraph to heading, quote, bullet list, ordered list, or code block.
  - All `shadow-editor` unit tests (225 passed, 0 failed), `html_roundtrip` (18 passed), `markdown_roundtrip` (7 passed), `shadow-design` tests (passed, 0 failed), `cargo clippy --workspace --all-targets -- -D warnings` (exit 0), and `rustfmt --edition 2021 --check` (clean) passed.
- **Assumptions:**
  - Input rules should only fire on `Block::Paragraph` (not inside existing headings, lists, quotes, tables, or code blocks).
  - Existing `editor.rs` UI wiring stays unchanged in this headless slice; UI keystroke/mode-switch hookup can call `apply_input_rule_with_history` and `Selection::preserve_across_mode_switch` directly in the UI slice.
- **Opinions / Notes:**
  - Keeping `empty_selection_cursor_offset` as a `pub(crate)` compatibility helper while adding `Selection` and delegating UTF-16 math to `byte_to_utf16` avoids signature churn and keeps the diff minimal and strictly additive.
  - `RuleMatch` / `RuleMatcher` aliases make the input-rule table self-documenting and keep clippy clean without `#[allow]`.

## Verification Gates

| Gate | Result |
| :--- | :--- |
| `rustfmt --edition 2021 --check editor/src/input_rules.rs editor/src/selection.rs editor/src/lib.rs editor/src/logic.rs` | PASS (clean) |
| `cargo test -p shadow-editor` | PASS (225 unit + 18 html_roundtrip + 7 markdown_roundtrip, 0 failed) |
| `cargo test -p shadow-design` | PASS (0 failed) |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS (exit 0, 0 warnings) |
| `cargo test -p shadow-editor --lib input_rules` (post clippy-fix) | PASS (13 passed, 0 failed) |

## Signature Changes

- None. All additions are strictly additive; `compute_markdown_command_edit` keeps its exact signature and behavior.
