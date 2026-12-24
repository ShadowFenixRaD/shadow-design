//! Small accessibility/interpolation helpers shared by canvas components.

/// Escapes `s` for safe interpolation into double-quoted JavaScript string
/// literals and inline attributes. Escapes backslash, quotes, newlines, `<`,
/// `>`, and `&` to prevent script-tag and attribute breakout.
#[must_use]
pub fn js_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '<' => out.push_str("\\u003C"),
            '>' => out.push_str("\\u003E"),
            '&' => out.push_str("\\u0026"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::js_string;

    #[test]
    fn escapes_dangerous_characters() {
        assert_eq!(js_string(r"a\b"), r"a\\b");
        assert_eq!(js_string(r#"say "hi""#), r#"say \"hi\""#);
        assert_eq!(js_string("line1\nline2"), r"line1\nline2");
        assert_eq!(js_string("a\r\nb"), r"a\r\nb");
        assert_eq!(js_string("<script>"), r"\u003Cscript\u003E");
        assert_eq!(js_string("a&b"), r"a\u0026b");
    }

    #[test]
    fn passes_plain_text_through() {
        assert_eq!(js_string("node-42 ok"), "node-42 ok");
        assert_eq!(js_string(""), "");
    }
}
