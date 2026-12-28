//! Sanitization policy for the HTML I/O pipeline (issue #167, Fase 3).
//!
//! This is the permanent, tested policy layer that replaces the old 20-line
//! heuristic (audit H1 / issue #106): a tag/attribute **allowlist** plus
//! [`normalize_url`], which implements the Issue-1 URL rule for good.
//!
//! # Design
//!
//! - **Allowlist, not denylist.** Only [`ALLOWED_ELEMENTS`] survive import,
//!   and only the attributes listed in [`allowed_attrs`] for that element.
//!   Everything else is dropped: unknown elements are unwrapped (their text
//!   content degrades to plain text, report §B4) and elements in
//!   [`DROPPED_ELEMENTS`] are removed *with their content* (`<script>`,
//!   `<style>`, `<iframe>`, form controls, …). Event-handler attributes
//!   (`on*`) are neutralized structurally: they are not on any allowlist,
//!   so no `on*` attribute can ever reach the document model.
//! - **URL rule ([`normalize_url`])** — the Issue-1 (#106) rule, permanent:
//!   strip C0/C1/control characters and ASCII whitespace (browsers ignore
//!   them inside schemes), map `\` to `/` (browsers treat it like `/`, so
//!   `/\evil.com` is protocol-relative), then allow only `http://`,
//!   `https://`, `mailto:`, root-relative `/path` (never `//` or `/\`), and
//!   `#fragment`. Everything else — `javascript:`, `data:`, `vbscript:`,
//!   `//host`, … — normalizes to the empty string (neutralized). This is a
//!   superset check of the old `sanitize_url`: `data:` URLs are rejected
//!   here per the issue's bypass table.
//! - **Enforcement points.** Sanitization is *not* an opt-in step: the HTML
//!   importer ([`html_to_doc`](crate::html_to_doc)) applies this policy
//!   inside its pipeline, and the HTML emitter
//!   ([`doc_to_html`](crate::doc_to_html)) re-checks every URL it writes
//!   (defense in depth, and it makes hand-built `Doc` values safe to
//!   export).
//!
//! The legacy [`sanitize_url`](crate::sanitize_url) public API delegates to
//! [`normalize_url`], so there is exactly one URL policy in the crate.

/// Elements whose content the document model can represent.
///
/// Anything outside this list is either unwrapped (text content preserved)
/// or dropped with its content (see [`DROPPED_ELEMENTS`]).
pub const ALLOWED_ELEMENTS: &[&str] = &[
    // Inline / phrasing content.
    "a",
    "b",
    "br",
    "code",
    "del",
    "em",
    "i",
    "img",
    "ins",
    "mark",
    "s",
    "strike",
    "strong",
    "u",
    // Block content.
    "blockquote",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "li",
    "ol",
    "p",
    "pre",
    "ul",
    // Tables.
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "tr",
];

/// Elements removed **together with their subtree** (their text content is
/// not document content).
///
/// Raw-text/scriptable elements (`script`, `style`, `title`, …) must not
/// leak their source as text; form/network elements cannot be represented
/// and are interactive attack surface (`iframe`, `object`, `embed`, `form`,
/// `input`, …); `svg`/`math` carry their own scripting semantics.
pub const DROPPED_ELEMENTS: &[&str] = &[
    "applet", "audio", "base", "canvas", "embed", "form", "frame", "frameset", "head", "iframe",
    "input", "link", "math", "meta", "noscript", "object", "param", "script", "select", "source",
    "style", "svg", "template", "textarea", "title", "track", "video",
];

/// The attributes an allowed element may carry into the document model.
///
/// The allowlist is deliberately minimal: it covers exactly what the
/// document model can represent (link targets, image references, table
/// spans, list start). No `class`, `style`, `id`, or any `on*`
/// event-handler attribute is ever allowed, so the import pipeline can
/// never carry them into a [`Doc`](crate::doc::Doc).
///
/// [`Doc`]: crate::doc::Doc
#[must_use]
pub fn allowed_attrs(tag: &str) -> &'static [&'static str] {
    match tag {
        "a" => &["href"],
        "img" => &["src", "alt"],
        "ol" => &["start"],
        "td" | "th" => &["colspan", "rowspan"],
        _ => &[],
    }
}

/// Whether a URL survives the sanitization policy (see the
/// [module docs](self) for the exact rule).
///
/// Returns the URL trimmed, or the empty string when it uses an unsafe or
/// unrecognized scheme (`javascript:`, `data:`, `vbscript:`, …), is
/// protocol-relative (`//host`, `/\host`) or is obfuscated with control
/// characters. This is the Issue-1 (#106) rule, applied on every URL the
/// HTML pipeline reads or writes.
#[must_use]
pub fn normalize_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    // Normalize for the safety check: drop whitespace/control characters
    // (which browsers ignore inside schemes; `is_control` also covers the
    // C1 range, which `is_ascii_control` misses), map backslashes to forward
    // slashes (browsers treat `\` like `/` in URLs, so `/\evil.com` and
    // `\/\evil.com` are protocol-relative), then lowercase.
    let normalized: String = trimmed
        .chars()
        .filter(|c| !c.is_ascii_control() && !c.is_whitespace() && !c.is_control())
        .map(|c| if c == '\\' { '/' } else { c })
        .flat_map(char::to_lowercase)
        .collect();

    if normalized.starts_with("http://")
        || normalized.starts_with("https://")
        || normalized.starts_with("mailto:")
        || (normalized.starts_with('/') && !normalized.starts_with("//"))
        || normalized.starts_with('#')
    {
        trimmed.to_string()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- The issue's ammonia-style bypass table (named tests, acceptance) ---

    #[test]
    fn javascript_urls_are_neutralized() {
        for url in [
            "javascript:alert(1)",
            "JaVaScRiPt:alert(1)",
            "  javascript:alert(1)",
            "java\tscript:alert(1)",
            "java\nscript:alert(1)",
            "java\x00script:alert(1)",
            "java\x01script:alert(1)",
            // DEL (0x7f) is an ASCII control char.
            "java\x7fscript:alert(1)",
        ] {
            assert!(normalize_url(url).is_empty(), "must not pass: {url:?}");
        }
        assert!(normalize_url("javascript:alert(1)").is_empty());
        assert!(normalize_url("JaVaScRiPt:alert(1)").is_empty());
        assert!(normalize_url("java\tscript:alert(1)").is_empty());
        assert!(normalize_url("java\x00script:alert(1)").is_empty());
        assert!(normalize_url("java\x07cript:alert(1)").is_empty());
    }

    #[test]
    fn data_and_other_script_schemes_are_neutralized() {
        for url in [
            "data:text/html,<script>alert(1)</script>",
            "DATA:image/png;base64,AAAA",
            "vbscript:msgbox(1)",
            "file:///etc/passwd",
            "blob:https://evil.com/x",
        ] {
            assert!(normalize_url(url).is_empty(), "must not pass: {url:?}");
        }
    }

    #[test]
    fn protocol_relative_and_backslash_urls_are_neutralized() {
        // Issue-1 (#106 / audit H1) regressions, permanent here.
        for url in [
            "//evil.com",
            "/\\evil.com",
            "\\\\evil.com",
            "/\\/evil.com",
            "\\/\\/evil.com",
            "/ /evil.com",
        ] {
            assert!(normalize_url(url).is_empty(), "must not pass: {url:?}");
        }
        // A literal control char (tab) after the slash normalizes into a
        // protocol-relative shape and is rejected too.
        assert!(normalize_url("/\t/evil.com").is_empty());
    }

    #[test]
    fn legitimate_urls_pass_unchanged() {
        for url in [
            "https://example.com",
            "http://example.com/a?b=c",
            "HTTPS://Example.com/x",
            "mailto:a@b.com",
            "/local/path",
            "/path?q=1",
            "#anchor",
            // Percent-encoded characters are not decoded during URL parsing:
            // `/%09/evil.com` stays a root-relative path (the Issue-1 rule
            // rejects the shapes that *become* protocol-relative after the
            // control-char/backslash normalization above, e.g. `/\t/evil.com`).
            "/%09/evil.com",
        ] {
            assert_eq!(normalize_url(url), url, "must pass: {url:?}");
        }
        // Trimming applies, the interior is untouched.
        assert_eq!(
            normalize_url("  https://example.com  "),
            "https://example.com"
        );
    }

    // --- Allowlist policy ---

    #[test]
    fn allowed_elements_cover_the_document_model() {
        for tag in [
            "p",
            "h1",
            "h6",
            "blockquote",
            "pre",
            "ul",
            "ol",
            "li",
            "a",
            "img",
            "br",
        ] {
            assert!(ALLOWED_ELEMENTS.contains(&tag), "missing: {tag}");
        }
        for tag in ["table", "thead", "tbody", "tfoot", "tr", "td", "th"] {
            assert!(ALLOWED_ELEMENTS.contains(&tag), "missing: {tag}");
        }
    }

    #[test]
    fn dangerous_elements_are_dropped_with_content() {
        for tag in [
            "script", "style", "iframe", "object", "embed", "form", "input", "svg",
        ] {
            assert!(DROPPED_ELEMENTS.contains(&tag), "must drop: {tag}");
            assert!(
                !ALLOWED_ELEMENTS.contains(&tag),
                "drop-list element also allowed: {tag}"
            );
        }
    }

    #[test]
    fn attribute_allowlist_excludes_event_handlers_and_style() {
        // No tag allows any on* attribute, class, or style.
        for tag in ALLOWED_ELEMENTS {
            for attr in allowed_attrs(tag) {
                assert!(
                    !attr.starts_with("on"),
                    "event-handler attribute allowed on {tag}: {attr}"
                );
            }
            assert!(!allowed_attrs(tag).contains(&"style"));
            assert!(!allowed_attrs(tag).contains(&"class"));
        }
        assert_eq!(allowed_attrs("a"), &["href"]);
        assert_eq!(allowed_attrs("img"), &["src", "alt"]);
        assert_eq!(allowed_attrs("ol"), &["start"]);
        assert_eq!(allowed_attrs("td"), &["colspan", "rowspan"]);
        assert_eq!(allowed_attrs("th"), &["colspan", "rowspan"]);
        assert!(allowed_attrs("p").is_empty());
        // Unknown/dropped tags never carry attributes.
        assert!(allowed_attrs("script").is_empty());
        assert!(allowed_attrs("div").is_empty());
    }
}
