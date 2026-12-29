#![cfg(feature = "all")]

//! Regression tests for issue #161: the CodeBlock tokenizer must only treat
//! lines starting with `#` as comments in languages where `#` actually is a
//! comment marker. Before the fix every line starting with `#` became a
//! `Comment` token in every language, so Rust attributes (`#[derive(...)]`,
//! `#![allow(...)]`) rendered with the comment class (`sd-token-comment`).

use shadow_design::code_highlight::{tokenize_line, SyntaxTokenKind};

/// Kind of the first token of a tokenized line (Plain when empty).
fn first_kind(line: &str, lang: &str) -> SyntaxTokenKind {
    tokenize_line(line, lang)
        .first()
        .map_or(SyntaxTokenKind::Plain, |t| t.kind)
}

#[test]
fn rust_attributes_are_not_comments() {
    for lang in ["rust", "rs", "RUST", "Rs"] {
        for line in [
            "#[derive(Debug, Clone)]",
            "#![allow(dead_code)]",
            "#[props(default)]",
            "#",
        ] {
            assert_ne!(
                first_kind(line, lang),
                SyntaxTokenKind::Comment,
                "line {line:?} must not be a comment for lang {lang:?}"
            );
        }
    }
}

#[test]
fn rust_attribute_line_is_not_collapsed_into_single_comment_token() {
    let tokens = tokenize_line("#[derive(Debug)]", "rust");
    assert!(
        tokens.len() > 1,
        "attribute line was collapsed into one token"
    );
    assert_ne!(tokens[0].kind, SyntaxTokenKind::Comment);
}

#[test]
fn hash_comments_still_detected_for_hash_languages() {
    for lang in [
        "python",
        "py",
        "python3",
        "ruby",
        "rb",
        "bash",
        "sh",
        "shell",
        "zsh",
        "fish",
        "yaml",
        "yml",
        "toml",
        "ini",
        "perl",
        "julia",
        "elixir",
        "dockerfile",
    ] {
        let tokens = tokenize_line("# a comment", lang);
        assert_eq!(
            tokens.len(),
            1,
            "lang {lang:?}: expected a single comment token"
        );
        assert_eq!(tokens[0].kind, SyntaxTokenKind::Comment, "lang {lang:?}");
    }
}

#[test]
fn hash_comment_detection_is_case_insensitive() {
    for lang in ["Python", "PYTHON", "Bash", "YAML", "Dockerfile"] {
        let tokens = tokenize_line("# a comment", lang);
        assert_eq!(
            tokens.len(),
            1,
            "lang {lang:?}: expected a single comment token"
        );
        assert_eq!(tokens[0].kind, SyntaxTokenKind::Comment, "lang {lang:?}");
    }
}

#[test]
fn bash_shebang_line_is_comment() {
    let tokens = tokenize_line("#!/usr/bin/env bash", "bash");
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].kind, SyntaxTokenKind::Comment);
}

#[test]
fn slash_comments_unaffected_by_language() {
    for lang in ["rust", "javascript", "typescript", "python", ""] {
        let tokens = tokenize_line("// comment", lang);
        assert_eq!(
            tokens.len(),
            1,
            "lang {lang:?}: expected a single comment token"
        );
        assert_eq!(tokens[0].kind, SyntaxTokenKind::Comment, "lang {lang:?}");
    }
}

#[test]
fn hash_is_not_comment_in_js_ts_or_unknown_languages() {
    // JS private class fields / unknown or empty language identifiers must
    // not produce false comment tokens from a leading `#`.
    for lang in ["javascript", "typescript", "js", "ts", "", "text"] {
        assert_ne!(
            first_kind("#count", lang),
            SyntaxTokenKind::Comment,
            "lang {lang:?}: leading '#' must not be a comment"
        );
    }
}

#[test]
fn indented_attribute_and_comment_lines() {
    // Leading whitespace must not change the language-specific decision.
    assert_ne!(
        first_kind("    #[derive(Debug)]", "rust"),
        SyntaxTokenKind::Comment
    );
    let tokens = tokenize_line("    # comment", "python");
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].kind, SyntaxTokenKind::Comment);
}
