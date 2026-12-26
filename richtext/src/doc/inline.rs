//! Inline (span-level) content of the document tree.
//!
//! Representation decision (report §B1): inline content is an enum of typed
//! inline nodes — `Text { text, marks }`, `HardBreak`, `Link`, `Image` —
//! following ProseMirror's node model rather than a flat `Vec<(String, Marks)>`
//! span list. Rationale:
//!
//! - Formatting is *structure*: `**bold**` and `*italic*` stop being the same
//!   bytes in a string (root cause of audit findings M2/L1/L5/L6).
//! - Links nest content (a link contains marked text inside it), which a flat
//!   span list cannot express without an extra "inside link" flag per span.
//! - Hard breaks and images are real nodes for the serializer and the future
//!   StepMap position layer (report §B2), not marker characters.
//!
//! A flat span view is still available via [`collect_spans`] for the phases
//! that only care about `(text, marks)` runs (input rules, mark toggling).

use super::marks::Marks;

/// One inline node: text with marks, a hard break, a link, or an image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inline {
    /// A run of text carrying inline formatting marks.
    Text {
        /// The literal text content.
        text: String,
        /// Formatting marks applied to this run.
        marks: Marks,
    },
    /// A forced line break (`<br>` / backslash-newline in markdown).
    HardBreak,
    /// A hyperlink; its content is itself marked inline text.
    Link {
        /// Target URL. Sanitization is the I/O layer's job (report §B4),
        /// not the model's.
        href: String,
        /// Inline content inside the link.
        content: Vec<Inline>,
    },
    /// An image reference.
    Image {
        /// Image source URL.
        src: String,
        /// Alternative text.
        alt: String,
    },
}

impl Inline {
    /// Plain text with no marks.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text {
            text: text.into(),
            marks: Marks::NONE,
        }
    }

    /// Text with the given marks.
    #[must_use]
    pub fn marked(text: impl Into<String>, marks: Marks) -> Self {
        Self::Text {
            text: text.into(),
            marks,
        }
    }

    /// A link wrapping the given inline content.
    #[must_use]
    pub fn link(href: impl Into<String>, content: Vec<Inline>) -> Self {
        Self::Link {
            href: href.into(),
            content,
        }
    }

    /// An image with source and alternative text.
    #[must_use]
    pub fn image(src: impl Into<String>, alt: impl Into<String>) -> Self {
        Self::Image {
            src: src.into(),
            alt: alt.into(),
        }
    }

    /// Whether this node is a hard break.
    #[must_use]
    pub fn is_hard_break(&self) -> bool {
        matches!(self, Self::HardBreak)
    }

    /// The marks of a [`Inline::Text`] node, or [`Marks::NONE`] for any
    /// other node kind.
    #[must_use]
    pub fn marks(&self) -> Marks {
        match self {
            Self::Text { marks, .. } => *marks,
            _ => Marks::NONE,
        }
    }

    /// Append the plain-text projection of this node to `out`.
    ///
    /// Projection rules (documented for the later serializer, report §B5):
    /// hard breaks become `\n`, links contribute their inner content, images
    /// contribute their alt text.
    pub fn append_text(&self, out: &mut String) {
        match self {
            Self::Text { text, .. } => out.push_str(text),
            Self::HardBreak => out.push('\n'),
            Self::Link { content, .. } => {
                for inline in content {
                    inline.append_text(out);
                }
            }
            Self::Image { alt, .. } => out.push_str(alt),
        }
    }

    /// The plain-text projection of this node (see [`Inline::append_text`]).
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        self.append_text(&mut out);
        out
    }
}

/// A borrowed `(text, marks)` run of inline content.
///
/// The flat view the analysis recommends exposing *on top of* the node tree
/// (report §B1): phases that only need marked runs consume spans, while the
/// tree stays the source of truth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span<'a> {
    /// Borrowed text of the run.
    pub text: &'a str,
    /// Marks carried by the run.
    pub marks: Marks,
}

/// Collect `(text, marks)` runs from `inlines` into `out`, in document order.
///
/// Only [`Inline::Text`] nodes produce spans (hard breaks and images do not);
/// link content is flattened in place, keeping each inner run's own marks.
/// Adjacent runs with equal marks are *not* merged here — run coalescing
/// belongs to the serializer/input-rule phases (Fase 3/5) where the exact
/// merge policy is decided.
pub fn collect_spans<'a>(inlines: &'a [Inline], out: &mut Vec<Span<'a>>) {
    for inline in inlines {
        match inline {
            Inline::Text { text, marks } => {
                if !text.is_empty() {
                    out.push(Span {
                        text,
                        marks: *marks,
                    });
                }
            }
            Inline::HardBreak | Inline::Image { .. } => {}
            Inline::Link { content, .. } => collect_spans(content, out),
        }
    }
}

/// Convenience wrapper around [`collect_spans`] returning a fresh vector.
#[must_use]
pub fn inline_spans(inlines: &[Inline]) -> Vec<Span<'_>> {
    let mut spans = Vec::new();
    collect_spans(inlines, &mut spans);
    spans
}

#[cfg(test)]
mod tests {
    use super::{inline_spans, Inline, Marks, Span};

    #[test]
    fn text_nodes_carry_marks() {
        let bold = Inline::marked("hi", Marks::BOLD);
        assert_eq!(bold.marks(), Marks::BOLD);
        assert_eq!(
            bold,
            Inline::Text {
                text: "hi".into(),
                marks: Marks::BOLD
            }
        );
        assert_eq!(Inline::text("hi").marks(), Marks::NONE);
    }

    #[test]
    fn text_projection_of_each_kind() {
        assert_eq!(Inline::text("abc").to_text(), "abc");
        assert_eq!(Inline::HardBreak.to_text(), "\n");
        assert_eq!(
            Inline::link("https://x", vec![Inline::marked("link", Marks::ITALIC)]).to_text(),
            "link"
        );
        assert_eq!(Inline::image("a.png", "Alt text").to_text(), "Alt text");
    }

    #[test]
    fn spans_round_trip_marks() {
        let inlines = vec![
            Inline::text("plain "),
            Inline::marked("bold", Marks::BOLD),
            Inline::HardBreak,
            Inline::link("https://x", vec![Inline::marked("inner", Marks::CODE)]),
            Inline::image("a.png", "alt"),
        ];
        let spans = inline_spans(&inlines);
        assert_eq!(
            spans,
            vec![
                Span {
                    text: "plain ",
                    marks: Marks::NONE
                },
                Span {
                    text: "bold",
                    marks: Marks::BOLD
                },
                Span {
                    text: "inner",
                    marks: Marks::CODE
                },
            ]
        );
        // Marks survive the flat view unchanged (round trip).
        assert_eq!(spans[1].marks.toggle(Marks::BOLD), Marks::NONE);
    }

    #[test]
    fn equality_is_structural() {
        let a = Inline::link("https://x", vec![Inline::marked("t", Marks::BOLD)]);
        let b = Inline::link("https://x", vec![Inline::marked("t", Marks::BOLD)]);
        let c = Inline::link("https://y", vec![Inline::marked("t", Marks::BOLD)]);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
