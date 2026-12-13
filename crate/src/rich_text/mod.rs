//! Rich text editor (`RichTextEditor`) with WYSIWYG, Markdown, and Split modes.

pub(crate) mod editor;
pub(crate) mod html;
pub(crate) mod logic;
pub(crate) mod markdown;
pub(crate) mod toolbar;
pub(crate) mod types;

pub use editor::*;
pub use html::html_to_markdown;
pub use logic::sanitize_url;
pub use markdown::markdown_to_html;
pub use toolbar::*;
pub use types::{RichTextCommand, RichTextMode};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_markdown_to_html_headings_and_inline() {
        let md = "# Title\nText with **bold** and *italic*.";
        let html = markdown_to_html(md);
        assert!(html.contains("<h1>Title</h1>"));
        assert!(html.contains("<strong>bold</strong>"));
        assert!(html.contains("<em>italic</em>"));
    }

    #[test]
    fn test_html_to_markdown_conversion() {
        let html = "<h1>Title</h1><p>Text <b>strong</b> and <i>slanted</i>.</p>";
        let md = html_to_markdown(html);
        assert!(md.contains("# Title"));
        assert!(md.contains("**strong**"));
        assert!(md.contains("*slanted*"));
    }

    #[test]
    fn test_roundtrip_paragraphs_no_newline_bloat() {
        let md = "First line\nSecond line";
        let html1 = markdown_to_html(md);
        let md1 = html_to_markdown(&html1);
        assert_eq!(md1, md);
        let html2 = markdown_to_html(&md1);
        let md2 = html_to_markdown(&html2);
        assert_eq!(md2, md);
    }

    #[test]
    fn test_roundtrip_blank_line_preserved_without_duplication() {
        let md = "Paragraph 1\n\nParagraph 2";
        let html1 = markdown_to_html(md);
        let md1 = html_to_markdown(&html1);
        assert_eq!(md1, md);
        let html2 = markdown_to_html(&md1);
        let md2 = html_to_markdown(&html2);
        assert_eq!(md2, md);
    }

    #[test]
    fn test_html_to_markdown_div_br_and_nbsp() {
        let html = "<div>First&nbsp;line</div><div>Second<br>Third</div>";
        let md = html_to_markdown(html);
        assert_eq!(md, "First line\nSecond\nThird");
    }
}
