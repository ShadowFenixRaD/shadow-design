use shadow_icons::IconKind;

use crate::locale::RteLocale;

/// Viewing and editing mode for [`RichTextEditor`](super::RichTextEditor).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RichTextMode {
    #[default]
    Wysiwyg,
    Markdown,
    Split,
}

/// Formatting commands supported by the rich text toolbar.
#[derive(Clone, PartialEq, Debug)]
pub enum RichTextCommand {
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Highlight,
    ClearFormat,
    Heading(u8),
    Blockquote,
    BulletList,
    OrderedList,
    CodeBlock,
    InsertTable,
    InsertLink,
    InsertImage,
}

enum LinePrefix {
    Fixed(&'static str),
    Ordered,
}

impl RichTextCommand {
    /// Returns the dedicated icon for this formatting command.
    #[must_use]
    pub fn icon(&self) -> IconKind {
        match self {
            Self::Bold => IconKind::Bold,
            Self::Italic => IconKind::Italic,
            Self::Underline => IconKind::Underline,
            Self::Strikethrough => IconKind::Strikethrough,
            Self::Highlight => IconKind::Highlighter,
            Self::ClearFormat => IconKind::RemoveFormatting,
            Self::Heading(1) => IconKind::Heading1,
            Self::Heading(2) => IconKind::Heading2,
            Self::Heading(3) => IconKind::Heading3,
            // The icon set only provides Heading1..Heading3 glyphs, so H4-H6
            // fall back to the Heading1 icon. The WYSIWYG command mapping
            // still emits the correct h4/h5/h6 block format.
            Self::Heading(_) => IconKind::Heading1,
            Self::Blockquote => IconKind::Quote,
            Self::BulletList => IconKind::List,
            Self::OrderedList => IconKind::ListOrdered,
            Self::CodeBlock => IconKind::Code,
            Self::InsertTable => IconKind::Table,
            Self::InsertLink => IconKind::Link,
            Self::InsertImage => IconKind::Image,
        }
    }

    /// Returns the accessible English tooltip/label for this command.
    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            Self::Bold => "Bold (Ctrl+B)",
            Self::Italic => "Italic (Ctrl+I)",
            Self::Underline => "Underline (Ctrl+U)",
            Self::Strikethrough => "Strikethrough",
            Self::Highlight => "Highlight",
            Self::ClearFormat => "Clear formatting",
            Self::Heading(1) => "Heading 1",
            Self::Heading(2) => "Heading 2",
            Self::Heading(3) => "Heading 3",
            Self::Heading(_) => "Heading",
            Self::Blockquote => "Quote",
            Self::BulletList => "Bullet list",
            Self::OrderedList => "Ordered list",
            Self::CodeBlock => "Code block",
            Self::InsertTable => "Insert table",
            Self::InsertLink => "Insert link",
            Self::InsertImage => "Insert image",
        }
    }

    /// Applies this command to a selected markdown snippet using English defaults.
    #[must_use]
    pub fn apply_to_text(&self, text: &str) -> String {
        self.apply_to_text_with_table(text, "Header 1", "Header 2", "Cell 1", "Cell 2")
    }

    pub(crate) fn apply_to_text_with_locale(&self, text: &str, locale: &RteLocale) -> String {
        self.apply_to_text_with_table(
            text,
            &locale.rte_table_header_1,
            &locale.rte_table_header_2,
            &locale.rte_table_cell_1,
            &locale.rte_table_cell_2,
        )
    }

    fn apply_to_text_with_table(
        &self,
        text: &str,
        h1: &str,
        h2: &str,
        c1: &str,
        c2: &str,
    ) -> String {
        match self {
            Self::Bold => toggle_wrap(text, "**", "**"),
            Self::Italic => match unwrap_balanced(text, "*", "*") {
                // Invariant: `unwrap_balanced` returns `Some` only when the
                // inner content contains no `*` at all, so a matched pair is
                // always a genuine `*...*` wrapper and can never be part of a
                // `**...**` bold run (issue #156: the old `!starts_with("**")`
                // guard was unreachable-false).
                Some(inner) => inner.to_string(),
                _ => format!("*{text}*"),
            },
            Self::Underline => toggle_wrap(text, "<u>", "</u>"),
            Self::Strikethrough => toggle_wrap(text, "~~", "~~"),
            Self::Highlight => toggle_wrap(text, "<mark>", "</mark>"),
            // Block prefixes/fences are stripped before inline wrappers so a
            // quoted or listed wrapper (`> **x**`) unwraps fully (#154).
            Self::ClearFormat => clear_inline_format(&clear_block_format(text)),
            Self::Heading(lvl) => toggle_heading(text, (*lvl as usize).clamp(1, 6)),
            Self::Blockquote => prefix_lines(text, LinePrefix::Fixed("> ")),
            Self::BulletList => prefix_lines(text, LinePrefix::Fixed("- ")),
            Self::OrderedList => prefix_lines(text, LinePrefix::Ordered),
            Self::CodeBlock => format!("```\n{text}\n```"),
            Self::InsertTable => format!("| {h1} | {h2} |\n| --- | --- |\n| {c1} | {c2} |"),
            Self::InsertLink => format!("[{text}](https://)"),
            Self::InsertImage => format!("![{text}](https://)"),
        }
    }

    pub(crate) fn empty_selection_cursor_offset(&self) -> usize {
        match self {
            Self::Bold | Self::Strikethrough => 2,
            Self::Italic => 1,
            Self::Underline => 3,
            Self::Highlight => 6,
            Self::CodeBlock => 4,
            Self::InsertLink => 1,
            Self::InsertImage => 2,
            Self::Heading(lvl) => (*lvl as usize).clamp(1, 6) + 1,
            Self::Blockquote | Self::BulletList => 2,
            Self::OrderedList => 3,
            Self::ClearFormat | Self::InsertTable => usize::MAX,
        }
    }

    /// The stable command-kind vocabulary (`bold`, `h1`…`h6`, `link`, …).
    /// The legacy browser-side exec path that consumed it is deleted (issue
    /// #177): commands now commit through the pure command layer, so this
    /// mapping is kept only as the pinned kind vocabulary (tests and any
    /// future consumer metadata), not as wiring.
    #[allow(dead_code)]
    pub(crate) fn js_command_kind(&self) -> &'static str {
        match self {
            Self::Bold => "bold",
            Self::Italic => "italic",
            Self::Underline => "underline",
            Self::Strikethrough => "strike",
            Self::Highlight => "highlight",
            Self::ClearFormat => "clear",
            Self::Heading(lvl) => match (*lvl).clamp(1, 6) {
                1 => "h1",
                2 => "h2",
                3 => "h3",
                4 => "h4",
                5 => "h5",
                _ => "h6",
            },
            Self::Blockquote => "blockquote",
            Self::BulletList => "ul",
            Self::OrderedList => "ol",
            Self::CodeBlock => "pre",
            Self::InsertTable => "table",
            Self::InsertLink => "link",
            Self::InsertImage => "image",
        }
    }
}

fn toggle_wrap(text: &str, prefix: &str, suffix: &str) -> String {
    match unwrap_balanced(text, prefix, suffix) {
        Some(inner) => inner.to_string(),
        None => format!("{prefix}{text}{suffix}"),
    }
}

/// Genuine paired inline wrappers, longest marker first so `**` is tested
/// before `*`. Used by `clear_inline_format` (#149).
const INLINE_WRAPPERS: [(&str, &str); 6] = [
    ("**", "**"),
    ("~~", "~~"),
    ("<u>", "</u>"),
    ("<mark>", "</mark>"),
    ("`", "`"),
    ("*", "*"),
];

/// Strips block-level Markdown formatting (#154): blockquote markers,
/// unordered/ordered list markers, code fences (fenced content is kept as
/// plain lines), and ATX heading markers (`#`..`######`, issue #174) so a
/// heading block reverts to a plain paragraph. Inline wrappers are handled
/// separately by `clear_inline_format`.
fn clear_block_format(text: &str) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim_start().starts_with("```") {
            // Unwrap the fenced block: keep the inner lines, drop the fences.
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                out.push(lines[i].to_string());
                i += 1;
            }
            i += 1; // skip the closing fence when present
            continue;
        }
        out.push(strip_heading_prefix(&strip_line_prefixes(line)));
        i += 1;
    }
    out.join("\n")
}

/// Strips an ATX heading marker (`#` through `######`) so a heading line
/// reverts to plain paragraph text (issue #174). Same recognition rule as
/// [`toggle_heading`]: a run of 1-6 hashes followed by whitespace (or a
/// line of hashes only) is a heading; anything else (`#######` runs, `#no
/// space`) is plain text and survives untouched (the conservative #149
/// policy).
fn strip_heading_prefix(line: &str) -> String {
    let hashes = line.bytes().take_while(|b| *b == b'#').count();
    if !(1..=6).contains(&hashes) {
        return line.to_string();
    }
    let rest = &line[hashes..];
    if rest.is_empty() {
        return String::new();
    }
    if rest.starts_with(char::is_whitespace) {
        rest.trim_start().to_string()
    } else {
        line.to_string()
    }
}

/// Strips one line's block-level prefixes: (nested) blockquote markers,
/// `- `/`* `/`+ ` bullets, and `N. `/`N) ` ordered markers.
fn strip_line_prefixes(line: &str) -> String {
    let mut rest = line;
    while let Some(after) = rest.strip_prefix('>') {
        rest = after.strip_prefix(' ').unwrap_or(after);
    }
    for marker in ["- ", "* ", "+ "] {
        if let Some(after) = rest.strip_prefix(marker) {
            return after.to_string();
        }
    }
    let digits = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 {
        let after = &rest[digits..];
        for sep in [". ", ") "] {
            if let Some(inner) = after.strip_prefix(sep) {
                return inner.to_string();
            }
        }
    }
    rest.to_string()
}

/// Strips only genuine paired formatting wrappers (reusing the
/// `unwrap_balanced` rule) instead of blanket-deleting marker characters,
/// so plain text like `2 * 3 * 4` survives "Clear formatting" (#149).
/// Iterates to a fixed point so nested wrappers (`**a *b* c**`) unwind too.
fn clear_inline_format(text: &str) -> String {
    let mut current = text.to_string();
    loop {
        let Some((prefix, suffix)) = INLINE_WRAPPERS
            .iter()
            .find(|(prefix, suffix)| unwrap_balanced(&current, prefix, suffix).is_some())
        else {
            return current;
        };
        let inner = unwrap_balanced(&current, prefix, suffix).expect("checked above");
        current = inner.to_string();
    }
}

/// Returns the inner content only when `text` is a genuine balanced
/// `prefix..suffix` pair: no occurrence of either marker inside the inner
/// content, so unwrapping never corrupts text that merely starts and ends
/// with the markers (e.g. `**a** and **b**`).
fn unwrap_balanced<'a>(text: &'a str, prefix: &str, suffix: &str) -> Option<&'a str> {
    if text.len() < prefix.len() + suffix.len()
        || !text.starts_with(prefix)
        || !text.ends_with(suffix)
    {
        return None;
    }
    let inner = &text[prefix.len()..text.len() - suffix.len()];
    if inner.contains(prefix) || inner.contains(suffix) {
        return None;
    }
    Some(inner)
}

/// Toggles heading level per line: same level strips to plain text,
/// a different level replaces the hash count, plain lines get the prefix.
fn toggle_heading(text: &str, level: usize) -> String {
    let hashes = "#".repeat(level);
    text.split('\n')
        .map(|line| {
            let n = line.bytes().take_while(|b| *b == b'#').count();
            let rest = &line[n..];
            if (1..=6).contains(&n) && rest.starts_with(' ') {
                if n == level {
                    rest.trim_start().to_string()
                } else {
                    format!("{hashes} {}", rest.trim_start())
                }
            } else {
                format!("{hashes} {line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Toggles a line prefix: lines already carrying the exact prefix are
/// stripped (toggle off), all others receive it. Ordered lines are
/// normalized: any existing `N. ` numbering is stripped and renumbered
/// sequentially so it stays correct after strip/re-add.
fn prefix_lines(text: &str, mode: LinePrefix) -> String {
    match mode {
        LinePrefix::Fixed(prefix) => text
            .split('\n')
            .map(|line| match line.strip_prefix(prefix) {
                Some(rest) => rest.to_string(),
                None => format!("{prefix}{line}"),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        LinePrefix::Ordered => text
            .split('\n')
            .map(strip_order_number)
            .enumerate()
            .map(|(i, line)| format!("{}. {line}", i + 1))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// Strips a leading `N. ` ordered-list marker from a line, if present.
fn strip_order_number(line: &str) -> &str {
    let digits = line.bytes().take_while(|b| b.is_ascii_digit()).count();
    let rest = &line[digits..];
    match rest.strip_prefix(". ") {
        Some(inner) if digits > 0 => inner,
        _ => line,
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ActiveFormats {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub highlight: bool,
    pub h1: bool,
    pub h2: bool,
    pub h3: bool,
    pub blockquote: bool,
    pub bullet_list: bool,
    pub ordered_list: bool,
    pub code_block: bool,
}

impl ActiveFormats {
    pub(crate) fn from_flags(flags: &str) -> Self {
        let b = flags.as_bytes();
        let bit = |idx: usize| b.get(idx).copied() == Some(b'1');
        Self {
            bold: bit(0),
            italic: bit(1),
            underline: bit(2),
            strikethrough: bit(3),
            highlight: bit(4),
            h1: bit(5),
            h2: bit(6),
            h3: bit(7),
            blockquote: bit(8),
            bullet_list: bit(9),
            ordered_list: bit(10),
            code_block: bit(11),
        }
    }
}
