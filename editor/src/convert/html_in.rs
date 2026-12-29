//! HTML → [`Doc`] import via html5ever (issue #167, Fase 3).
//!
//! Spec-compliant, error-tolerant parsing replaces the hand-rolled scanner
//! (`parse_html_fragment`/`find_tag_close` of the old `html.rs`): html5ever's
//! tree builder never panics on malformed input — that error tolerance is
//! the point of using it (report §B4). Pasted or loaded HTML is parsed into
//! a small DOM (a [`TreeSink`] implementation), then converted into the
//! document tree with the **allowlist sanitizer applied inside the
//! pipeline** — there is no way to parse HTML through this entry point
//! without sanitization (issue #167 requirement; see
//! [`sanitize`](crate::convert::sanitize)).
//!
//! # Coverage
//!
//! Covered constructs: headings (h1–h6), paragraphs, emphasis/strong/
//! underline/strikethrough/highlight/inline-code (b/strong, i/em, u/ins,
//! s/strike/del, mark, code → [`Marks`]), links (`a`, href + nested marked
//! content), images (`img`, src/alt), hard breaks (`br`), code blocks
//! (`pre`/`pre > code`, language from the `language-*` class), blockquotes
//! (nested), bullet/ordered lists (`start` attribute, nested items, stray
//! non-`li` content preserved as an implicit item — audit L3), `br` inside
//! list items staying inside the item (audit L2), and tables (thead/tbody/
//! tfoot/tr/th/td with colspan/rowspan, the per-row `header` flag coming
//! from the source section — audit L10 — and nested tables preserved as
//! real table blocks inside cells — audit L4).
//!
//! # Sanitization (inside the pipeline, never opt-in)
//!
//! - Only [`ALLOWED_ELEMENTS`](crate::convert::sanitize::ALLOWED_ELEMENTS)
//!   survive as structure; elements in
//!   [`DROPPED_ELEMENTS`](crate::convert::sanitize::DROPPED_ELEMENTS)
//!   (`script`, `style`, `iframe`, `object`, `embed`, `form`, `input`, …)
//!   are removed **with their content** (their source never leaks as text).
//! - Any other unknown tag is unwrapped: its text content degrades to plain
//!   text and, where it holds block children, to the converted blocks —
//!   content is never silently lost.
//! - Attributes pass through a per-tag allowlist
//!   ([`allowed_attrs`](crate::convert::sanitize::allowed_attrs)); `on*`
//!   event handlers, `class`, `style` and everything else not listed can
//!   never reach the document.
//! - `href`/`src` URLs pass [`normalize_url`](crate::convert::sanitize::normalize_url)
//!   (the Issue-1/#106 rule): unsafe ones neutralize the construct — a link
//!   loses its `href` but keeps its content, an image is dropped.
//!
//! # Documented degradations (graceful, never panics)
//!
//! - `hr` imports as [`Block::HorizontalRule`] (issue #209); the same tag
//!   in *inline* context (a stray `hr` between inlines) is dropped, since
//!   the model has no inline break node.
//! - Table `caption`/`colgroup`/`col` are presentational and not modeled;
//!   they are dropped. Stray non-cell content directly inside `table`/`tr`
//!   is dropped too (the html5ever parser foster-parents most of it out
//!   before conversion anyway).
//! - Non-HTML namespaces (`svg`, `math` subtrees) are treated as unknown
//!   tags and unwrapped, and `svg`/`math` roots are in the drop list.
//! - Inline content directly inside a block that the model renders as
//!   inline-only (link content, code) flattens to its text; block children
//!   found there degrade to text runs.
//! - Whitespace-only text between blocks is dropped; other whitespace is
//!   preserved verbatim.
//! - Nesting deeper than `MAX_NESTING_DEPTH` levels (hostile input) degrades
//!   to plain text: the conversion recursion is depth-capped, so a crafted
//!   clipboard paste can never overflow the stack, and the text content past
//!   the cap is preserved (issue #167 review E1).
//!
//! # Untrusted-input caps (issue #176)
//!
//! html5ever's tree builder is super-linear in input nesting depth (every
//! end tag walks the open-element stack), so a hostile paste of deeply
//! nested markup can pin the CPU for minutes even though the conversion
//! depth cap above keeps the stack safe — the cost lives inside the parse
//! phase, before any crate code runs. [`html_to_doc`] therefore applies a
//! size cap ([`DEFAULT_MAX_INPUT_BYTES`]) and a source-level depth cap
//! ([`DEFAULT_MAX_PARSE_DEPTH`]) **before** parsing: past-cap input is
//! truncated (the depth cap preserves the tail's text content, matching the
//! degrade-to-text philosophy above). Both limits are OPTIONAL config —
//! [`html_to_doc_with_limits`] takes an [`HtmlImportLimits`] and reports an
//! [`ImportCapped`] reason so a UI layer can surface a user-visible notice.
//! Legitimate clipboard payloads (far below the caps) are untouched: the
//! zero-config behaviour for real documents is identical to before.

use html5ever::interface::{ElemName, NodeOrText, TreeSink};
use html5ever::tendril::{StrTendril, TendrilSink};
use html5ever::{
    local_name, ns, parse_fragment, Attribute, LocalName, Namespace, ParseOpts, QualName,
};
use std::borrow::Cow;
use std::cell::RefCell;

use crate::convert::sanitize::{self, ALLOWED_ELEMENTS, DROPPED_ELEMENTS};
use crate::convert::MAX_NESTING_DEPTH;
use crate::doc::{Block, Cell, Doc, Inline, List, ListItem, Marks, Row, Table};

/// Convert an HTML fragment into the document tree, sanitized.
///
/// html5ever parses the fragment (error-tolerant: malformed, unclosed or
/// hostile markup degrades, it never panics), and the conversion applies
/// the allowlist sanitizer as part of the pipeline. The inverse operation
/// is [`doc_to_html`](crate::doc_to_html).
///
/// Untrusted input is capped before parsing (issue #176): inputs beyond
/// [`DEFAULT_MAX_INPUT_BYTES`] or [`DEFAULT_MAX_PARSE_DEPTH`] source-level
/// nesting are truncated (see the module docs). Use
/// [`html_to_doc_with_limits`] to tune the caps or learn whether the input
/// was capped.
#[must_use]
pub fn html_to_doc(html: &str) -> Doc {
    // Default caps (issue #176); the cap reason is only observable through
    // `html_to_doc_with_limits` — the historical signature keeps returning
    // just the doc.
    apply_caps_and_convert(html, &HtmlImportLimits::default()).0
}

/// Convert an HTML fragment with explicit untrusted-input caps, reporting
/// whether (and why) the input was capped before parsing (issue #176).
///
/// `limits` is OPTIONAL configuration: `&HtmlImportLimits::default()`
/// reproduces the [`html_to_doc`] behaviour exactly. The returned
/// [`ImportCapped`] reason lets a UI layer show a user-visible notice that
/// the paste was truncated — the library itself has no UI, so it only
/// reports.
#[must_use]
pub fn html_to_doc_with_limits(
    html: &str,
    limits: &HtmlImportLimits,
) -> (Doc, Option<ImportCapped>) {
    apply_caps_and_convert(html, limits)
}

/// Applies the untrusted-input caps, then runs the parse + convert pipeline.
fn apply_caps_and_convert(html: &str, limits: &HtmlImportLimits) -> (Doc, Option<ImportCapped>) {
    // Issue #176: cap the input BEFORE html5ever sees it. The tree builder's
    // cost is super-linear in nesting depth and (mildly) linear in input
    // size, so capping here bounds both; the conversion depth cap alone
    // cannot help because the hostile cost is inside the parse phase.
    let mut capped = None;
    let mut input = html;
    if input.len() > limits.max_input_bytes {
        // Truncate on a character boundary so the prefix stays valid UTF-8.
        let mut end = limits.max_input_bytes;
        while end > 0 && !input.is_char_boundary(end) {
            end -= 1;
        }
        input = &input[..end];
        capped = Some(ImportCapped::InputTooLarge);
    }
    // Depth cap: cut at the offending open tag and preserve the tail's text
    // content (graceful degradation, consistent with the conversion cap's
    // degrade-to-text behaviour). The extraction is bounded: the size cap
    // above already applied, so the tail is at most `max_input_bytes`.
    let mut tail_text = String::new();
    if let Some(cut) = scan_open_tag_overflow(input, limits.max_depth) {
        extract_text(&input[cut..], &mut tail_text);
        input = &input[..cut];
        capped = Some(ImportCapped::TooDeep);
    }
    let mut doc = convert_fragment(input);
    if tail_text.chars().any(|c| !c.is_whitespace()) {
        doc.push(Block::paragraph(vec![Inline::text(tail_text)]));
    }
    (doc, capped)
}

/// The parse + convert pipeline (formerly the body of `html_to_doc`).
fn convert_fragment(html: &str) -> Doc {
    let nodes = parse_to_nodes(html);
    // html5ever's fragment algorithm appends the parsed content under the
    // synthetic `html` root element it creates for the fragment (the
    // context element only steers the tokenizer/insertion mode). Collect
    // from that root; fall back to the first element if the shape is
    // unexpected (defensive: never panic).
    let root = nodes
        .iter()
        .position(|node| {
            node.parent == Some(DOCUMENT_HANDLE)
                && matches!(&node.kind, MiniKind::Element { name, .. } if name == "html")
        })
        .or_else(|| {
            nodes
                .iter()
                .position(|node| matches!(node.kind, MiniKind::Element { .. }))
        })
        .unwrap_or(0);
    let children = nodes[root].children.clone();
    let ctx = Ctx { nodes: &nodes };
    Doc::from_blocks(ctx.convert_blocks(&children, 0))
}

/// The sink's document node is always arena index 0.
const DOCUMENT_HANDLE: Handle = 0;

// ---------------------------------------------------------------------------
// Mini DOM + html5ever TreeSink
// ---------------------------------------------------------------------------

/// Node handle: index into the sink's node arena.
type Handle = usize;

#[derive(Debug)]
enum MiniKind {
    Document,
    Element {
        name: String,
        /// Whether the element is in the HTML namespace (foreign-namespace
        /// elements are treated as unknown tags).
        html_ns: bool,
        attrs: Vec<(String, String)>,
    },
    Text(String),
    Comment,
    /// Doctype, processing instruction or template contents: never document
    /// content, kept only so the tree stays structurally intact.
    Other,
}

#[derive(Debug)]
struct MiniNode {
    kind: MiniKind,
    parent: Option<Handle>,
    children: Vec<Handle>,
}

/// Element name view for the `TreeSink::elem_name` requirement. Owns
/// copies of the atom fields (they are small interned values), so it does
/// not borrow from the sink's `RefCell` arena.
#[derive(Debug)]
struct SinkElemName {
    ns: Namespace,
    local: LocalName,
}

impl ElemName for SinkElemName {
    fn ns(&self) -> &Namespace {
        &self.ns
    }
    fn local_name(&self) -> &LocalName {
        &self.local
    }
}

/// Minimal DOM sink: an arena of [`MiniNode`]s behind a `RefCell` (the
/// html5ever 0.39 `TreeSink` API takes `&self` methods).
#[derive(Default)]
struct DocSink {
    nodes: RefCell<Vec<MiniNode>>,
    document: Handle,
    /// template element handle → its template-contents handle.
    templates: RefCell<Vec<(Handle, Handle)>>,
}

impl DocSink {
    fn new() -> Self {
        let mut sink = Self::default();
        let document = sink.push(MiniKind::Document, None);
        sink.document = document;
        sink
    }

    fn push(&self, kind: MiniKind, parent: Option<Handle>) -> Handle {
        let mut nodes = self.nodes.borrow_mut();
        nodes.push(MiniNode {
            kind,
            parent,
            children: Vec::new(),
        });
        nodes.len() - 1
    }
}

impl TreeSink for DocSink {
    type Handle = Handle;
    type Output = Vec<MiniNode>;
    type ElemName<'a> = SinkElemName;

    fn finish(self) -> Self::Output {
        self.nodes.into_inner()
    }

    fn parse_error(&self, _msg: Cow<'static, str>) {
        // Parse errors are expected on hostile/malformed input; the tree
        // builder's error recovery is exactly why we use html5ever.
    }

    fn get_document(&self) -> Self::Handle {
        self.document
    }

    fn elem_name<'a>(&'a self, target: &'a Self::Handle) -> Self::ElemName<'a> {
        let nodes = self.nodes.borrow();
        match &nodes[*target].kind {
            // `local_name!` only matches string literals (static atom set),
            // so dynamic names go through `LocalName::from` (runtime interning).
            MiniKind::Element { name, .. } => SinkElemName {
                ns: ns!(html),
                local: LocalName::from(name.as_str()),
            },
            _ => SinkElemName {
                ns: ns!(html),
                local: LocalName::from("span"),
            },
        }
    }

    fn create_element(
        &self,
        name: QualName,
        attrs: Vec<Attribute>,
        flags: html5ever::interface::ElementFlags,
    ) -> Self::Handle {
        let mut attrs_out = Vec::with_capacity(attrs.len());
        for attr in &attrs {
            attrs_out.push((
                attr.name.local.to_string().to_ascii_lowercase(),
                attr.value.to_string(),
            ));
        }
        let handle = self.push(
            MiniKind::Element {
                name: name.local.to_string().to_ascii_lowercase(),
                html_ns: name.ns == ns!(html),
                attrs: attrs_out,
            },
            None,
        );
        if flags.template {
            let contents = self.push(MiniKind::Other, None);
            self.templates.borrow_mut().push((handle, contents));
        }
        handle
    }

    fn create_comment(&self, _text: StrTendril) -> Self::Handle {
        self.push(MiniKind::Comment, None)
    }

    fn create_pi(&self, _target: StrTendril, _data: StrTendril) -> Self::Handle {
        self.push(MiniKind::Other, None)
    }

    fn append(&self, parent: &Self::Handle, child: NodeOrText<Self::Handle>) {
        let mut nodes = self.nodes.borrow_mut();
        match child {
            NodeOrText::AppendNode(handle) => {
                nodes[handle].parent = Some(*parent);
                nodes[*parent].children.push(handle);
            }
            NodeOrText::AppendText(text) => {
                // Adjacent text nodes merge (TreeSink contract).
                let last = nodes[*parent].children.last().copied();
                if let Some(last) = last {
                    if let MiniKind::Text(buf) = &mut nodes[last].kind {
                        buf.push_str(&text);
                        return;
                    }
                }
                let handle = nodes.len();
                nodes.push(MiniNode {
                    kind: MiniKind::Text(text.to_string()),
                    parent: Some(*parent),
                    children: Vec::new(),
                });
                nodes[*parent].children.push(handle);
            }
        }
    }

    fn append_based_on_parent_node(
        &self,
        element: &Self::Handle,
        prev_element: &Self::Handle,
        child: NodeOrText<Self::Handle>,
    ) {
        let has_parent = self.nodes.borrow()[*element].parent.is_some();
        let target = if has_parent { *element } else { *prev_element };
        self.append(&target, child);
    }

    fn append_doctype_to_document(
        &self,
        _name: StrTendril,
        _public_id: StrTendril,
        _system_id: StrTendril,
    ) {
        self.push(MiniKind::Other, Some(self.document));
    }

    fn get_template_contents(&self, target: &Self::Handle) -> Self::Handle {
        if let Some((_, contents)) = self
            .templates
            .borrow()
            .iter()
            .find(|(element, _)| element == target)
            .copied()
        {
            return contents;
        }
        // The tree builder only asks for elements created with the template
        // flag; be defensive anyway.
        let contents = self.push(MiniKind::Other, None);
        self.templates.borrow_mut().push((*target, contents));
        contents
    }

    fn same_node(&self, x: &Self::Handle, y: &Self::Handle) -> bool {
        x == y
    }

    fn set_quirks_mode(&self, _mode: html5ever::interface::QuirksMode) {}

    fn append_before_sibling(&self, sibling: &Self::Handle, new_node: NodeOrText<Self::Handle>) {
        let mut nodes = self.nodes.borrow_mut();
        let Some(parent) = nodes[*sibling].parent else {
            // No parent: fall back to a plain append to the document root.
            drop(nodes);
            self.append(&self.document, new_node);
            return;
        };
        let Some(pos) = nodes[parent].children.iter().position(|&c| c == *sibling) else {
            return;
        };
        match new_node {
            NodeOrText::AppendNode(handle) => {
                nodes[handle].parent = Some(parent);
                nodes[parent].children.insert(pos, handle);
            }
            NodeOrText::AppendText(text) => {
                // Merge into the previous sibling when it is text.
                if pos > 0 {
                    let prev = nodes[parent].children[pos - 1];
                    if let MiniKind::Text(buf) = &mut nodes[prev].kind {
                        buf.push_str(&text);
                        return;
                    }
                }
                let handle = nodes.len();
                nodes.push(MiniNode {
                    kind: MiniKind::Text(text.to_string()),
                    parent: Some(parent),
                    children: Vec::new(),
                });
                nodes[parent].children.insert(pos, handle);
            }
        }
    }

    fn add_attrs_if_missing(&self, target: &Self::Handle, attrs: Vec<Attribute>) {
        let mut nodes = self.nodes.borrow_mut();
        let MiniKind::Element {
            attrs: target_attrs,
            ..
        } = &mut nodes[*target].kind
        else {
            return;
        };
        for attr in attrs {
            let name = attr.name.local.to_string().to_ascii_lowercase();
            if !target_attrs.iter().any(|(existing, _)| *existing == name) {
                target_attrs.push((name, attr.value.to_string()));
            }
        }
    }

    fn remove_from_parent(&self, target: &Self::Handle) {
        let mut nodes = self.nodes.borrow_mut();
        if let Some(parent) = nodes[*target].parent {
            nodes[parent].children.retain(|&c| c != *target);
            nodes[*target].parent = None;
        }
    }

    fn reparent_children(&self, node: &Self::Handle, new_parent: &Self::Handle) {
        let mut nodes = self.nodes.borrow_mut();
        let children = std::mem::take(&mut nodes[*node].children);
        for &child in &children {
            nodes[child].parent = Some(*new_parent);
        }
        nodes[*new_parent].children.extend(children);
    }
}

/// Parse an HTML fragment into the mini-DOM arena. The first element in the
/// arena is the fragment context element (`body`).
fn parse_to_nodes(html: &str) -> Vec<MiniNode> {
    let context = QualName::new(None, ns!(html), local_name!("body"));
    let sink = DocSink::new();
    let parser = parse_fragment(sink, ParseOpts::default(), context, Vec::new(), false);
    // `one` feeds the whole input and finishes the parse; html5ever's
    // tree builder is error-tolerant, so this cannot panic on hostile input.
    parser.one(StrTendril::from(html))
}

// ---------------------------------------------------------------------------
// Untrusted-input caps (issue #176)
// ---------------------------------------------------------------------------

/// Default cap on the untrusted HTML import input size, in bytes (issue
/// #176). A few hundred KB is already far beyond any realistic clipboard
/// payload (rich-text copies from word processors or web pages); anything
/// larger is treated as hostile and truncated before it reaches html5ever.
pub const DEFAULT_MAX_INPUT_BYTES: usize = 512 * 1024;

/// Default cap on source-level open-tag nesting depth for untrusted HTML
/// imports (issue #176). html5ever's tree builder is super-linear in this
/// depth (measured: ~84 s for 20000 nested `<div>`s), and the crate-side
/// conversion already degrades to plain text past the internal
/// `MAX_NESTING_DEPTH` (128), so parsing deeper than twice that only buys
/// hostile cost. The
/// scan is deliberately conservative (see [`scan_open_tag_overflow`]).
pub const DEFAULT_MAX_PARSE_DEPTH: usize = 256;

/// OPTIONAL-configurable caps for untrusted HTML imports (issue #176).
///
/// [`Default`] gives the safe defaults ([`DEFAULT_MAX_INPUT_BYTES`] /
/// [`DEFAULT_MAX_PARSE_DEPTH`]) that keep zero-config behaviour for
/// legitimate payloads identical to before; larger or smaller values are
/// the caller's choice (e.g. `usize::MAX` effectively disables one cap).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HtmlImportLimits {
    /// Maximum accepted input size in bytes; input beyond it is truncated
    /// on a character boundary ([`ImportCapped::InputTooLarge`]).
    pub max_input_bytes: usize,
    /// Maximum source-level open-tag nesting depth; parsing stops at the
    /// first open tag beyond it, and the tail's text content is preserved
    /// as plain text ([`ImportCapped::TooDeep`]).
    pub max_depth: usize,
}

impl Default for HtmlImportLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: DEFAULT_MAX_INPUT_BYTES,
            max_depth: DEFAULT_MAX_PARSE_DEPTH,
        }
    }
}

/// Why untrusted input was capped before parsing (issue #176). Surfaces
/// through [`html_to_doc_with_limits`] so a UI layer can show a
/// user-visible notice about the truncation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportCapped {
    /// The input exceeded `max_input_bytes`; everything past the cap was
    /// dropped (structure and text alike).
    InputTooLarge,
    /// The nesting exceeded `max_depth`; the structure past the cap was
    /// dropped, but its text content was preserved as a plain-text block.
    TooDeep,
}

/// HTML void elements: they never open a parser stack frame, so the depth
/// scan must not count them.
const VOID_ELEMENTS: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

fn is_void_element(name: &[u8]) -> bool {
    VOID_ELEMENTS
        .iter()
        .any(|void| name.eq_ignore_ascii_case(void.as_bytes()))
}

/// For raw-text elements, the byte needle of their closing tag. The parser
/// treats their content as text, so the depth scan must skip it instead of
/// counting `<` occurrences inside pasted code.
fn raw_text_close(name: &[u8]) -> Option<&'static [u8]> {
    if name.eq_ignore_ascii_case(b"script") {
        Some(b"</script")
    } else if name.eq_ignore_ascii_case(b"style") {
        Some(b"</style")
    } else {
        None
    }
}

/// Index of the first `needle` byte at or after `from`.
fn find_byte(hay: &[u8], from: usize, needle: u8) -> Option<usize> {
    hay[from..]
        .iter()
        .position(|&b| b == needle)
        .map(|rel| from + rel)
}

/// Index of the first occurrence of `needle` in `hay`.
fn find_bytes(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.len() > hay.len() {
        return None;
    }
    (0..=hay.len() - needle.len()).find(|&start| &hay[start..start + needle.len()] == needle)
}

/// Like [`find_bytes`], but ASCII-case-insensitive.
fn find_bytes_ignore_ascii_case(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.len() > hay.len() {
        return None;
    }
    (0..=hay.len() - needle.len())
        .find(|&start| hay[start..start + needle.len()].eq_ignore_ascii_case(needle))
}

/// Scans untrusted markup for source-level open-tag nesting beyond
/// `max_depth` and returns the byte offset of the offending open tag — the
/// point where parsing must stop (issue #176).
///
/// The count is deliberately CONSERVATIVE: it counts source open tags
/// (skipping comments, doctypes/PIs, closing tags, void elements and
/// raw-text element content), so it can over-count relative to html5ever's
/// real element stack — the parser implicitly closes tags (e.g. nested
/// `<p>`), making the parsed tree shallower than the source, and the HTML
/// spec only honours the self-closing slash for foreign elements, so
/// `<div/>` still opens an element here. Over-counting only truncates
/// earlier than strictly necessary; it never lets deeper input through.
/// Single linear pass, no allocation.
fn scan_open_tag_overflow(html: &str, max_depth: usize) -> Option<usize> {
    let bytes = html.as_bytes();
    let len = bytes.len();
    let mut depth = 0usize;
    let mut i = 0usize;
    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        let tag_start = i;
        let after = i + 1;
        if after >= len {
            break;
        }
        // Comment: skip through `-->` (an unterminated comment swallows the
        // rest of the input, exactly like the parser does).
        if bytes[after..].starts_with(b"!--") {
            let body = bytes.get(after + 3..).unwrap_or(&[]);
            i = match find_bytes(body, b"-->") {
                Some(rel) => after + 3 + rel + 3,
                None => len,
            };
            continue;
        }
        // Doctype, bogus comment or processing instruction: skip to `>`.
        if bytes[after] == b'!' || bytes[after] == b'?' {
            i = match find_byte(bytes, after, b'>') {
                Some(end) => end + 1,
                None => len,
            };
            continue;
        }
        // Closing tag: pop one level, never below zero.
        if bytes[after] == b'/' {
            i = match find_byte(bytes, after + 1, b'>') {
                Some(end) => {
                    depth = depth.saturating_sub(1);
                    end + 1
                }
                None => len,
            };
            continue;
        }
        // `<` followed by anything other than an ASCII letter is text
        // (e.g. `a < b`): no depth effect.
        if !bytes[after].is_ascii_alphabetic() {
            i = after;
            continue;
        }
        // Open tag: read the (ASCII) tag name, then skip attributes to `>`.
        let name_start = after;
        let mut j = name_start;
        while j < len && bytes[j] != b'>' && bytes[j] != b'/' && !bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if j >= len {
            break; // Unterminated tag: nothing after it can parse.
        }
        let name = &bytes[name_start..j];
        i = match find_byte(bytes, j, b'>') {
            Some(end) => end + 1,
            None => len,
        };
        if is_void_element(name) {
            continue;
        }
        depth += 1;
        if depth > max_depth {
            return Some(tag_start);
        }
        // Raw-text elements: the parser treats their content as text — skip
        // to the matching close tag so `<` inside pasted code does not
        // inflate the depth count.
        if let Some(needle) = raw_text_close(name) {
            i = match find_bytes_ignore_ascii_case(&bytes[i..], needle) {
                Some(rel) => match find_byte(bytes, i + rel, b'>') {
                    Some(end) => end + 1,
                    None => len,
                },
                // Unterminated raw-text element: the parser swallows the rest.
                None => len,
            };
        }
    }
    None
}

/// Extracts text content from markup, dropping tags, comments, doctypes and
/// raw-text element content (`script`, `style`). Deliberately naive and
/// only used for the tail past the depth cap (issue #176), where bounded,
/// approximately-correct text beats re-parsing hostile markup; entity
/// references are NOT decoded here. Single linear pass.
fn extract_text(html: &str, out: &mut String) {
    let bytes = html.as_bytes();
    let len = bytes.len();
    let mut text_start = 0usize;
    let mut i = 0usize;
    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        let after = i + 1;
        if after >= len {
            break;
        }
        let is_markup = bytes[after..].starts_with(b"!--")
            || bytes[after] == b'!'
            || bytes[after] == b'?'
            || bytes[after] == b'/'
            || bytes[after].is_ascii_alphabetic();
        if !is_markup {
            // Stray `<` (e.g. `a < b`): stays part of the pending text run.
            i = after;
            continue;
        }
        // Real markup construct: everything before it was text.
        out.push_str(&html[text_start..i]);
        if bytes[after..].starts_with(b"!--") {
            let body = bytes.get(after + 3..).unwrap_or(&[]);
            i = match find_bytes(body, b"-->") {
                Some(rel) => after + 3 + rel + 3,
                None => len,
            };
        } else if bytes[after] == b'!' || bytes[after] == b'?' || bytes[after] == b'/' {
            i = match find_byte(bytes, after, b'>') {
                Some(end) => end + 1,
                None => len,
            };
        } else {
            // Open tag: skip the name, then the attributes, to `>`.
            let name_start = after;
            let mut j = name_start;
            while j < len
                && bytes[j] != b'>'
                && bytes[j] != b'/'
                && !bytes[j].is_ascii_whitespace()
            {
                j += 1;
            }
            if j >= len {
                return; // Unterminated tag: no further content.
            }
            let name = &bytes[name_start..j];
            i = match find_byte(bytes, j, b'>') {
                Some(end) => end + 1,
                None => len,
            };
            // `script`/`style` content is dropped with the element (matching
            // the sanitizer); everything else (including `textarea`) keeps
            // its content as text.
            if let Some(needle) = raw_text_close(name) {
                i = match find_bytes_ignore_ascii_case(&bytes[i..], needle) {
                    Some(rel) => match find_byte(bytes, i + rel, b'>') {
                        Some(end) => end + 1,
                        None => len,
                    },
                    None => len,
                };
            }
        }
        text_start = i;
    }
    if text_start < len {
        out.push_str(&html[text_start..]);
    }
}

// ---------------------------------------------------------------------------
// Mini DOM → Doc conversion (sanitizer applied here, inside the pipeline)
// ---------------------------------------------------------------------------

/// Borrowed view over the parsed node arena.
struct Ctx<'a> {
    nodes: &'a [MiniNode],
}

/// Marks contributed by inline formatting tags (aligned with the emitter
/// of [`doc_to_html`](crate::doc_to_html) and the markdown importer's HTML
/// fallback tags, so all three paths agree on the mark mapping).
fn mark_of_tag(tag: &str) -> Option<Marks> {
    Some(match tag {
        "b" | "strong" => Marks::BOLD,
        "i" | "em" => Marks::ITALIC,
        "u" | "ins" => Marks::UNDERLINE,
        "s" | "strike" | "del" => Marks::STRIKE,
        "mark" => Marks::HIGHLIGHT,
        "code" => Marks::CODE,
        _ => return None,
    })
}

/// Block-level tags with dedicated conversion. Everything else outside
/// the allowlist and the drop list is unwrapped (text content preserved).
fn is_block_tag(tag: &str) -> bool {
    matches!(
        tag,
        "blockquote"
            | "pre"
            | "ul"
            | "ol"
            | "li"
            | "table"
            | "p"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
    )
}

/// Borrowed view of one parsed element: tag name, attributes, children.
type Elem<'a> = Option<(&'a str, &'a [(String, String)], &'a [Handle])>;

impl<'a> Ctx<'a> {
    fn element(&self, handle: Handle) -> Elem<'a> {
        match &self.nodes[handle].kind {
            MiniKind::Element {
                name,
                html_ns: true,
                attrs,
            } => Some((name, attrs, &self.nodes[handle].children)),
            _ => None,
        }
    }

    fn children(&self, handle: Handle) -> &[Handle] {
        &self.nodes[handle].children
    }

    fn attr<'e>(attrs: &'e [(String, String)], name: &str) -> Option<&'e str> {
        attrs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Literal text content of a node subtree (`br` becomes `\n`).
    ///
    /// Iterative on purpose: this runs on subtrees that may be arbitrarily
    /// deep (hostile nesting at or past the conversion cap), so it must not
    /// recurse (issue #167 review E1).
    fn text_content(&self, handle: Handle, out: &mut String) {
        let mut stack = vec![handle];
        while let Some(handle) = stack.pop() {
            match &self.nodes[handle].kind {
                MiniKind::Text(text) => out.push_str(text),
                MiniKind::Element { name, .. } if name == "br" => out.push('\n'),
                MiniKind::Element { .. } => {
                    // The stack is LIFO: pushing the children back-to-front
                    // keeps document order.
                    stack.extend(self.nodes[handle].children.iter().rev().copied());
                }
                _ => {}
            }
        }
    }

    /// Degradation past the nesting cap: unwrap the remaining structure to a
    /// single plain-text paragraph (via the iterative [`Self::text_content`],
    /// so no recursion happens past the cap). Whitespace-only content yields
    /// no block (inter-block indentation is not content).
    fn flattened_blocks(&self, handles: &[Handle]) -> Vec<Block> {
        let mut text = String::new();
        for &handle in handles {
            self.text_content(handle, &mut text);
        }
        if text.chars().any(|c| !c.is_whitespace()) {
            vec![Block::paragraph(vec![Inline::text(text)])]
        } else {
            Vec::new()
        }
    }

    /// Convert a node sequence in block context into blocks. `depth` is the
    /// current nesting level; at `MAX_NESTING_DEPTH` the remaining structure
    /// degrades to plain text (issue #167 review E1).
    fn convert_blocks(&self, handles: &[Handle], depth: usize) -> Vec<Block> {
        if depth >= MAX_NESTING_DEPTH {
            return self.flattened_blocks(handles);
        }
        let mut out: Vec<Block> = Vec::new();
        let mut pending: Vec<Inline> = Vec::new();
        for &handle in handles {
            match &self.nodes[handle].kind {
                MiniKind::Text(text) => {
                    if pending.is_empty() && text.chars().all(char::is_whitespace) {
                        // Inter-block indentation/whitespace: not content.
                        continue;
                    }
                    pending.push(Inline::text(text.clone()));
                }
                MiniKind::Element { name, html_ns, .. } => {
                    let tag = name.as_str();
                    if DROPPED_ELEMENTS.contains(&tag) {
                        // Removed with content (script, style, iframe, ...).
                        continue;
                    }
                    if !html_ns {
                        // Foreign namespace: unknown tag, degrade to content.
                        pending.extend(self.convert_inline(
                            &self.nodes[handle].children,
                            Marks::NONE,
                            depth + 1,
                        ));
                        continue;
                    }
                    match tag {
                        "br" => pending.push(Inline::HardBreak),
                        "img" => {
                            if let Some(inline) = self.image_inline(handle) {
                                pending.push(inline);
                            }
                        }
                        "hr" => {
                            // Thematic break (issue #209): block node, no
                            // content. Flush any pending inline first so the
                            // rule keeps its position between paragraphs.
                            Self::flush(&mut pending, &mut out);
                            out.push(Block::horizontal_rule());
                        }
                        _ if is_block_tag(tag) => {
                            Self::flush(&mut pending, &mut out);
                            match tag {
                                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                                    let level = tag[1..].parse().unwrap_or(1);
                                    let inline = self.convert_inline(
                                        &self.nodes[handle].children,
                                        Marks::NONE,
                                        depth + 1,
                                    );
                                    out.push(Block::heading(level, inline));
                                }
                                "p" => {
                                    let inline = self.convert_inline(
                                        &self.nodes[handle].children,
                                        Marks::NONE,
                                        depth + 1,
                                    );
                                    out.push(Block::paragraph(inline));
                                }
                                "pre" => out.push(self.code_block(handle)),
                                "blockquote" => {
                                    let blocks = self
                                        .convert_blocks(&self.nodes[handle].children, depth + 1);
                                    out.push(Block::quote(blocks));
                                }
                                "ul" | "ol" => out.push(self.list_block(handle, depth + 1)),
                                "table" => {
                                    out.push(Block::Table(self.table_block(handle, depth + 1)))
                                }
                                _ => {
                                    // li and other block-ish tags outside their
                                    // proper parent: unwrap to their blocks.
                                    let blocks = self
                                        .convert_blocks(&self.nodes[handle].children, depth + 1);
                                    out.extend(blocks);
                                }
                            }
                        }
                        _ if mark_of_tag(tag).is_some()
                            || tag == "a"
                            || ALLOWED_ELEMENTS.contains(&tag) =>
                        {
                            // Route through the inline converter on the
                            // element itself: a fragment like
                            // `<strong>bold</strong>` or `<a href=...>go</a>`
                            // has no implicit paragraph wrapper, so this is
                            // where the mark / link wrapper gets applied
                            // (convert_inline carries mark_of_tag internally).
                            let inline = self.convert_inline(
                                std::slice::from_ref(&handle),
                                Marks::NONE,
                                depth + 1,
                            );
                            pending.extend(inline);
                        }
                        _ => {
                            // Unknown tag: graceful degradation — keep the
                            // text content; if it holds block-like children,
                            // convert them to blocks instead of flattening.
                            let has_block_children = self.children(handle).iter().any(|&child| {
                                matches!(&self.nodes[child].kind, MiniKind::Element { .. })
                                    && is_any_block_like(&self.nodes[child].kind)
                            });
                            if has_block_children {
                                let children = self.children(handle);
                                let blocks = self.convert_blocks(children, depth + 1);
                                out.extend(blocks);
                            } else {
                                let children = self.children(handle);
                                pending.extend(self.convert_inline(
                                    children,
                                    Marks::NONE,
                                    depth + 1,
                                ));
                            }
                        }
                    }
                }
                MiniKind::Comment | MiniKind::Other | MiniKind::Document => {}
            }
        }
        Self::flush(&mut pending, &mut out);
        out
    }

    /// Close the pending inline accumulator into a paragraph (dropping
    /// whitespace-only runs, which are inter-block formatting, not content).
    fn flush(pending: &mut Vec<Inline>, out: &mut Vec<Block>) {
        if pending.is_empty() {
            return;
        }
        let content = pending.iter().any(|inline| match inline {
            Inline::Text { text, .. } => !text.chars().all(char::is_whitespace),
            _ => true,
        });
        if content {
            out.push(Block::paragraph(std::mem::take(pending)));
        } else {
            pending.clear();
        }
    }

    /// Convert a node sequence in inline context, carrying `marks`. At
    /// `MAX_NESTING_DEPTH` the remaining nesting flattens to (marked) text
    /// (issue #167 review E1).
    fn convert_inline(&self, handles: &[Handle], marks: Marks, depth: usize) -> Vec<Inline> {
        let mut out: Vec<Inline> = Vec::new();
        if depth >= MAX_NESTING_DEPTH {
            let mut text = String::new();
            for &handle in handles {
                self.text_content(handle, &mut text);
            }
            if !text.is_empty() {
                out.push(Inline::marked(text, marks));
            }
            return out;
        }
        for &handle in handles {
            match &self.nodes[handle].kind {
                MiniKind::Text(text) => {
                    if !text.is_empty() {
                        out.push(Inline::marked(text.clone(), marks));
                    }
                }
                MiniKind::Element { name, .. } => {
                    let tag = name.as_str();
                    if DROPPED_ELEMENTS.contains(&tag) || tag == "hr" {
                        continue;
                    }
                    match tag {
                        "br" => out.push(Inline::HardBreak),
                        "a" => {
                            if let Some((_, attrs, children)) = self.element(handle) {
                                let href = sanitize::normalize_url(
                                    Self::attr(attrs, "href").unwrap_or(""),
                                );
                                let children = children.to_vec();
                                let content = self.convert_inline(&children, marks, depth + 1);
                                if href.is_empty() {
                                    // Unsafe/absent href: unwrap the link,
                                    // keep the content (neutralized, never
                                    // dropped).
                                    out.extend(content);
                                } else {
                                    out.push(Inline::link(href, content));
                                }
                            }
                        }
                        "img" => {
                            if let Some(inline) = self.image_inline(handle) {
                                out.push(inline);
                            }
                        }
                        _ => {
                            let extra = mark_of_tag(tag).unwrap_or(Marks::NONE);
                            out.extend(self.convert_inline(
                                &self.nodes[handle].children,
                                marks.insert(extra),
                                depth + 1,
                            ));
                        }
                    }
                }
                MiniKind::Comment | MiniKind::Other | MiniKind::Document => {}
            }
        }
        out
    }

    /// `img` → [`Inline::Image`], or `None` when the src does not survive
    /// sanitization (the image is then dropped entirely).
    fn image_inline(&self, handle: Handle) -> Option<Inline> {
        let (_, attrs, _) = self.element(handle)?;
        let src = sanitize::normalize_url(Self::attr(attrs, "src").unwrap_or(""));
        if src.is_empty() {
            return None;
        }
        let alt = Self::attr(attrs, "alt").unwrap_or("").to_string();
        Some(Inline::image(src, alt))
    }

    /// `pre` → code block; the language comes from a `language-*` class on
    /// the `pre` or its `code` child (the class itself never enters the
    /// document model — only the sanitized language token does).
    fn code_block(&self, handle: Handle) -> Block {
        let Some((_, attrs, children)) = self.element(handle) else {
            return Block::text("");
        };
        let mut lang = Self::attr(attrs, "class")
            .and_then(language_from_class)
            .or_else(|| {
                children.iter().find_map(|&child| {
                    self.element(child).and_then(|(_, child_attrs, _)| {
                        Self::attr(child_attrs, "class").and_then(language_from_class)
                    })
                })
            });
        // Defense in depth: the language token is a bare identifier.
        if let Some(value) = lang.take() {
            let cleaned: String = value
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            lang = if cleaned.is_empty() {
                None
            } else {
                Some(cleaned)
            };
        }
        let mut text = String::new();
        for &child in children {
            self.text_content(child, &mut text);
        }
        Block::code_block(lang.as_deref(), text)
    }

    /// `ul`/`ol` → list. Stray non-`li` content becomes an implicit item
    /// instead of being dropped (audit L3).
    fn list_block(&self, handle: Handle, depth: usize) -> Block {
        let Some((tag, attrs, children)) = self.element(handle) else {
            return Block::List(List::bullet(Vec::new()));
        };
        let children = children.to_vec();
        let ordered = tag == "ol";
        let start = Self::attr(attrs, "start")
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(1);
        let mut items: Vec<ListItem> = Vec::new();
        let mut stray: Vec<Handle> = Vec::new();
        for child in children {
            let is_li = matches!(
                &self.nodes[child].kind,
                MiniKind::Element { name, .. } if name == "li"
            );
            if is_li {
                self.flush_stray(&mut stray, &mut items, depth);
                let item_children = self.children(child).to_vec();
                let blocks = self.convert_blocks(&item_children, depth + 1);
                items.push(ListItem { blocks });
            } else {
                stray.push(child);
            }
        }
        self.flush_stray(&mut stray, &mut items, depth);
        if ordered {
            Block::List(List::ordered(start, items))
        } else {
            Block::List(List::bullet(items))
        }
    }

    /// Stray non-`li` list content becomes an implicit item (audit L3);
    /// all-whitespace strays produce no item.
    fn flush_stray(&self, stray: &mut Vec<Handle>, items: &mut Vec<ListItem>, depth: usize) {
        if stray.is_empty() {
            return;
        }
        let taken = std::mem::take(stray);
        let blocks = self.convert_blocks(&taken, depth);
        if !blocks.is_empty() {
            items.push(ListItem { blocks });
        }
    }

    /// `table` → table with per-row header flags from the source section
    /// (audit L10) and colspan/rowspan preserved (Fase 5 cell map basis).
    fn table_block(&self, handle: Handle, depth: usize) -> Table {
        let Some((_, _, children)) = self.element(handle) else {
            return Table::default();
        };
        let children = children.to_vec();
        let mut rows: Vec<Row> = Vec::new();
        for child in children {
            if let Some((tag, _, section_children)) = self.element(child) {
                match tag {
                    "thead" | "tbody" | "tfoot" => {
                        let header = tag == "thead";
                        for &row_handle in section_children {
                            if let Some(("tr", _, row_children)) = self.element(row_handle) {
                                let row_children = row_children.to_vec();
                                rows.push(self.row_block(&row_children, header, depth + 1));
                            }
                        }
                    }
                    "tr" => rows.push(self.row_block(section_children, false, depth + 1)),
                    // caption/colgroup/col and stray content: presentational,
                    // not modeled (documented degradation).
                    _ => {}
                }
            }
        }
        Table::new(rows)
    }

    fn row_block(&self, children: &[Handle], header: bool, depth: usize) -> Row {
        let mut cells: Vec<Cell> = Vec::new();
        for &child in children {
            if let Some((tag, attrs, block_children)) = self.element(child) {
                if tag != "td" && tag != "th" {
                    continue;
                }
                let colspan = Self::attr(attrs, "colspan")
                    .and_then(|value| value.trim().parse::<u32>().ok())
                    .map(|value| value.min(u16::MAX as u32) as u16)
                    .unwrap_or(1);
                let rowspan = Self::attr(attrs, "rowspan")
                    .and_then(|value| value.trim().parse::<u32>().ok())
                    .map(|value| value.min(u16::MAX as u32) as u16)
                    .unwrap_or(1);
                let blocks = self.convert_blocks(block_children, depth + 1);
                cells.push(Cell {
                    blocks,
                    colspan,
                    rowspan,
                    header: tag == "th",
                });
            }
        }
        if header {
            Row::header_row(cells)
        } else {
            Row::body_row(cells)
        }
    }
}

/// Extract a `language-*` token from a class attribute value.
fn language_from_class(class: &str) -> Option<String> {
    class.split_whitespace().find_map(|token| {
        token
            .strip_prefix("language-")
            .filter(|lang| !lang.is_empty())
            .map(str::to_string)
    })
}

/// Whether a node kind is block-like for the unknown-tag degradation split.
fn is_any_block_like(kind: &MiniKind) -> bool {
    match kind {
        MiniKind::Element { name, .. } => {
            is_block_tag(name)
                || matches!(
                    name.as_str(),
                    "table" | "thead" | "tbody" | "tfoot" | "tr" | "td" | "th"
                )
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests;
