let editor_value = use_signal(|| "# Title".to_string());

// Default toolbar includes Bold, Italic, Underline, Strikethrough, Highlight,
// ClearFormat, H1-H3, Blockquote, Bullet/Ordered Lists, CodeBlock, Table, Link, Image
// plus WYSIWYG / Markdown / Split mode switcher with bidirectional Markdown sync.
RichTextEditor {
    value: editor_value,
    placeholder: "Write documentation...".to_string(),
    sticky_toolbar: true,
    mode: RichTextMode::Split,
}
