use crate::locale::RteLocale;

use super::types::{RichTextCommand, RichTextMode};

/// Validates and sanitizes a URL against safe schemes (`http://`, `https://`, `mailto:`, `/`, `#`).
/// Returns an empty string when the URL uses an unsafe or unrecognized scheme (e.g. `javascript:`).
#[must_use]
pub fn sanitize_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    // Normalize for the safety check: drop ASCII whitespace/control characters
    // (which browsers ignore inside schemes) and map backslashes to forward
    // slashes (browsers treat `\` like `/` in URLs, so `/\evil.com` and
    // `\/\evil.com` are protocol-relative), then lowercase.
    let normalized: String = trimmed
        .chars()
        .filter(|c| !c.is_ascii_control() && !c.is_whitespace())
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
    join_classes(&["sd-rte__control", active_cls, disabled_cls])
}

#[must_use]
pub(crate) fn rte_toolbar_class(sticky: bool) -> String {
    let sticky_cls = if sticky {
        "sticky top-0 z-layer-sticky"
    } else {
        ""
    };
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
    locale: &RteLocale,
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
    locale: &RteLocale,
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

pub(crate) const JS_ACTIVE_FORMATS_HELPER: &str = "const queryActiveFormats=(el)=>{const c=(n)=>{try{return document.queryCommandState(n)?'1':'0';}catch(_){return '0';}};let hl=0,h1=0,h2=0,h3=0,bq=0,pre=0;const s=window.getSelection();let n=s&&s.rangeCount>0?s.anchorNode:null;if(n&&el.contains(n)){while(n&&n!==el){if(n.nodeType===1){const t=n.tagName.toLowerCase();if(t==='mark')hl=1;else if(t==='h1')h1=1;else if(t==='h2')h2=1;else if(t==='h3')h3=1;else if(t==='blockquote')bq=1;else if(t==='pre')pre=1;}n=n.parentNode;}}return c('bold')+c('italic')+c('underline')+c('strikeThrough')+hl+h1+h2+h3+bq+c('insertUnorderedList')+c('insertOrderedList')+pre;};";

pub(crate) const JS_SYNC_HTML_SCRIPT: &str = "const[i,h]=await dioxus.recv(),e=document.getElementById(i);if(!e)return 0;if(document.activeElement===e||e.innerHTML===h)return 1;e.innerHTML=h;return 1;";

pub(crate) const JS_READ_SELECTION_SCRIPT: &str = "const t=document.getElementById(await dioxus.recv());if(!t)return null;const s=t.selectionStart??t.value.length,e=t.selectionEnd??t.value.length;return[t.value.slice(0,s),t.value.slice(s,e),t.value.slice(e)];";

pub(crate) const JS_WRITE_SELECTION_SCRIPT: &str = "const[i,v,s,e]=await dioxus.recv(),t=document.getElementById(i);if(t){t.value=v;t.focus();t.setSelectionRange(s,e);}";

pub(crate) fn wysiwyg_query_formats_script() -> String {
    format!(
        "{JS_ACTIVE_FORMATS_HELPER}const e=document.getElementById(await dioxus.recv());return e?queryActiveFormats(e):\"\";"
    )
}

pub(crate) fn wysiwyg_read_state_script() -> String {
    format!(
        "{JS_ACTIVE_FORMATS_HELPER}const e=document.getElementById(await dioxus.recv());if(e&&!e.innerHTML.replace(/<br\\s*\\/?>/gi,'').trim())e.innerHTML='';return e?[e.innerHTML||\"\",queryActiveFormats(e)]:[\"\",\"\"];"
    )
}

pub(crate) fn wysiwyg_exec_script() -> String {
    format!(
        r#"{JS_ACTIVE_FORMATS_HELPER}const u=(r)=>{{if(!r)return null;const t=r.trim();if(!t)return null;const n=t.replace(/[\u0000-\u001F\u007F\s]+/g,'').replace(/\\/g,'/').toLowerCase();return(n.startsWith('http://')||n.startsWith('https://')||n.startsWith('mailto:')||(n.startsWith('/')&&!n.startsWith('//'))||n.startsWith('#'))?t:null;}};const[id,cmd,a1,a2,a3,a4]=await dioxus.recv(),el=document.getElementById(id);if(!el)return["",""];el.focus();const M={{bold:'bold',italic:'italic',underline:'underline',strike:'strikeThrough',clear:'removeFormat',h1:'<h1>',h2:'<h2>',h3:'<h3>',h4:'<h4>',h5:'<h5>',h6:'<h6>',p:'<p>',blockquote:'<blockquote>',ul:'insertUnorderedList',ol:'insertOrderedList',pre:'<pre>'}},m=M[cmd];if(cmd==='clear'){{document.execCommand('removeFormat',false,null);for(const x of el.querySelectorAll('mark')){{const p=x.parentNode;while(x.firstChild)p.insertBefore(x.firstChild,x);p.removeChild(x);}}const cs=window.getSelection();let cn=cs&&cs.rangeCount>0?cs.anchorNode:null;while(cn&&cn!==el){{if(cn.nodeType===1){{const tn=cn.tagName.toLowerCase();if(tn==='ul'){{try{{if(document.queryCommandState('insertUnorderedList'))document.execCommand('insertUnorderedList',false,null);}}catch(_){{}}}}else if(tn==='ol'){{try{{if(document.queryCommandState('insertOrderedList'))document.execCommand('insertOrderedList',false,null);}}catch(_){{}}}}else if(tn==='blockquote'||tn==='pre'){{try{{document.execCommand('formatBlock',false,'<p>');}}catch(_){{}}}}}}cn=cn.parentNode;}}try{{document.execCommand('formatBlock',false,'<p>');}}catch(_){{}}}}else if(typeof m==='string')document.execCommand(m[0]==='<'?'formatBlock':m,false,m[0]==='<'?m:null);else if(cmd==='highlight'){{const s=window.getSelection();if(s&&s.rangeCount>0){{const r=s.getRangeAt(0);let n=s.anchorNode,mk=null;while(n&&n!==el){{if(n.nodeType===1&&n.tagName.toLowerCase()==='mark'){{mk=n;break;}}n=n.parentNode;}}if(mk){{const p=mk.parentNode;while(mk.firstChild)p.insertBefore(mk.firstChild,mk);p.removeChild(mk);}}else if(!r.collapsed){{const m=document.createElement('mark');try{{r.surroundContents(m);}}catch(_){{m.appendChild(r.extractContents());r.insertNode(m);}}s.removeAllRanges();const nr=document.createRange();nr.selectNodeContents(m);s.addRange(nr);}}}}}}else if(cmd==='link'){{const sf=u(prompt(a1));if(sf){{const s=window.getSelection();if(s&&s.isCollapsed){{const a=document.createElement('a');a.href=sf;a.textContent=sf;const r=s.rangeCount>0?s.getRangeAt(0):null;if(r){{r.insertNode(a);r.setStartAfter(a);r.collapse(true);}}}}else document.execCommand('createLink',false,sf);}}}}else if(cmd==='image'){{const sf=u(prompt(a1));if(sf)document.execCommand('insertImage',false,sf);}}else if(cmd==='table'){{const tb=document.createElement('table'),th=document.createElement('thead'),tr=document.createElement('tr'),bd=document.createElement('tbody'),br=document.createElement('tr');for(const l of[a1,a2]){{const c=document.createElement('th');c.textContent=l;tr.appendChild(c);}}th.appendChild(tr);for(const l of[a3,a4]){{const c=document.createElement('td');c.textContent=l;br.appendChild(c);}}bd.appendChild(br);tb.appendChild(th);tb.appendChild(bd);const s=window.getSelection();if(s&&s.rangeCount>0){{const r=s.getRangeAt(0);r.deleteContents();r.insertNode(tb);}}else el.appendChild(tb);}}return[el.innerHTML||"",queryActiveFormats(el)];"#
    )
}

#[cfg(test)]
mod tests {
    use super::wysiwyg_exec_script;

    /// The JS `u()` URL sanitizer must run ALL of its checks (including the
    /// root-relative `/` and fragment `#` cases) against the NORMALIZED
    /// string, mirroring Rust `sanitize_url` (review E6): `/\evil.com`
    /// normalizes to `//evil.com` (backslashes map to slashes, browsers
    /// resolve it protocol-relative) and must be rejected.
    #[test]
    fn url_helper_checks_normalized_string_for_relative_urls() {
        let script = wysiwyg_exec_script();
        assert!(
            script.contains("n.startsWith('/')&&!n.startsWith('//')"),
            "root-relative check must use the normalized string: {script}"
        );
        assert!(
            script.contains("n.startsWith('#')"),
            "fragment check must use the normalized string: {script}"
        );
        assert!(
            !script.contains("t.startsWith('/')") && !script.contains("t.startsWith('#')"),
            "no scheme check may run against the raw trimmed string: {script}"
        );
        // The normalization itself must strip control chars/whitespace and
        // map backslashes to slashes before the checks.
        assert!(
            script.contains(r#"replace(/[\u0000-\u001F\u007F\s]+/g,'')"#),
            "normalization must strip whitespace and control chars: {script}"
        );
        assert!(
            script.contains("replace(/\\\\/g,'/')"),
            "normalization must map backslashes to slashes: {script}"
        );
    }

    /// The `clear` branch must revert block-level formatting (lists,
    /// blockquote, pre) in addition to inline marks (#154). The logic runs
    /// browser-side, so this asserts the emitted script wires the reverts.
    #[test]
    fn clear_branch_reverts_block_formatting() {
        let script = wysiwyg_exec_script();
        let clear_branch = script
            .split("cmd==='clear'")
            .nth(1)
            .expect("clear branch present");
        assert!(
            clear_branch.contains("insertUnorderedList"),
            "clear must toggle unordered lists off: {clear_branch}"
        );
        assert!(
            clear_branch.contains("insertOrderedList"),
            "clear must toggle ordered lists off: {clear_branch}"
        );
        assert!(
            clear_branch.contains("formatBlock"),
            "clear must reset block elements to <p>: {clear_branch}"
        );
    }
}
