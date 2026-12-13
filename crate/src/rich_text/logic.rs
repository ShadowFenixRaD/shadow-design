use crate::locale::Locale;

use super::types::{RichTextCommand, RichTextMode};

/// Validates and sanitizes a URL against safe schemes (`http://`, `https://`, `mailto:`, `/`, `#`).
/// Returns an empty string when the URL uses an unsafe or unrecognized scheme (e.g. `javascript:`).
#[must_use]
pub fn sanitize_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let normalized: String = trimmed
        .chars()
        .filter(|c| !c.is_ascii_control() && !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();

    if normalized.starts_with("http://")
        || normalized.starts_with("https://")
        || normalized.starts_with("mailto:")
        || (trimmed.starts_with('/') && !trimmed.starts_with("//"))
        || trimmed.starts_with('#')
    {
        trimmed.to_string()
    } else {
        String::new()
    }
}

/// Joins non-empty CSS class tokens with single spaces.
#[must_use]
pub(crate) fn join_classes(parts: &[&str]) -> String {
    parts
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[must_use]
pub(crate) fn rte_control_class(active: bool, disabled: bool) -> String {
    let active_cls = if active { "sd-rte__control--active" } else { "" };
    let disabled_cls = if disabled { "sd-rte__control--disabled" } else { "" };
    join_classes(&["sd-rte__control", active_cls, disabled_cls])
}

#[must_use]
pub(crate) fn rte_toolbar_class(sticky: bool) -> String {
    let sticky_cls = if sticky { "sticky top-0 z-layer-sticky" } else { "" };
    join_classes(&["sd-rte__toolbar", sticky_cls])
}

#[must_use]
pub(crate) fn rte_root_class(
    base_override: &str,
    radius_class: &str,
    glow_class: &str,
    class_modifiers: &str,
    extra: &str,
) -> String {
    join_classes(&[
        "sd-rte",
        base_override,
        radius_class,
        glow_class,
        class_modifiers,
        extra,
    ])
}

#[must_use]
pub(crate) fn rte_body_class(mode: RichTextMode) -> &'static str {
    if mode == RichTextMode::Split {
        "sd-rte__body sd-rte__body--split"
    } else {
        "sd-rte__body"
    }
}

#[must_use]
pub(crate) fn rte_mode_btn_class(is_active: bool) -> &'static str {
    if is_active {
        "sd-rte__mode-btn sd-rte__mode-btn--active"
    } else {
        "sd-rte__mode-btn"
    }
}

/// Computes updated markdown text and UTF-16 selection offsets for a Markdown toolbar action.
#[must_use]
pub(crate) fn compute_markdown_command_edit(
    cmd: &RichTextCommand,
    before: &str,
    selected: &str,
    after: &str,
    locale: &Locale,
) -> (String, usize, usize) {
    let replacement = cmd.apply_to_text_with_locale(selected, locale);
    let new_md = format!("{before}{replacement}{after}");
    let base_utf16 = before.encode_utf16().count();
    let repl_utf16 = replacement.encode_utf16().count();
    let (sel_start, sel_end) = if selected.is_empty() {
        let pos = base_utf16 + cmd.empty_selection_cursor_offset().min(repl_utf16);
        (pos, pos)
    } else {
        (base_utf16, base_utf16 + repl_utf16)
    };
    (new_md, sel_start, sel_end)
}

/// Builds the 6-element argument payload passed to the WYSIWYG command evaluator.
#[must_use]
pub(crate) fn build_wysiwyg_command_args(
    cmd: &RichTextCommand,
    el_id: String,
    locale: &Locale,
) -> [String; 6] {
    let cmd_kind = cmd.js_command_kind().to_string();
    match cmd {
        RichTextCommand::InsertLink => [
            el_id,
            cmd_kind,
            locale.rte_link_prompt.clone(),
            String::new(),
            String::new(),
            String::new(),
        ],
        RichTextCommand::InsertImage => [
            el_id,
            cmd_kind,
            locale.rte_image_prompt.clone(),
            String::new(),
            String::new(),
            String::new(),
        ],
        RichTextCommand::InsertTable => [
            el_id,
            cmd_kind,
            locale.rte_table_header_1.clone(),
            locale.rte_table_header_2.clone(),
            locale.rte_table_cell_1.clone(),
            locale.rte_table_cell_2.clone(),
        ],
        _ => [
            el_id,
            cmd_kind,
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ],
    }
}

pub(crate) const JS_ACTIVE_FORMATS_HELPER: &str = r#"
const queryActiveFormats = (el) => {
    const cmd = (name) => {
        try { return document.queryCommandState(name) ? '1' : '0'; } catch (_) { return '0'; }
    };
    let highlight = 0, h1 = 0, h2 = 0, h3 = 0, blockquote = 0, pre = 0;
    const sel = window.getSelection();
    let node = sel && sel.rangeCount > 0 ? sel.anchorNode : null;
    if (node && el.contains(node)) {
        while (node && node !== el) {
            if (node.nodeType === 1) {
                const tag = node.tagName.toLowerCase();
                if (tag === 'mark') highlight = 1;
                else if (tag === 'h1') h1 = 1;
                else if (tag === 'h2') h2 = 1;
                else if (tag === 'h3') h3 = 1;
                else if (tag === 'blockquote') blockquote = 1;
                else if (tag === 'pre') pre = 1;
            }
            node = node.parentNode;
        }
    }
    return (
        cmd('bold') +
        cmd('italic') +
        cmd('underline') +
        cmd('strikeThrough') +
        highlight +
        h1 +
        h2 +
        h3 +
        blockquote +
        cmd('insertUnorderedList') +
        cmd('insertOrderedList') +
        pre
    );
};
"#;

pub(crate) const JS_SYNC_HTML_SCRIPT: &str = r#"
const [id, html] = await dioxus.recv();
const el = document.getElementById(id);
if (el && el.innerHTML !== html) {
    el.innerHTML = html;
}
"#;

pub(crate) const JS_READ_SELECTION_SCRIPT: &str = r#"
const id = await dioxus.recv();
const ta = document.getElementById(id);
if (!ta) return null;
const start = ta.selectionStart ?? ta.value.length;
const end = ta.selectionEnd ?? ta.value.length;
return [
    ta.value.slice(0, start),
    ta.value.slice(start, end),
    ta.value.slice(end),
];
"#;

pub(crate) const JS_WRITE_SELECTION_SCRIPT: &str = r#"
const [id, text, selStart, selEnd] = await dioxus.recv();
const ta = document.getElementById(id);
if (ta) {
    ta.value = text;
    ta.focus();
    ta.setSelectionRange(selStart, selEnd);
}
"#;

pub(crate) fn wysiwyg_query_formats_script() -> String {
    format!(
        r#"
        {JS_ACTIVE_FORMATS_HELPER}
        const id = await dioxus.recv();
        const el = document.getElementById(id);
        if (!el) return "";
        return queryActiveFormats(el);
        "#
    )
}

pub(crate) fn wysiwyg_read_state_script() -> String {
    format!(
        r#"
        {JS_ACTIVE_FORMATS_HELPER}
        const id = await dioxus.recv();
        const el = document.getElementById(id);
        if (!el) return ["", ""];
        return [el.innerHTML || "", queryActiveFormats(el)];
        "#
    )
}

pub(crate) fn wysiwyg_exec_script() -> String {
    format!(
        r#"
        {JS_ACTIVE_FORMATS_HELPER}
        const isSafeUrl = (raw) => {{
            if (!raw) return null;
            const trimmed = raw.trim();
            if (!trimmed) return null;
            const normalized = trimmed.replace(/[\u0000-\u001F\u007F\s]+/g, '').toLowerCase();
            if (
                normalized.startsWith('http://') ||
                normalized.startsWith('https://') ||
                normalized.startsWith('mailto:') ||
                (trimmed.startsWith('/') && !trimmed.startsWith('//')) ||
                trimmed.startsWith('#')
            ) {{
                return trimmed;
            }}
            return null;
        }};
        const [id, cmd, a1, a2, a3, a4] = await dioxus.recv();
        const el = document.getElementById(id);
        if (!el) return ["", ""];
        el.focus();
        switch (cmd) {{
            case 'bold': document.execCommand('bold', false, null); break;
            case 'italic': document.execCommand('italic', false, null); break;
            case 'underline': document.execCommand('underline', false, null); break;
            case 'strike': document.execCommand('strikeThrough', false, null); break;
            case 'clear': document.execCommand('removeFormat', false, null); break;
            case 'h1': document.execCommand('formatBlock', false, '<h1>'); break;
            case 'h2': document.execCommand('formatBlock', false, '<h2>'); break;
            case 'h3': document.execCommand('formatBlock', false, '<h3>'); break;
            case 'p': document.execCommand('formatBlock', false, '<p>'); break;
            case 'blockquote': document.execCommand('formatBlock', false, '<blockquote>'); break;
            case 'ul': document.execCommand('insertUnorderedList', false, null); break;
            case 'ol': document.execCommand('insertOrderedList', false, null); break;
            case 'pre': document.execCommand('formatBlock', false, '<pre>'); break;
            case 'highlight': {{
                const sel = window.getSelection();
                if (sel && sel.rangeCount > 0) {{
                    const range = sel.getRangeAt(0);
                    let node = sel.anchorNode;
                    let markEl = null;
                    while (node && node !== el) {{
                        if (node.nodeType === 1 && node.tagName.toLowerCase() === 'mark') {{
                            markEl = node;
                            break;
                        }}
                        node = node.parentNode;
                    }}
                    if (markEl) {{
                        const parent = markEl.parentNode;
                        while (markEl.firstChild) {{
                            parent.insertBefore(markEl.firstChild, markEl);
                        }}
                        parent.removeChild(markEl);
                    }} else if (!range.collapsed) {{
                        const mark = document.createElement('mark');
                        try {{
                            range.surroundContents(mark);
                        }} catch (_) {{
                            const frag = range.extractContents();
                            mark.appendChild(frag);
                            range.insertNode(mark);
                        }}
                        sel.removeAllRanges();
                        const nr = document.createRange();
                        nr.selectNodeContents(mark);
                        sel.addRange(nr);
                    }}
                }}
                break;
            }}
            case 'link': {{
                const safe = isSafeUrl(prompt(a1));
                if (safe) {{
                    const sel = window.getSelection();
                    if (sel && sel.isCollapsed) {{
                        const a = document.createElement('a');
                        a.href = safe;
                        a.textContent = safe;
                        const range = sel.rangeCount > 0 ? sel.getRangeAt(0) : null;
                        if (range) {{
                            range.insertNode(a);
                            range.setStartAfter(a);
                            range.collapse(true);
                        }}
                    }} else {{
                        document.execCommand('createLink', false, safe);
                    }}
                }}
                break;
            }}
            case 'image': {{
                const safe = isSafeUrl(prompt(a1));
                if (safe) {{
                    document.execCommand('insertImage', false, safe);
                }}
                break;
            }}
            case 'table': {{
                const table = document.createElement('table');
                const thead = document.createElement('thead');
                const thr = document.createElement('tr');
                for (const label of [a1, a2]) {{
                    const th = document.createElement('th');
                    th.textContent = label;
                    thr.appendChild(th);
                }}
                thead.appendChild(thr);
                const tbody = document.createElement('tbody');
                const tbr = document.createElement('tr');
                for (const label of [a3, a4]) {{
                    const td = document.createElement('td');
                    td.textContent = label;
                    tbr.appendChild(td);
                }}
                tbody.appendChild(tbr);
                table.appendChild(thead);
                table.appendChild(tbody);
                const sel = window.getSelection();
                if (sel && sel.rangeCount > 0) {{
                    const range = sel.getRangeAt(0);
                    range.deleteContents();
                    range.insertNode(table);
                }} else {{
                    el.appendChild(table);
                }}
                break;
            }}
        }}
        return [el.innerHTML || "", queryActiveFormats(el)];
        "#
    )
}
