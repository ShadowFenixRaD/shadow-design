use dioxus::prelude::*;

use shadow_icons::{Icon, IconKind};
use crate::locale::{use_locale, Locale};

/// Viewing and editing mode for [`RichTextEditor`].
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

    fn apply_to_text_with_locale(&self, text: &str, locale: &Locale) -> String {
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
            Self::Italic => {
                if text.starts_with('*')
                    && text.ends_with('*')
                    && text.len() >= 2
                    && !text.starts_with("**")
                {
                    text[1..text.len() - 1].to_string()
                } else {
                    format!("*{text}*")
                }
            }
            Self::Underline => toggle_wrap(text, "<u>", "</u>"),
            Self::Strikethrough => toggle_wrap(text, "~~", "~~"),
            Self::Highlight => toggle_wrap(text, "<mark>", "</mark>"),
            Self::ClearFormat => text
                .replace("**", "")
                .replace('*', "")
                .replace("~~", "")
                .replace('`', "")
                .replace("<u>", "")
                .replace("</u>", "")
                .replace("<mark>", "")
                .replace("</mark>", ""),
            Self::Heading(lvl) => {
                let hashes = "#".repeat((*lvl as usize).clamp(1, 6));
                format!("{hashes} {text}")
            }
            Self::Blockquote => prefix_lines(text, |_| "> ".to_string()),
            Self::BulletList => prefix_lines(text, |_| "- ".to_string()),
            Self::OrderedList => prefix_lines(text, |idx| format!("{}. ", idx + 1)),
            Self::CodeBlock => format!("```\n{text}\n```"),
            Self::InsertTable => format!("| {h1} | {h2} |\n| --- | --- |\n| {c1} | {c2} |"),
            Self::InsertLink => format!("[{text}](https://)"),
            Self::InsertImage => format!("![{text}](https://)"),
        }
    }

    fn empty_selection_cursor_offset(&self) -> usize {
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

    fn js_command_kind(&self) -> &'static str {
        match self {
            Self::Bold => "bold",
            Self::Italic => "italic",
            Self::Underline => "underline",
            Self::Strikethrough => "strike",
            Self::Highlight => "highlight",
            Self::ClearFormat => "clear",
            Self::Heading(1) => "h1",
            Self::Heading(2) => "h2",
            Self::Heading(3) => "h3",
            Self::Heading(_) => "p",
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
    if text.len() >= prefix.len() + suffix.len()
        && text.starts_with(prefix)
        && text.ends_with(suffix)
    {
        text[prefix.len()..text.len() - suffix.len()].to_string()
    } else {
        format!("{prefix}{text}{suffix}")
    }
}

fn prefix_lines(text: &str, mut prefix_fn: impl FnMut(usize) -> String) -> String {
    if !text.contains('\n') {
        return format!("{}{}", prefix_fn(0), text);
    }
    text.split('\n')
        .enumerate()
        .map(|(i, line)| format!("{}{}", prefix_fn(i), line))
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct ActiveFormats {
    bold: bool,
    italic: bool,
    underline: bool,
    strikethrough: bool,
    highlight: bool,
    h1: bool,
    h2: bool,
    h3: bool,
    blockquote: bool,
    bullet_list: bool,
    ordered_list: bool,
    code_block: bool,
}

impl ActiveFormats {
    fn from_flags(flags: &str) -> Self {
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

const JS_ACTIVE_FORMATS_HELPER: &str = r#"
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

/// Single toolbar control button for [`RichTextEditor`].
#[component]
pub fn RichTextControl(
    command: RichTextCommand,
    #[props(default)] active: bool,
    #[props(default)] disabled: bool,
    onclick: EventHandler<RichTextCommand>,
) -> Element {
    let cmd = command.clone();
    let lbl = command.label();
    let icon_kind = command.icon();

    let active_cls = if active {
        "sd-rte__control--active"
    } else {
        ""
    };
    let disabled_cls = if disabled {
        "sd-rte__control--disabled"
    } else {
        ""
    };
    let control_cls = crate::util::cx(["sd-rte__control", active_cls, disabled_cls]);

    rsx! {
        button {
            r#type: "button",
            class: "{control_cls}",
            title: "{lbl}",
            aria_label: "{lbl}",
            aria_pressed: if active { "true" } else { "false" },
            disabled: disabled,
            onmousedown: move |e| e.prevent_default(),
            onclick: move |_| {
                if !disabled {
                    onclick.call(cmd.clone());
                }
            },
            Icon { kind: icon_kind, size: 15 }
        }
    }
}

/// Visual button group within [`RichTextToolbar`].
#[component]
pub fn RichTextControlsGroup(children: Element) -> Element {
    rsx! {
        div { class: "sd-rte__group",
            {children}
        }
    }
}

/// Modular toolbar container for [`RichTextEditor`].
#[component]
pub fn RichTextToolbar(
    #[props(default = true)] sticky: bool,
    children: Element,
) -> Element {
    let sticky_cls = if sticky {
        "sticky top-0 z-layer-sticky"
    } else {
        ""
    };
    let toolbar_cls = crate::util::cx(["sd-rte__toolbar", sticky_cls]);

    rsx! {
        div {
            class: "{toolbar_cls}",
            {children}
        }
    }
}

/// Rich text editor supporting WYSIWYG editing, raw Markdown mode, and Split view.
#[component]
pub fn RichTextEditor(
    #[props(optional)] value: Option<Signal<String>>,
    #[props(default)] placeholder: Option<String>,
    #[props(default = true)] editable: bool,
    #[props(default = true)] sticky_toolbar: bool,
    #[props(default = true)] show_toolbar: bool,
    #[props(default)] toolbar: Option<Element>,
    #[props(default)] mode: Option<RichTextMode>,
    #[props(default)] min_height: Option<String>,
    #[props(default)] on_change: Option<EventHandler<String>>,
    #[props(default)] class: String,
) -> Element {
    let mut value = crate::util::use_controllable_signal(value, String::new);
    let mut current_mode = use_signal(|| mode.unwrap_or(RichTextMode::Wysiwyg));
    let mut last_internal_md = use_signal(|| None::<String>);
    let mut last_mode = use_signal(|| *current_mode.peek());
    let mut active_formats = use_signal(ActiveFormats::default);

    let locale = use_locale();
    let effective_placeholder = placeholder.unwrap_or_else(|| locale.rte_placeholder.clone());
    let h_style = min_height.unwrap_or_else(|| "240px".to_string());
    let editor_id = crate::a11y::use_unique_id("rte", None);
    let md_id = format!("{editor_id}-md");

    let resolved = crate::util::resolve_component_theme(
        "rich_text",
        crate::a11y::ControlSize::Md,
        None,
        &class,
        "",
    );
    let root_cls = crate::util::cx([
        "sd-rte",
        &resolved.base_override,
        &resolved.radius_class,
        &resolved.glow_class,
        &resolved.class_modifiers,
        &class,
    ]);

    // Sync WYSIWYG DOM only on initial mount, mode switch, or external value change
    // (never overwrite innerHTML during active typing inside contenteditable).
    let eid_effect = editor_id.clone();
    use_effect(move || {
        let md = value();
        let mode_val = current_mode();
        let mode_changed = *last_mode.peek() != mode_val;
        if mode_changed {
            *last_mode.write() = mode_val;
        }
        if matches!(mode_val, RichTextMode::Wysiwyg | RichTextMode::Split) {
            let is_internal =
                !mode_changed && last_internal_md.peek().as_deref() == Some(md.as_str());
            if is_internal {
                *last_internal_md.write() = None;
            } else {
                let html = markdown_to_html(&md);
                let el_id = eid_effect.clone();
                spawn(async move {
                    let eval = document::eval(
                        r#"
                        const [id, html] = await dioxus.recv();
                        const el = document.getElementById(id);
                        if (el && el.innerHTML !== html) {
                            el.innerHTML = html;
                        }
                        "#,
                    );
                    let _ = eval.send([el_id, html]);
                    let _ = eval.await;
                });
            }
        }
    });

    let refresh_formats = {
        let eid = editor_id.clone();
        move || {
            if !editable {
                return;
            }
            let el_id = eid.clone();
            spawn(async move {
                let script = format!(
                    r#"
                    {JS_ACTIVE_FORMATS_HELPER}
                    const id = await dioxus.recv();
                    const el = document.getElementById(id);
                    if (!el) return "";
                    return queryActiveFormats(el);
                    "#
                );
                let eval = document::eval(&script);
                let _ = eval.send(el_id);
                if let Ok(res) = eval.await {
                    if let Some(flags) = res.as_str() {
                        let parsed = ActiveFormats::from_flags(flags);
                        if *active_formats.peek() != parsed {
                            active_formats.set(parsed);
                        }
                    }
                }
            });
        }
    };

    let apply_cmd = {
        let eid = editor_id.clone();
        let mid = md_id.clone();
        let locale_for_cmd = locale.clone();
        EventHandler::new(move |cmd: RichTextCommand| {
            if !editable {
                return;
            }
            let mode_now = *current_mode.peek();
            let el_id = eid.clone();
            let textarea_id = mid.clone();
            let loc = locale_for_cmd.clone();

            spawn(async move {
                if mode_now == RichTextMode::Markdown {
                    let read_eval = document::eval(
                        r#"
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
                        "#,
                    );
                    let _ = read_eval.send(textarea_id.clone());
                    if let Ok(res) = read_eval.await {
                        if let Some(arr) = res.as_array() {
                            let before = arr.first().and_then(|v| v.as_str()).unwrap_or("");
                            let selected = arr.get(1).and_then(|v| v.as_str()).unwrap_or("");
                            let after = arr.get(2).and_then(|v| v.as_str()).unwrap_or("");

                            let replacement = cmd.apply_to_text_with_locale(selected, &loc);
                            let new_md = format!("{before}{replacement}{after}");
                            let base_utf16 = before.encode_utf16().count();
                            let repl_utf16 = replacement.encode_utf16().count();
                            let (sel_start, sel_end) = if selected.is_empty() {
                                let pos = base_utf16
                                    + cmd.empty_selection_cursor_offset().min(repl_utf16);
                                (pos, pos)
                            } else {
                                (base_utf16, base_utf16 + repl_utf16)
                            };

                            value.set(new_md.clone());
                            if let Some(cb) = on_change {
                                cb.call(new_md.clone());
                            }

                            let write_eval = document::eval(
                                r#"
                                const [id, text, selStart, selEnd] = await dioxus.recv();
                                const ta = document.getElementById(id);
                                if (ta) {
                                    ta.value = text;
                                    ta.focus();
                                    ta.setSelectionRange(selStart, selEnd);
                                }
                                "#,
                            );
                            let _ = write_eval.send((textarea_id, new_md, sel_start, sel_end));
                            let _ = write_eval.await;
                        }
                    }
                    return;
                }

                let cmd_kind = cmd.js_command_kind().to_string();
                let args: [String; 6] = match &cmd {
                    RichTextCommand::InsertLink => [
                        el_id,
                        cmd_kind,
                        loc.rte_link_prompt.clone(),
                        String::new(),
                        String::new(),
                        String::new(),
                    ],
                    RichTextCommand::InsertImage => [
                        el_id,
                        cmd_kind,
                        loc.rte_image_prompt.clone(),
                        String::new(),
                        String::new(),
                        String::new(),
                    ],
                    RichTextCommand::InsertTable => [
                        el_id,
                        cmd_kind,
                        loc.rte_table_header_1.clone(),
                        loc.rte_table_header_2.clone(),
                        loc.rte_table_cell_1.clone(),
                        loc.rte_table_cell_2.clone(),
                    ],
                    _ => [
                        el_id,
                        cmd_kind,
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                    ],
                };

                let script = format!(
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
                );

                let eval = document::eval(&script);
                let _ = eval.send(args);
                if let Ok(res) = eval.await {
                    if let Some(arr) = res.as_array() {
                        let html = arr.first().and_then(|v| v.as_str()).unwrap_or("");
                        let flags = arr.get(1).and_then(|v| v.as_str()).unwrap_or("");
                        let md = html_to_markdown(html);
                        *last_internal_md.write() = Some(md.clone());
                        value.set(md.clone());
                        active_formats.set(ActiveFormats::from_flags(flags));
                        if let Some(cb) = on_change {
                            cb.call(md);
                        }
                    }
                }
            });
        })
    };

    let body_cls = if current_mode() == RichTextMode::Split {
        "sd-rte__body sd-rte__body--split"
    } else {
        "sd-rte__body"
    };

    let btn_preview_cls = if current_mode() == RichTextMode::Wysiwyg {
        "sd-rte__mode-btn--active"
    } else {
        ""
    };
    let btn_md_cls = if current_mode() == RichTextMode::Markdown {
        "sd-rte__mode-btn--active"
    } else {
        ""
    };
    let btn_split_cls = if current_mode() == RichTextMode::Split {
        "sd-rte__mode-btn--active"
    } else {
        ""
    };

    let fmt = active_formats();
    let eid_sync = editor_id.clone();

    rsx! {
        div { class: "{root_cls}",
            if show_toolbar {
                if let Some(custom_toolbar) = toolbar {
                    {custom_toolbar}
                } else {
                    RichTextToolbar { sticky: sticky_toolbar,
                        RichTextControlsGroup {
                            RichTextControl { command: RichTextCommand::Bold, active: fmt.bold, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::Italic, active: fmt.italic, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::Underline, active: fmt.underline, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::Strikethrough, active: fmt.strikethrough, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::Highlight, active: fmt.highlight, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::ClearFormat, disabled: !editable, onclick: apply_cmd }
                        }

                        RichTextControlsGroup {
                            RichTextControl { command: RichTextCommand::Heading(1), active: fmt.h1, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::Heading(2), active: fmt.h2, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::Heading(3), active: fmt.h3, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::Blockquote, active: fmt.blockquote, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::BulletList, active: fmt.bullet_list, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::OrderedList, active: fmt.ordered_list, disabled: !editable, onclick: apply_cmd }
                        }

                        RichTextControlsGroup {
                            RichTextControl { command: RichTextCommand::CodeBlock, active: fmt.code_block, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::InsertTable, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::InsertLink, disabled: !editable, onclick: apply_cmd }
                            RichTextControl { command: RichTextCommand::InsertImage, disabled: !editable, onclick: apply_cmd }
                        }

                        div { class: "sd-rte__mode-switcher",
                            button {
                                r#type: "button",
                                class: "sd-rte__mode-btn {btn_preview_cls}",
                                onclick: move |_| current_mode.set(RichTextMode::Wysiwyg),
                                "{locale.rte_mode_visual}"
                            }
                            button {
                                r#type: "button",
                                class: "sd-rte__mode-btn {btn_md_cls}",
                                onclick: move |_| {
                                    active_formats.set(ActiveFormats::default());
                                    current_mode.set(RichTextMode::Markdown);
                                },
                                "{locale.rte_mode_markdown}"
                            }
                            button {
                                r#type: "button",
                                class: "sd-rte__mode-btn {btn_split_cls}",
                                onclick: move |_| current_mode.set(RichTextMode::Split),
                                "{locale.rte_mode_split}"
                            }
                        }
                    }
                }
            }

            div { class: "{body_cls}",
                if current_mode() == RichTextMode::Markdown || current_mode() == RichTextMode::Split {
                    textarea {
                        id: "{md_id}",
                        class: "sd-rte__markdown",
                        style: "min-height: {h_style};",
                        placeholder: "{effective_placeholder}",
                        value: "{value}",
                        readonly: !editable,
                        oninput: move |evt| {
                            let next = evt.value();
                            value.set(next.clone());
                            if let Some(cb) = on_change {
                                cb.call(next);
                            }
                        },
                    }
                }

                if current_mode() == RichTextMode::Wysiwyg || current_mode() == RichTextMode::Split {
                    div {
                        id: "{eid_sync}",
                        class: "sd-rte__editable",
                        style: "min-height: {h_style};",
                        "data-placeholder": "{effective_placeholder}",
                        contenteditable: if editable { "true" } else { "false" },
                        role: "textbox",
                        aria_multiline: "true",
                        aria_readonly: if !editable { "true" } else { "false" },
                        onkeyup: {
                            let refresh = refresh_formats.clone();
                            move |_| refresh()
                        },
                        onmouseup: {
                            let refresh = refresh_formats.clone();
                            move |_| refresh()
                        },
                        onfocus: {
                            let refresh = refresh_formats.clone();
                            move |_| refresh()
                        },
                        oninput: {
                            let el_id = eid_sync.clone();
                            move |_| {
                                let el_id = el_id.clone();
                                spawn(async move {
                                    let script = format!(
                                        r#"
                                        {JS_ACTIVE_FORMATS_HELPER}
                                        const id = await dioxus.recv();
                                        const el = document.getElementById(id);
                                        if (!el) return ["", ""];
                                        return [el.innerHTML || "", queryActiveFormats(el)];
                                        "#
                                    );
                                    let eval = document::eval(&script);
                                    let _ = eval.send(el_id);
                                    if let Ok(res) = eval.await {
                                        if let Some(arr) = res.as_array() {
                                            let h = arr.first().and_then(|v| v.as_str()).unwrap_or("");
                                            let flags = arr.get(1).and_then(|v| v.as_str()).unwrap_or("");
                                            let md = html_to_markdown(h);
                                            *last_internal_md.write() = Some(md.clone());
                                            value.set(md.clone());
                                            active_formats.set(ActiveFormats::from_flags(flags));
                                            if let Some(cb) = on_change {
                                                cb.call(md);
                                            }
                                        }
                                    }
                                });
                            }
                        },
                    }
                }
            }
        }
    }
}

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

/// Converts Markdown into clean, semantic HTML without utility CSS classes.
#[must_use]
pub fn markdown_to_html(md: &str) -> String {
    let lines: Vec<&str> = md.lines().collect();
    let mut html = String::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        // Fenced code block
        if let Some(lang_raw) = trimmed.strip_prefix("```") {
            let lang: String = lang_raw
                .trim()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            i += 1;
            let mut code_lines = Vec::new();
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                code_lines.push(html_escape(lines[i]));
                i += 1;
            }
            if i < lines.len() {
                i += 1; // consume closing fence
            }
            if lang.is_empty() {
                html.push_str("<pre><code>");
            } else {
                html.push_str("<pre><code class=\"language-");
                html.push_str(&lang);
                html.push_str("\">");
            }
            html.push_str(&code_lines.join("\n"));
            html.push_str("</code></pre>");
            continue;
        }

        // Markdown table
        if let Some(headers) = parse_table_row(trimmed) {
            if i + 1 < lines.len() && is_table_separator(lines[i + 1].trim(), headers.len()) {
                html.push_str("<table><thead><tr>");
                for cell in &headers {
                    html.push_str("<th>");
                    html.push_str(&format_inline(cell));
                    html.push_str("</th>");
                }
                html.push_str("</tr></thead>");
                i += 2;

                let mut has_body = false;
                while i < lines.len() {
                    let row_trimmed = lines[i].trim();
                    if row_trimmed.is_empty() {
                        break;
                    }
                    let Some(cells) = parse_table_row(row_trimmed) else {
                        break;
                    };
                    if !has_body {
                        html.push_str("<tbody>");
                        has_body = true;
                    }
                    html.push_str("<tr>");
                    for col_idx in 0..headers.len() {
                        let cell = cells.get(col_idx).copied().unwrap_or("");
                        html.push_str("<td>");
                        html.push_str(&format_inline(cell));
                        html.push_str("</td>");
                    }
                    html.push_str("</tr>");
                    i += 1;
                }
                if has_body {
                    html.push_str("</tbody>");
                }
                html.push_str("</table>");
                continue;
            }
        }

        // Horizontal rule
        if is_horizontal_rule(trimmed) {
            html.push_str("<hr>");
            i += 1;
            continue;
        }

        // Headings (# .. ######)
        if let Some((level, content)) = parse_heading_line(trimmed) {
            html.push_str(&format!("<h{level}>{}</h{level}>", format_inline(content)));
            i += 1;
            continue;
        }

        // Blockquote
        if let Some(bq) = parse_blockquote_line(trimmed) {
            let mut quote_lines = vec![format_inline(bq)];
            i += 1;
            while i < lines.len() {
                if let Some(next_bq) = parse_blockquote_line(lines[i].trim()) {
                    quote_lines.push(format_inline(next_bq));
                    i += 1;
                } else {
                    break;
                }
            }
            html.push_str("<blockquote>");
            html.push_str(&quote_lines.join("<br>"));
            html.push_str("</blockquote>");
            continue;
        }

        // Unordered list
        if let Some(first_li) = parse_ul_line(trimmed) {
            html.push_str("<ul>");
            html.push_str(&format!("<li>{}</li>", format_inline(first_li)));
            i += 1;
            while i < lines.len() {
                let next_trimmed = lines[i].trim();
                if is_horizontal_rule(next_trimmed) {
                    break;
                }
                if let Some(li) = parse_ul_line(next_trimmed) {
                    html.push_str(&format!("<li>{}</li>", format_inline(li)));
                    i += 1;
                } else {
                    break;
                }
            }
            html.push_str("</ul>");
            continue;
        }

        // Ordered list
        if let Some(first_li) = parse_ol_line(trimmed) {
            html.push_str("<ol>");
            html.push_str(&format!("<li>{}</li>", format_inline(first_li)));
            i += 1;
            while i < lines.len() {
                if let Some(li) = parse_ol_line(lines[i].trim()) {
                    html.push_str(&format!("<li>{}</li>", format_inline(li)));
                    i += 1;
                } else {
                    break;
                }
            }
            html.push_str("</ol>");
            continue;
        }

        // Blank line or paragraph
        if trimmed.is_empty() {
            html.push_str("<p></p>");
        } else {
            html.push_str(&format!("<p>{}</p>", format_inline(trimmed)));
        }
        i += 1;
    }

    html
}

fn is_horizontal_rule(trimmed: &str) -> bool {
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.len() < 3 {
        return false;
    }
    let first = compact.chars().next().unwrap_or_default();
    matches!(first, '-' | '*' | '_') && compact.chars().all(|c| c == first)
}

fn parse_heading_line(trimmed: &str) -> Option<(usize, &str)> {
    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) {
        let rest = &trimmed[hashes..];
        if let Some(content) = rest.strip_prefix(' ') {
            return Some((hashes, content));
        }
    }
    None
}

fn parse_blockquote_line(trimmed: &str) -> Option<&str> {
    if trimmed == ">" {
        Some("")
    } else {
        trimmed.strip_prefix("> ")
    }
}

fn parse_ul_line(trimmed: &str) -> Option<&str> {
    trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
}

fn parse_ol_line(trimmed: &str) -> Option<&str> {
    let digit_len = trimmed.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digit_len == 0 {
        return None;
    }
    trimmed[digit_len..].strip_prefix(". ")
}

fn parse_table_row(line: &str) -> Option<Vec<&str>> {
    if !line.contains('|') {
        return None;
    }
    let inner = line.strip_prefix('|').unwrap_or(line);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let cells: Vec<&str> = inner.split('|').map(str::trim).collect();
    if cells.is_empty() {
        None
    } else {
        Some(cells)
    }
}

fn is_table_separator(line: &str, expected_cols: usize) -> bool {
    let Some(cells) = parse_table_row(line) else {
        return false;
    };
    if cells.len() != expected_cols {
        return false;
    }
    cells.iter().all(|cell| {
        let has_dash = cell.contains('-');
        has_dash && cell.chars().all(|c| c == '-' || c == ':')
    })
}

fn format_inline(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut i = 0;

    while i < text.len() {
        let rest = &text[i..];

        // Inline code: protect content from bold/italic/HTML formatting
        if let Some(after_tick) = rest.strip_prefix('`') {
            if let Some(end) = after_tick.find('`') {
                let inner = &after_tick[..end];
                out.push_str("<code>");
                out.push_str(&html_escape(inner));
                out.push_str("</code>");
                i += 1 + end + 1;
                continue;
            }
        }

        // Allowed inline HTML tags: <u>...</u> and <mark>...</mark>
        if let Some(after_u) = rest.strip_prefix("<u>") {
            if let Some(end) = after_u.find("</u>") {
                out.push_str("<u>");
                out.push_str(&format_inline(&after_u[..end]));
                out.push_str("</u>");
                i += 3 + end + 4;
                continue;
            }
        }
        if let Some(after_mark) = rest.strip_prefix("<mark>") {
            if let Some(end) = after_mark.find("</mark>") {
                out.push_str("<mark>");
                out.push_str(&format_inline(&after_mark[..end]));
                out.push_str("</mark>");
                i += 6 + end + 7;
                continue;
            }
        }

        // Image: ![alt](url)
        if rest.starts_with("![") {
            if let Some((alt, url, consumed)) = parse_bracket_paren(&rest[1..]) {
                let safe = sanitize_url(url);
                if safe.is_empty() {
                    out.push_str(&html_escape(alt));
                } else {
                    out.push_str("<img src=\"");
                    out.push_str(&html_escape(&safe));
                    out.push_str("\" alt=\"");
                    out.push_str(&html_escape(alt));
                    out.push_str("\">");
                }
                i += 1 + consumed;
                continue;
            }
        }

        // Link: [label](url)
        if rest.starts_with('[') {
            if let Some((label, url, consumed)) = parse_bracket_paren(rest) {
                let safe = sanitize_url(url);
                if safe.is_empty() {
                    out.push_str(&format_inline(label));
                } else {
                    out.push_str("<a href=\"");
                    out.push_str(&html_escape(&safe));
                    out.push_str("\">");
                    out.push_str(&format_inline(label));
                    out.push_str("</a>");
                }
                i += consumed;
                continue;
            }
        }

        // Bold: **text**
        if let Some(after_bold) = rest.strip_prefix("**") {
            if let Some(end) = find_closing_marker(after_bold, "**") {
                let inner = &after_bold[..end];
                out.push_str("<strong>");
                out.push_str(&format_inline(inner));
                out.push_str("</strong>");
                i += 2 + end + 2;
                continue;
            }
        }

        // Strikethrough: ~~text~~
        if let Some(after_del) = rest.strip_prefix("~~") {
            if let Some(end) = find_closing_marker(after_del, "~~") {
                let inner = &after_del[..end];
                out.push_str("<del>");
                out.push_str(&format_inline(inner));
                out.push_str("</del>");
                i += 2 + end + 2;
                continue;
            }
        }

        // Italic: *text*
        if let Some(after_star) = rest.strip_prefix('*') {
            if let Some(end) = find_closing_single_star(after_star) {
                let inner = &after_star[..end];
                if !inner.is_empty() && !inner.starts_with(' ') && !inner.ends_with(' ') {
                    out.push_str("<em>");
                    out.push_str(&format_inline(inner));
                    out.push_str("</em>");
                    i += 1 + end + 1;
                    continue;
                }
            }
        }

        let ch = rest.chars().next().unwrap_or_default();
        push_html_escaped_char(&mut out, ch);
        i += ch.len_utf8();
    }

    out
}

fn parse_bracket_paren(s: &str) -> Option<(&str, &str, usize)> {
    debug_assert!(s.starts_with('['));
    let close_bracket = s[1..].find("](")?;
    let label = &s[1..1 + close_bracket];
    let url_start = 1 + close_bracket + 2;
    let url_slice = &s[url_start..];
    let mut depth = 1usize;
    for (idx, ch) in url_slice.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    let url = &url_slice[..idx];
                    return Some((label, url, url_start + idx + 1));
                }
            }
            '\n' | '\r' => return None,
            _ => {}
        }
    }
    None
}

fn find_closing_marker(s: &str, marker: &str) -> Option<usize> {
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if let Some(after_tick) = rest.strip_prefix('`') {
            if let Some(end) = after_tick.find('`') {
                i += 1 + end + 1;
                continue;
            }
        }
        if rest.starts_with(marker) && i > 0 {
            return Some(i);
        }
        let ch = rest.chars().next()?;
        i += ch.len_utf8();
    }
    None
}

fn find_closing_single_star(s: &str) -> Option<usize> {
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if let Some(after_tick) = rest.strip_prefix('`') {
            if let Some(end) = after_tick.find('`') {
                i += 1 + end + 1;
                continue;
            }
        }
        if rest.starts_with("**") {
            i += 2;
            continue;
        }
        if rest.starts_with('*') && i > 0 {
            return Some(i);
        }
        let ch = rest.chars().next()?;
        i += ch.len_utf8();
    }
    None
}

fn push_html_escaped_char(out: &mut String, ch: char) {
    match ch {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        _ => out.push(ch),
    }
}

fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        push_html_escaped_char(&mut out, ch);
    }
    out
}

fn html_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if let Some(after_amp) = rest.strip_prefix('&') {
            if let Some(semi) = after_amp.find(';').filter(|&idx| idx <= 12) {
                let entity = &after_amp[..semi];
                let decoded = match entity {
                    "nbsp" => Some('\u{00A0}'),
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" | "#39" => Some('\''),
                    _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                        u32::from_str_radix(&entity[2..], 16)
                            .ok()
                            .and_then(char::from_u32)
                    }
                    _ if entity.starts_with('#') => entity[1..]
                        .parse::<u32>()
                        .ok()
                        .and_then(char::from_u32),
                    _ => None,
                };
                if let Some(ch) = decoded {
                    out.push(ch);
                    i += 1 + semi + 1;
                    continue;
                }
            }
        }
        let ch = rest.chars().next().unwrap_or_default();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

#[derive(Debug, Clone)]
enum HtmlNode {
    Text(String),
    Element {
        tag: String,
        attrs: Vec<(String, String)>,
        children: Vec<HtmlNode>,
    },
}

impl HtmlNode {
    fn attr(&self, name: &str) -> Option<&str> {
        match self {
            Self::Element { attrs, .. } => attrs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.as_str()),
            Self::Text(_) => None,
        }
    }
}

fn is_void_tag(tag: &str) -> bool {
    matches!(
        tag,
        "br" | "hr" | "img" | "input" | "meta" | "link" | "wbr" | "col"
    )
}

fn parse_html_attrs(raw: &str) -> Vec<(String, String)> {
    let mut attrs = Vec::new();
    let bytes = raw.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
        {
            i += 1;
        }
        let name = raw[name_start..i].to_ascii_lowercase();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let quote = bytes[i];
                i += 1;
                let val_start = i;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                value = html_unescape(&raw[val_start..i]);
                if i < bytes.len() {
                    i += 1;
                }
            } else {
                let val_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                value = html_unescape(&raw[val_start..i]);
            }
        }
        if !name.is_empty() {
            attrs.push((name, value));
        }
    }
    attrs
}

type OpenHtmlTag = (String, Vec<(String, String)>, Vec<HtmlNode>);

fn parse_html_fragment(html: &str) -> Vec<HtmlNode> {
    let normalized = html.replace("\r\n", "\n");
    let mut stack: Vec<OpenHtmlTag> = vec![(String::new(), Vec::new(), Vec::new())];
    let mut i = 0;

    while i < normalized.len() {
        let rest = &normalized[i..];
        if rest.starts_with("<!--") {
            if let Some(end) = rest.find("-->") {
                i += end + 3;
                continue;
            }
        }

        if rest.starts_with('<') {
            if let Some(gt) = find_tag_close(rest) {
                let tag_body = rest[1..gt].trim();
                i += gt + 1;
                if let Some(close_name) = tag_body.strip_prefix('/') {
                    let close_name = close_name.trim().to_ascii_lowercase();
                    if let Some(pos) = stack.iter().rposition(|(t, _, _)| *t == close_name) {
                        if pos > 0 {
                            while stack.len() > pos {
                                let (t, a, ch) = stack.pop().unwrap();
                                let node = HtmlNode::Element {
                                    tag: t,
                                    attrs: a,
                                    children: ch,
                                };
                                stack.last_mut().unwrap().2.push(node);
                            }
                        }
                    }
                } else if !tag_body.is_empty() && !tag_body.starts_with('!') {
                    let self_closing = tag_body.ends_with('/');
                    let inner = tag_body.strip_suffix('/').unwrap_or(tag_body).trim();
                    let (name_part, attr_part) = match inner.find(char::is_whitespace) {
                        Some(idx) => (&inner[..idx], &inner[idx..]),
                        None => (inner, ""),
                    };
                    let tag = name_part.to_ascii_lowercase();
                    let attrs = parse_html_attrs(attr_part);
                    if self_closing || is_void_tag(&tag) {
                        stack.last_mut().unwrap().2.push(HtmlNode::Element {
                            tag,
                            attrs,
                            children: Vec::new(),
                        });
                    } else {
                        stack.push((tag, attrs, Vec::new()));
                    }
                }
                continue;
            }
        }

        let next_lt = rest[1..].find('<').map(|idx| idx + 1).unwrap_or(rest.len());
        let text = html_unescape(&rest[..next_lt]);
        stack.last_mut().unwrap().2.push(HtmlNode::Text(text));
        i += next_lt;
    }

    while stack.len() > 1 {
        let (t, a, ch) = stack.pop().unwrap();
        let node = HtmlNode::Element {
            tag: t,
            attrs: a,
            children: ch,
        };
        stack.last_mut().unwrap().2.push(node);
    }

    stack.pop().map(|(_, _, ch)| ch).unwrap_or_default()
}

fn find_tag_close(s: &str) -> Option<usize> {
    let mut quote: Option<u8> = None;
    for (idx, b) in s.bytes().enumerate() {
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'>' => return Some(idx),
            None => {}
        }
    }
    None
}

/// Converts HTML edited in the DOM back into clean Markdown.
#[must_use]
pub fn html_to_markdown(html: &str) -> String {
    let nodes = parse_html_fragment(html);
    let mut blocks = Vec::new();
    nodes_to_blocks(&nodes, &mut blocks);

    if blocks.iter().all(|b| b.is_empty()) {
        return String::new();
    }

    blocks.join("\n").trim_matches('\n').to_string()
}

fn is_block_tag(tag: &str) -> bool {
    matches!(
        tag,
        "p" | "div"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "ul"
            | "ol"
            | "pre"
            | "blockquote"
            | "table"
            | "hr"
    )
}

fn has_block_child(nodes: &[HtmlNode]) -> bool {
    nodes.iter().any(|node| match node {
        HtmlNode::Element { tag, children, .. } => {
            is_block_tag(tag) || has_block_child(children)
        }
        HtmlNode::Text(_) => false,
    })
}

fn nodes_to_blocks(nodes: &[HtmlNode], blocks: &mut Vec<String>) {
    let mut inline_buf = String::new();
    let flush_inline = |buf: &mut String, out: &mut Vec<String>| {
        let cleaned = buf.replace('\u{00A0}', " ");
        if !cleaned.trim().is_empty() {
            out.push(cleaned.trim_matches('\n').to_string());
        }
        buf.clear();
    };

    for node in nodes {
        match node {
            HtmlNode::Text(t) => {
                if t.trim().is_empty() && inline_buf.is_empty() {
                    continue;
                }
                inline_buf.push_str(&t.replace(['\u{00A0}', '\n'], " "));
            }
            HtmlNode::Element {
                tag,
                attrs,
                children,
            } => {
                if !is_block_tag(tag) {
                    inline_buf.push_str(&element_to_inline(tag, attrs, children));
                    continue;
                }

                flush_inline(&mut inline_buf, blocks);

                match tag.as_str() {
                    "hr" => blocks.push("---".to_string()),
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                        let lvl = tag[1..].parse::<usize>().unwrap_or(1).clamp(1, 6);
                        let hashes = "#".repeat(lvl);
                        let text = nodes_to_inline(children).trim().to_string();
                        blocks.push(format!("{hashes} {text}"));
                    }
                    "pre" => {
                        let code_node = children
                            .iter()
                            .find(|c| matches!(c, HtmlNode::Element { tag, .. } if tag == "code"));
                        let lang = code_node
                            .and_then(extract_code_lang)
                            .or_else(|| extract_code_lang(node))
                            .unwrap_or_default();
                        let raw_body = match code_node {
                            Some(HtmlNode::Element { children: cc, .. }) => {
                                nodes_to_plain_pre(cc)
                            }
                            _ => nodes_to_plain_pre(children),
                        };
                        let body = raw_body.strip_suffix('\n').unwrap_or(&raw_body);
                        blocks.push(format!("```{lang}\n{body}\n```"));
                    }
                    "blockquote" => {
                        let quote_text = if has_block_child(children) {
                            let mut inner = Vec::new();
                            nodes_to_blocks(children, &mut inner);
                            inner.join("\n")
                        } else {
                            nodes_to_inline(children)
                        };
                        let prefixed = quote_text
                            .trim_matches('\n')
                            .split('\n')
                            .map(|line| {
                                if line.is_empty() {
                                    ">".to_string()
                                } else {
                                    format!("> {line}")
                                }
                            })
                            .collect::<Vec<_>>()
                            .join("\n");
                        blocks.push(prefixed);
                    }
                    "ul" => collect_list_items(children, false, 1, 0, blocks),
                    "ol" => {
                        let start = node
                            .attr("start")
                            .and_then(|s| s.parse::<usize>().ok())
                            .unwrap_or(1);
                        collect_list_items(children, true, start, 0, blocks);
                    }
                    "table" => collect_table_rows(children, blocks),
                    "p" | "div" => {
                        if has_block_child(children) {
                            nodes_to_blocks(children, blocks);
                        } else {
                            let text = nodes_to_inline(children);
                            let trimmed_nl = text.trim_matches('\n');
                            blocks.push(trimmed_nl.to_string());
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    flush_inline(&mut inline_buf, blocks);
}

fn extract_code_lang(node: &HtmlNode) -> Option<String> {
    if let Some(lang) = node.attr("data-lang") {
        let clean: String = lang
            .trim()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if !clean.is_empty() {
            return Some(clean);
        }
    }
    if let Some(cls) = node.attr("class") {
        for part in cls.split_whitespace() {
            if let Some(lang) = part.strip_prefix("language-") {
                let clean: String = lang
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                    .collect();
                if !clean.is_empty() {
                    return Some(clean);
                }
            }
        }
    }
    None
}

fn collect_list_items(
    nodes: &[HtmlNode],
    ordered: bool,
    start: usize,
    indent: usize,
    blocks: &mut Vec<String>,
) {
    let mut index = start;
    let pad = "  ".repeat(indent);

    for node in nodes {
        if let HtmlNode::Element { tag, children, .. } = node {
            if tag == "li" {
                let mut inline_parts = Vec::new();
                let mut nested_lists = Vec::new();
                for child in children {
                    match child {
                        HtmlNode::Element { tag: ctag, .. }
                            if ctag == "ul" || ctag == "ol" =>
                        {
                            nested_lists.push(child);
                        }
                        _ => inline_parts.push(child.clone()),
                    }
                }
                let text = nodes_to_inline(&inline_parts).trim().to_string();
                let marker = if ordered {
                    let m = format!("{index}. ");
                    index += 1;
                    m
                } else {
                    "- ".to_string()
                };
                blocks.push(format!("{pad}{marker}{text}"));

                for nested in nested_lists {
                    if let HtmlNode::Element {
                        tag: ntag,
                        children: nchildren,
                        ..
                    } = nested
                    {
                        let nstart = nested
                            .attr("start")
                            .and_then(|s| s.parse::<usize>().ok())
                            .unwrap_or(1);
                        collect_list_items(
                            nchildren,
                            ntag == "ol",
                            nstart,
                            indent + 1,
                            blocks,
                        );
                    }
                }
            }
        }
    }
}

fn collect_table_rows(nodes: &[HtmlNode], blocks: &mut Vec<String>) {
    let mut rows: Vec<Vec<String>> = Vec::new();
    collect_tr_recursive(nodes, &mut rows);
    if rows.is_empty() {
        return;
    }

    let col_count = rows.iter().map(Vec::len).max().unwrap_or(0);
    if col_count == 0 {
        return;
    }

    let format_row = |cells: &[String]| -> String {
        let padded: Vec<&str> = (0..col_count)
            .map(|i| cells.get(i).map(String::as_str).unwrap_or(""))
            .collect();
        format!("| {} |", padded.join(" | "))
    };

    blocks.push(format_row(&rows[0]));
    let sep: Vec<&str> = vec!["---"; col_count];
    blocks.push(format!("| {} |", sep.join(" | ")));
    for row in rows.iter().skip(1) {
        blocks.push(format_row(row));
    }
}

fn collect_tr_recursive(nodes: &[HtmlNode], rows: &mut Vec<Vec<String>>) {
    for node in nodes {
        if let HtmlNode::Element { tag, children, .. } = node {
            match tag.as_str() {
                "tr" => {
                    let mut cells = Vec::new();
                    for cell in children {
                        if let HtmlNode::Element {
                            tag: ctag,
                            children: cchildren,
                            ..
                        } = cell
                        {
                            if ctag == "th" || ctag == "td" {
                                cells.push(
                                    nodes_to_inline(cchildren)
                                        .trim()
                                        .replace('\n', " ")
                                        .replace('|', "\\|"),
                                );
                            }
                        }
                    }
                    if !cells.is_empty() {
                        rows.push(cells);
                    }
                }
                "thead" | "tbody" | "tfoot" => collect_tr_recursive(children, rows),
                _ => {}
            }
        }
    }
}

fn nodes_to_inline(nodes: &[HtmlNode]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            HtmlNode::Text(t) => {
                out.push_str(&t.replace(['\u{00A0}', '\n'], " "));
            }
            HtmlNode::Element {
                tag,
                attrs,
                children,
            } => {
                out.push_str(&element_to_inline(tag, attrs, children));
            }
        }
    }
    out
}

fn element_to_inline(tag: &str, attrs: &[(String, String)], children: &[HtmlNode]) -> String {
    let attr = |key: &str| {
        attrs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    };
    match tag {
        "br" => "\n".to_string(),
        "strong" | "b" => {
            let inner = nodes_to_inline(children);
            if inner.is_empty() {
                String::new()
            } else {
                format!("**{inner}**")
            }
        }
        "em" | "i" => {
            let inner = nodes_to_inline(children);
            if inner.is_empty() {
                String::new()
            } else {
                format!("*{inner}*")
            }
        }
        "u" => {
            let inner = nodes_to_inline(children);
            if inner.is_empty() {
                String::new()
            } else {
                format!("<u>{inner}</u>")
            }
        }
        "mark" => {
            let inner = nodes_to_inline(children);
            if inner.is_empty() {
                String::new()
            } else {
                format!("<mark>{inner}</mark>")
            }
        }
        "del" | "s" | "strike" => {
            let inner = nodes_to_inline(children);
            if inner.is_empty() {
                String::new()
            } else {
                format!("~~{inner}~~")
            }
        }
        "code" => {
            let raw = nodes_to_plain_text(children);
            if raw.contains('`') {
                format!("`` {raw} ``")
            } else {
                format!("`{raw}`")
            }
        }
        "a" => {
            let label = nodes_to_inline(children);
            let safe = attr("href").map(sanitize_url).unwrap_or_default();
            if safe.is_empty() {
                label
            } else {
                format!("[{label}]({safe})")
            }
        }
        "img" => {
            let alt = attr("alt").unwrap_or("");
            let safe = attr("src").map(sanitize_url).unwrap_or_default();
            if safe.is_empty() {
                alt.to_string()
            } else {
                format!("![{alt}]({safe})")
            }
        }
        "span" => {
            let inner = nodes_to_inline(children);
            if let Some(style) = attr("style") {
                if style.to_ascii_lowercase().contains("background-color") && !inner.is_empty() {
                    return format!("<mark>{inner}</mark>");
                }
            }
            inner
        }
        _ => nodes_to_inline(children),
    }
}

fn nodes_to_plain_text(nodes: &[HtmlNode]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            HtmlNode::Text(t) => out.push_str(&t.replace('\u{00A0}', " ")),
            HtmlNode::Element { tag, children, .. } => {
                if tag == "br" {
                    out.push('\n');
                } else {
                    out.push_str(&nodes_to_plain_text(children));
                }
            }
        }
    }
    out
}

fn nodes_to_plain_pre(nodes: &[HtmlNode]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            HtmlNode::Text(t) => out.push_str(&t.replace('\u{00A0}', " ")),
            HtmlNode::Element { tag, children, .. } => match tag.as_str() {
                "br" => out.push('\n'),
                "div" | "p" => {
                    if !out.is_empty() && !out.ends_with('\n') {
                        out.push('\n');
                    }
                    out.push_str(&nodes_to_plain_pre(children));
                    if !out.ends_with('\n') {
                        out.push('\n');
                    }
                }
                _ => out.push_str(&nodes_to_plain_pre(children)),
            },
        }
    }
    out
}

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
