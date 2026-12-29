use crate::copy_button::CopyButton;
use dioxus::prelude::*;

/// Categoria sintattica del token evidenziato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntaxTokenKind {
    Keyword,
    Function,
    Type,
    String,
    Comment,
    Number,
    Operator,
    Plain,
}

impl SyntaxTokenKind {
    /// Ritorna la classe CSS associata al tipo di token.
    #[must_use]
    pub const fn class_name(&self) -> &'static str {
        match self {
            Self::Keyword => "sd-token-keyword",
            Self::Function => "sd-token-fn",
            Self::Type => "sd-token-type",
            Self::String => "sd-token-string",
            Self::Comment => "sd-token-comment",
            Self::Number => "sd-token-number",
            Self::Operator => "sd-token-operator",
            Self::Plain => "sd-token-plain",
        }
    }
}

/// Token sintattico analizzato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxToken {
    pub kind: SyntaxTokenKind,
    pub text: String,
}

const RUST_KEYWORDS: &[&str] = &[
    "pub",
    "fn",
    "let",
    "mut",
    "const",
    "static",
    "struct",
    "enum",
    "impl",
    "trait",
    "type",
    "match",
    "if",
    "else",
    "for",
    "in",
    "while",
    "loop",
    "return",
    "use",
    "mod",
    "as",
    "async",
    "await",
    "move",
    "where",
    "self",
    "Self",
    "rsx",
    "component",
];

const JS_KEYWORDS: &[&str] = &[
    "const", "let", "var", "function", "return", "if", "else", "for", "while", "import", "export",
    "from", "default", "class", "async", "await", "new", "this", "typeof",
];

const PY_KEYWORDS: &[&str] = &[
    "def", "class", "return", "if", "elif", "else", "for", "while", "import", "from", "as", "try",
    "except", "with", "async", "await", "self",
];

fn is_keyword_for_lang(word: &str, lower_lang: &str) -> bool {
    let is_rust = lower_lang.contains("rust") || lower_lang == "rs";
    let is_js = lower_lang.contains("js") || lower_lang.contains("ts");
    let is_py = lower_lang.contains("py");

    (is_rust && RUST_KEYWORDS.contains(&word))
        || (is_js && JS_KEYWORDS.contains(&word))
        || (is_py && PY_KEYWORDS.contains(&word))
}

/// Linguaggi in cui il carattere `#` inizia un commento di riga.
///
/// Il confronto è fatto per uguaglianza esatta (minuscolo) per evitare
/// falsi positivi da controlli a substring (es. `"r"` matcherebbe `"rust"`).
const HASH_COMMENT_LANGS: &[&str] = &[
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
    "r",
    "make",
    "makefile",
    "nim",
    "tcl",
    "cmake",
    "properties",
    "apache",
    "nginx",
    "gitconfig",
];

/// Ritorna `true` se le righe che iniziano con `#` sono commenti nel dato
/// linguaggio. Per gli altri linguaggi (Rust, JavaScript, TypeScript, ...)
/// `#` non è un marcatore di commento: in Rust ad esempio iniziano gli
/// attributi `#[...]` / `#![...]`.
fn hash_is_comment_for_lang(lower_lang: &str) -> bool {
    HASH_COMMENT_LANGS.contains(&lower_lang)
}

fn scan_string_literal(chars: &[char], start: usize) -> (String, usize) {
    let quote = chars[start];
    let mut s = String::new();
    s.push(quote);
    let mut i = start + 1;
    let len = chars.len();

    while i < len {
        let c = chars[i];
        s.push(c);
        if c == quote {
            let mut backslashes = 0;
            let mut b = i;
            while b > 0 && chars[b - 1] == '\\' {
                backslashes += 1;
                b -= 1;
            }
            if backslashes % 2 == 0 {
                i += 1;
                break;
            }
        }
        i += 1;
    }

    (s, i)
}

/// Tokenizer sintattico leggero a zero dipendenze per linguaggi comuni.
#[must_use]
pub fn tokenize_line(line: &str, lang: &str) -> Vec<SyntaxToken> {
    let lower_lang = lang.to_lowercase();
    let mut tokens = Vec::new();

    // Rileva commenti riga intera (regole specifiche del linguaggio):
    // `//` vale per i linguaggi a slash-comment; `#` solo per i linguaggi
    // che lo prevedono (Python, Bash, YAML, ...). In Rust una riga `#[...]`
    // e un attributo, non un commento (issue #161).
    let trimmed = line.trim_start();
    if trimmed.starts_with("//")
        || (trimmed.starts_with('#') && hash_is_comment_for_lang(&lower_lang))
    {
        tokens.push(SyntaxToken {
            kind: SyntaxTokenKind::Comment,
            text: line.to_string(),
        });
        return tokens;
    }

    let chars: Vec<char> = line.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        let ch = chars[i];

        if ch == '"' || ch == '\'' || ch == '`' {
            let (text, next_i) = scan_string_literal(&chars, i);
            tokens.push(SyntaxToken {
                kind: SyntaxTokenKind::String,
                text,
            });
            i = next_i;
            continue;
        }

        if ch == '/' && i + 1 < len && chars[i + 1] == '/' {
            let comment_text: String = chars[i..].iter().collect();
            tokens.push(SyntaxToken {
                kind: SyntaxTokenKind::Comment,
                text: comment_text,
            });
            break;
        }

        if ch.is_ascii_digit() && (i == 0 || !chars[i - 1].is_alphanumeric()) {
            let mut num = String::new();
            while i < len && (chars[i].is_ascii_digit() || chars[i] == '.' || chars[i] == '_') {
                num.push(chars[i]);
                i += 1;
            }
            tokens.push(SyntaxToken {
                kind: SyntaxTokenKind::Number,
                text: num,
            });
            continue;
        }

        if ch.is_alphabetic() || ch == '_' {
            let mut word = String::new();
            while i < len && (chars[i].is_alphanumeric() || chars[i] == '_') {
                word.push(chars[i]);
                i += 1;
            }

            let kind = if is_keyword_for_lang(&word, &lower_lang) {
                SyntaxTokenKind::Keyword
            } else if word.chars().next().is_some_and(|c| c.is_uppercase()) {
                SyntaxTokenKind::Type
            } else if i < len && chars[i] == '(' {
                SyntaxTokenKind::Function
            } else {
                SyntaxTokenKind::Plain
            };

            tokens.push(SyntaxToken { kind, text: word });
            continue;
        }

        if "=+-*/<>!&|:;,.(){}[]".contains(ch) {
            tokens.push(SyntaxToken {
                kind: SyntaxTokenKind::Operator,
                text: ch.to_string(),
            });
            i += 1;
            continue;
        }

        tokens.push(SyntaxToken {
            kind: SyntaxTokenKind::Plain,
            text: ch.to_string(),
        });
        i += 1;
    }

    tokens
}

#[must_use]
fn code_block_root_class(extra_class: &str) -> String {
    format!("sd-code-block {extra_class}").trim().to_string()
}

#[must_use]
fn code_line_class(is_highlighted: bool) -> &'static str {
    if is_highlighted {
        "sd-code-line sd-code-line--highlighted"
    } else {
        "sd-code-line"
    }
}

#[must_use]
fn code_display_title(filename: Option<&str>, language: &str) -> String {
    match filename {
        Some(name) => name.to_string(),
        None => language.to_uppercase(),
    }
}

/// Source code display block with multi-language syntax highlighting,
/// line numbering, language badge, and clipboard copy button.
#[component]
pub fn CodeBlock(
    /// Source code to display and highlight.
    #[props(default)]
    code: String,
    /// Programming language for the tokenizer (e.g., "rust", "rsx", "javascript", "python", "json", "bash").
    #[props(default = "rust".to_string(), into)]
    language: String,
    /// Optional filename displayed in the top bar (e.g., "main.rs").
    #[props(default)]
    filename: Option<String>,
    /// Whether to show line numbers along the left margin. Defaults to true.
    #[props(default = true)]
    with_line_numbers: bool,
    /// Whether to include the quick copy-to-clipboard button. Defaults to true.
    #[props(default = true)]
    with_copy_button: bool,
    /// Line numbers (1-indexed) to visually highlight with a luminous accent.
    #[props(default)]
    highlight_lines: Vec<usize>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let lines: Vec<&str> = code.lines().collect();
    let root_class = code_block_root_class(&class);
    let display_title = code_display_title(filename.as_deref(), &language);

    rsx! {
        div { class: "{root_class}",
            // Barra superiore del blocco codice
            div { class: "sd-code-block-header",
                div { class: "sd-code-block-title-group",
                    span { class: "sd-code-block-lang-badge", "{display_title}" }
                }
                if with_copy_button {
                    div { class: "sd-code-block-actions",
                        CopyButton {
                            value: code.clone(),
                            label: Some("Copy".to_string()),
                        }
                    }
                }
            }

            // Area codice preformattata con righe
            div { class: "sd-code-block-body",
                pre { class: "sd-code-pre",
                    code { class: "sd-code-content",
                        for (idx, line_str) in lines.iter().enumerate() {
                            {
                                let line_num = idx + 1;
                                let line_class = code_line_class(highlight_lines.contains(&line_num));
                                let tokens = tokenize_line(line_str, &language);

                                rsx! {
                                    div { key: "{line_num}", class: "{line_class}",
                                        if with_line_numbers {
                                            span { class: "sd-code-line-number", "{line_num}" }
                                        }
                                        span { class: "sd-code-line-text",
                                            if tokens.is_empty() {
                                                " "
                                            } else {
                                                for (t_idx, token) in tokens.iter().enumerate() {
                                                    span {
                                                        key: "{t_idx}",
                                                        class: "{token.kind.class_name()}",
                                                        "{token.text}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Component equivalent to [`CodeBlock`].
#[component]
pub fn CodeHighlight(
    /// Source code to display and highlight.
    #[props(default)]
    code: String,
    /// Programming language for the tokenizer. Defaults to "rust".
    #[props(default = "rust".to_string(), into)]
    language: String,
    /// Optional filename displayed in the top bar.
    #[props(default)]
    filename: Option<String>,
    /// Whether to show line numbers along the left margin. Defaults to true.
    #[props(default = true)]
    with_line_numbers: bool,
    /// Whether to include the quick copy-to-clipboard button. Defaults to true.
    #[props(default = true)]
    with_copy_button: bool,
    /// Line numbers (1-indexed) to visually highlight with a luminous accent.
    #[props(default)]
    highlight_lines: Vec<usize>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    rsx! {
        CodeBlock {
            code,
            language,
            filename,
            with_line_numbers,
            with_copy_button,
            highlight_lines,
            class,
        }
    }
}
