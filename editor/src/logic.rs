use crate::locale::RteLocale;

use super::types::{RichTextCommand, RichTextMode};

/// Validates and sanitizes a URL against safe schemes (`http://`, `https://`, `mailto:`, `/`, `#`).
/// Returns an empty string when the URL uses an unsafe or unrecognized scheme (e.g. `javascript:`).
///
/// Delegates to [`convert::sanitize::normalize_url`] (issue #167): the URL
/// policy of the crate is a single implementation, shared by the HTML
/// import/export pipeline and this historical entry point (#106 regression
/// rule lives there permanently).
#[must_use]
pub fn sanitize_url(url: &str) -> String {
    crate::convert::sanitize::normalize_url(url)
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
///
/// Delegates UTF-16 conversion to [`crate::selection::byte_to_utf16`] so
/// multi-byte and emoji offsets follow the single boundary-safe implementation
/// (issue #171).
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
    let base_utf16 = crate::selection::byte_to_utf16(before, before.len());
    let repl_utf16 = crate::selection::byte_to_utf16(&replacement, replacement.len());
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

/// Browser-side projection walker mirroring the `Doc::text()` position
/// basis (issue #177): the command layer addresses selections as byte
/// offsets into the plain-text projection (blocks joined with `\n`, quote/
/// list-item children joined with `\n`, list items joined with `\n`, table
/// rows joined with `\n` and cells with `" | "`, `<br>` as `\n`, `<img>` as
/// its alt text, code blocks as their literal text, `<hr>` as nothing).
/// The selection bridge needs the same rules in the DOM so toolbar commands
/// receive the caret/selection the user actually sees.
///
/// `sdProj(root)` walks the tree once and returns:
/// - `segs`: every non-empty text node as `{el, t, s, e}` (projected start/
///   end offsets);
/// - `childOff`: per container element, the projected offset at each child
///   boundary (element-anchored selections).
///
/// `sdPointOf(p, node, offset)` maps a DOM selection point to its projected
/// offset (or `-1` when the point is not inside the projection); `sdLocate`
/// maps a projected offset back to a `[textNode, offset]` pair for caret
/// placement (null on a doc without text nodes). Offsets are UTF-16 code
/// units (the JS-native basis); the Rust side converts to/from the UTF-8
/// byte basis with `selection::utf16_to_byte`/`byte_to_utf16`.
///
/// Shapes the walker does not know (foreign pasted markup beyond the
/// sanitized import's normalization) degrade to approximations — the Rust
/// side clamps every offset into the doc, so a mis-projection can at worst
/// address a neighbouring block, never corrupt the doc.
pub(crate) const JS_PROJECTION_HELPER: &str = r#"
const SD_BLOCKY={P:1,DIV:1,H1:1,H2:1,H3:1,H4:1,H5:1,H6:1,BLOCKQUOTE:1,PRE:1,UL:1,OL:1,LI:1,TABLE:1,HR:1};
function sdProj(root){
  const segs=[],childOff=new Map();
  let count=0;
  function text(t,el){if(t)segs.push({el:el,t:t,s:count,e:count+t.length});count+=t.length;}
  function marks(el){
    const arr=el.childNodes;
    for(let i=0;i<arr.length;i++){
      const c=arr[i];
      if(c.nodeType===3)text(c.nodeValue,c);
      else if(c.nodeType===1){const t=c.tagName;if(t==='BR')count+=1;else if(t==='IMG')count+=(c.getAttribute('alt')||'').length;else marks(c);}
    }
  }
  function kids(el,join){
    const arr=el.childNodes,offs=[];
    let first=true;
    for(let i=0;i<arr.length;i++){
      offs.push(count);
      const c=arr[i];
      if(c.nodeType===3){text(c.nodeValue,c);continue;}
      if(c.nodeType!==1)continue;
      const t=c.tagName;
      if(SD_BLOCKY[t]){if(join&&!first)count+=1;first=false;block(c);}
      else marks(c);
    }
    offs.push(count);
    childOff.set(el,offs);
  }
  function block(el){
    const t=el.tagName;
    if(t==='PRE'){text(el.textContent||'',el);return;}
    if(t==='HR')return;
    if(t==='UL'||t==='OL'){
      const arr=el.childNodes,offs=[];
      let li=0;
      for(let i=0;i<arr.length;i++){
        const c=arr[i];
        if(c.nodeType===1&&c.tagName==='LI'){
          offs.push(count);
          if(li>0)count+=1;
          li++;
          kids(c,true);
        }
      }
      offs.push(count);
      childOff.set(el,offs);
      return;
    }
    if(t==='TABLE'){
      const rows=[];
      for(const sec of el.childNodes){
        if(sec.nodeType!==1)continue;
        if(sec.tagName==='TR')rows.push(sec);
        else if(sec.tagName==='THEAD'||sec.tagName==='TBODY'||sec.tagName==='TABLE'){
          for(const c of sec.childNodes){if(c.nodeType===1&&c.tagName==='TR')rows.push(c);}
        }
      }
      for(let ri=0;ri<rows.length;ri++){
        const r=rows[ri];
        if(ri>0)count+=1;
        const cells=[];
        for(const c of r.childNodes){if(c.nodeType===1&&(c.tagName==='TD'||c.tagName==='TH'))cells.push(c);}
        for(let ci=0;ci<cells.length;ci++){
          const cell=cells[ci];
          if(ci>0)count+=3;
          const arr=cell.childNodes,offs=[];
          for(let i=0;i<arr.length;i++){
            offs.push(count);
            const g=arr[i];
            if(g.nodeType===3)text(g.nodeValue,g);
            else if(g.nodeType===1)block(g);
          }
          offs.push(count);
          childOff.set(cell,offs);
        }
      }
      return;
    }
    if(t==='BLOCKQUOTE'||t==='LI'){kids(el,true);return;}
    marks(el);
  }
  kids(root,true);
  return{segs:segs,childOff:childOff};
}
function sdPointOf(p,node,offset){
  if(!node)return -1;
  const co=p.childOff.get(node);
  if(co){const i=Math.max(0,Math.min(offset,co.length-1));return co[i];}
  for(const s of p.segs){if(s.el===node)return s.s+Math.max(0,Math.min(offset,s.t.length));}
  return -1;
}
function sdLocate(p,pos){
  for(const s of p.segs){if(pos>=s.s&&pos<=s.e)return[s.el,Math.max(0,Math.min(pos-s.s,s.t.length))];}
  let prev=null;
  for(const s of p.segs){if(s.e<=pos)prev=s;}
  if(prev)return[prev.el,prev.t.length];
  if(p.segs.length)return[p.segs[0].el,0];
  return null;
}
"#;

pub(crate) const JS_READ_SELECTION_SCRIPT: &str = "const t=document.getElementById(await dioxus.recv());if(!t)return null;const s=t.selectionStart??t.value.length,e=t.selectionEnd??t.value.length;return[t.value.slice(0,s),t.value.slice(s,e),t.value.slice(e)];";

pub(crate) const JS_WRITE_SELECTION_SCRIPT: &str = "const[i,v,s,e]=await dioxus.recv(),t=document.getElementById(i);if(t){t.value=v;t.focus();t.setSelectionRange(s,e);}";

pub(crate) fn wysiwyg_query_formats_script() -> String {
    format!(
        "{JS_ACTIVE_FORMATS_HELPER}const e=document.getElementById(await dioxus.recv());return e?queryActiveFormats(e):\"\";"
    )
}

/// Reads the WYSIWYG element state for the guarded DOM-read tasks:
/// `[innerHTML, activeFormatFlags, selStart, selEnd]`. The selection pair
/// are projected-offset (UTF-16) bounds of the current DOM selection in the
/// `Doc::text()` basis (min/max), or `-1,-1` when the selection is not
/// addressable inside the element (issue #177 selection bridge). The Rust
/// side converts to the UTF-8 byte basis and clamps into the parsed doc.
pub(crate) fn wysiwyg_read_state_script() -> String {
    concat!(
        JS_ACTIVE_FORMATS_HELPER,
        JS_PROJECTION_HELPER,
        "const e=document.getElementById(await dioxus.recv());",
        "if(!e)return['','','',-1,-1];",
        "if(!e.innerHTML.replace(/<br\\s*\\/?>/gi,'').trim())e.innerHTML='';",
        "const s=window.getSelection();let a=-1,b=-1;",
        "if(s&&s.rangeCount>0){const r=s.getRangeAt(0);",
        "const p=sdProj(e);",
        "const o1=sdPointOf(p,r.startContainer,r.startOffset),o2=sdPointOf(p,r.endContainer,r.endOffset);",
        "if(o1>=0&&o2>=0){a=Math.min(o1,o2);b=Math.max(o1,o2);}}",
        "return[e.innerHTML||'',queryActiveFormats(e),a,b];"
    )
    .to_string()
}

/// Writes a command-layer result back into the WYSIWYG element and restores
/// the selection (issue #177): `[id, html, selStart, selEnd]` — the new
/// `doc_to_html` output plus the committed transaction's selection in
/// projected-offset (UTF-16) coordinates. Returns `[ok, activeFormatFlags]`
/// with the format flags queried *after* the write and selection placement,
/// so the toolbar's active states reflect the new selection.
pub(crate) fn wysiwyg_apply_script() -> String {
    concat!(
        JS_ACTIVE_FORMATS_HELPER,
        JS_PROJECTION_HELPER,
        "const[id,h,s,e]=await dioxus.recv(),el=document.getElementById(id);",
        "if(!el)return[0,''];",
        "el.innerHTML=h;",
        "el.focus();",
        "let ok=0;",
        "const p=sdProj(el),p1=sdLocate(p,s),p2=sdLocate(p,e),sel=window.getSelection();",
        "if(sel){const r=document.createRange();",
        "if(p1&&p2){r.setStart(p1[0],p1[1]);r.setEnd(p2[0],p2[1]);ok=1;}",
        "else{r.selectNodeContents(el);r.collapse(true);ok=1;}",
        "sel.removeAllRanges();sel.addRange(r);}",
        "return[ok,queryActiveFormats(el)];"
    )
    .to_string()
}

/// Asks the browser prompt for a command argument (link/image URL) and
/// returns the typed value (empty string on cancel). The URL policy stays
/// in Rust (`sanitize_url`); the script only collects input — the old
/// `document.execCommand` blob is gone (issue #177).
pub(crate) fn wysiwyg_prompt_script() -> String {
    concat!("const m=await dioxus.recv(),v=window.prompt(m);return v==null?'':v;").to_string()
}

pub(crate) fn wysiwyg_exec_script() -> String {
    format!(
        r#"{JS_ACTIVE_FORMATS_HELPER}const u=(r)=>{{if(!r)return null;const t=r.trim();if(!t)return null;const n=t.replace(/[\u0000-\u001F\u007F\s]+/g,'').replace(/\\/g,'/').toLowerCase();return(n.startsWith('http://')||n.startsWith('https://')||n.startsWith('mailto:')||(n.startsWith('/')&&!n.startsWith('//'))||n.startsWith('#'))?t:null;}};const[id,cmd,a1,a2,a3,a4]=await dioxus.recv(),el=document.getElementById(id);if(!el)return["",""];el.focus();const M={{bold:'bold',italic:'italic',underline:'underline',strike:'strikeThrough',clear:'removeFormat',h1:'<h1>',h2:'<h2>',h3:'<h3>',h4:'<h4>',h5:'<h5>',h6:'<h6>',p:'<p>',blockquote:'<blockquote>',ul:'insertUnorderedList',ol:'insertOrderedList',pre:'<pre>'}},m=M[cmd];if(cmd==='clear'){{document.execCommand('removeFormat',false,null);for(const x of el.querySelectorAll('mark')){{const p=x.parentNode;while(x.firstChild)p.insertBefore(x.firstChild,x);p.removeChild(x);}}const cs=window.getSelection();let cn=cs&&cs.rangeCount>0?cs.anchorNode:null;while(cn&&cn!==el){{if(cn.nodeType===1){{const tn=cn.tagName.toLowerCase();if(tn==='ul'){{try{{if(document.queryCommandState('insertUnorderedList'))document.execCommand('insertUnorderedList',false,null);}}catch(_){{}}}}else if(tn==='ol'){{try{{if(document.queryCommandState('insertOrderedList'))document.execCommand('insertOrderedList',false,null);}}catch(_){{}}}}else if(tn==='blockquote'||tn==='pre'){{try{{document.execCommand('formatBlock',false,'<p>');}}catch(_){{}}}}}}cn=cn.parentNode;}}try{{document.execCommand('formatBlock',false,'<p>');}}catch(_){{}}}}else if(typeof m==='string')document.execCommand(m[0]==='<'?'formatBlock':m,false,m[0]==='<'?m:null);else if(cmd==='highlight'){{const s=window.getSelection();if(s&&s.rangeCount>0){{const r=s.getRangeAt(0);let n=s.anchorNode,mk=null;while(n&&n!==el){{if(n.nodeType===1&&n.tagName.toLowerCase()==='mark'){{mk=n;break;}}n=n.parentNode;}}if(mk){{const p=mk.parentNode;while(mk.firstChild)p.insertBefore(mk.firstChild,mk);p.removeChild(mk);}}else if(!r.collapsed){{const m=document.createElement('mark');try{{r.surroundContents(m);}}catch(_){{m.appendChild(r.extractContents());r.insertNode(m);}}s.removeAllRanges();const nr=document.createRange();nr.selectNodeContents(m);s.addRange(nr);}}}}}}else if(cmd==='link'){{const sf=u(prompt(a1));if(sf){{const s=window.getSelection();if(s&&s.isCollapsed){{const a=document.createElement('a');a.href=sf;a.textContent=sf;const r=s.rangeCount>0?s.getRangeAt(0):null;if(r){{r.insertNode(a);r.setStartAfter(a);r.collapse(true);}}}}else document.execCommand('createLink',false,sf);}}}}else if(cmd==='image'){{const sf=u(prompt(a1));if(sf)document.execCommand('insertImage',false,sf);}}else if(cmd==='table'){{const tb=document.createElement('table'),th=document.createElement('thead'),tr=document.createElement('tr'),bd=document.createElement('tbody'),br=document.createElement('tr');for(const l of[a1,a2]){{const c=document.createElement('th');c.textContent=l;tr.appendChild(c);}}th.appendChild(tr);for(const l of[a3,a4]){{const c=document.createElement('td');c.textContent=l;br.appendChild(c);}}bd.appendChild(br);tb.appendChild(th);tb.appendChild(bd);const s=window.getSelection();if(s&&s.rangeCount>0){{const r=s.getRangeAt(0);r.deleteContents();r.insertNode(tb);}}else el.appendChild(tb);}}return[el.innerHTML||"",queryActiveFormats(el)];"#
    )
}

#[cfg(test)]
mod tests {
    use super::{wysiwyg_apply_script, wysiwyg_exec_script, wysiwyg_prompt_script, wysiwyg_read_state_script, JS_PROJECTION_HELPER};

    /// The DOM-read script must report the selection as projected offsets
    /// (issue #177 selection bridge): the 4-element result shape plus the
    /// projection walker wiring.
    #[test]
    fn read_state_script_reports_selection_offsets() {
        let script = wysiwyg_read_state_script();
        assert!(
            script.contains("return[e.innerHTML||'',queryActiveFormats(e),a,b];"),
            "read state must return [html, flags, selStart, selEnd]: {script}"
        );
        assert!(script.contains("sdPointOf(p,r.startContainer,r.startOffset)"));
        assert!(script.contains("sdPointOf(p,r.endContainer,r.endOffset)"));
        // Unaddressable selections degrade to -1 sentinels (the Rust side
        // clamps them into the doc).
        assert!(script.contains("let a=-1,b=-1;"));
    }

    /// The apply script writes the command-layer HTML back and restores the
    /// selection through the same projection basis, returning the post-write
    /// format flags for the toolbar states.
    #[test]
    fn apply_script_writes_html_and_places_selection() {
        let script = wysiwyg_apply_script();
        assert!(script.contains("el.innerHTML=h;"), "apply must write the html");
        assert!(script.contains("sdLocate(p,s)"), "apply must place the selection start");
        assert!(script.contains("sdLocate(p,e)"), "apply must place the selection end");
        assert!(script.contains("sel.addRange(r);"), "apply must commit the DOM range");
        // Empty-doc fallback: collapse into the element instead of failing.
        assert!(script.contains("r.selectNodeContents(el);r.collapse(true);"));
        assert!(
            script.contains("return[ok,queryActiveFormats(el)];"),
            "apply must report ok + post-write format flags"
        );
        // The legacy execCommand blob must not be part of the new path.
        assert!(
            !script.contains("document.execCommand"),
            "the apply path must not use document.execCommand (issue #177)"
        );
    }

    /// The prompt script only collects input; the URL policy stays in Rust.
    #[test]
    fn prompt_script_collects_input_only() {
        let script = wysiwyg_prompt_script();
        assert!(script.contains("window.prompt(m)"));
        assert!(script.contains("v==null?'':v"), "cancel maps to the empty string");
        assert!(!script.contains("execCommand"));
    }

    /// The projection walker must mirror the `Doc::text()` separator rules:
    /// `\n` between blocks/items/rows, `" | "` (3 chars) between table
    /// cells, `\n` for `<br>`, alt text for `<img>`, literal text for
    /// `<pre>`, nothing for `<hr>`.
    #[test]
    fn projection_helper_mirrors_the_doc_text_rules() {
        assert!(JS_PROJECTION_HELPER.contains("count+=3"), "cell separator ' | '");
        assert!(JS_PROJECTION_HELPER.contains("count+=1"), "block separator '\\n'");
        assert!(JS_PROJECTION_HELPER.contains("if(t==='BR')count+=1"), "<br> projects to '\\n'");
        assert!(
            JS_PROJECTION_HELPER.contains("(c.getAttribute('alt')||'').length"),
            "<img> projects to its alt text"
        );
        assert!(
            JS_PROJECTION_HELPER.contains("if(t==='PRE'){text(el.textContent||'',el);return;}"),
            "code blocks project to their literal text"
        );
        assert!(
            JS_PROJECTION_HELPER.contains("if(t==='HR')return;"),
            "<hr> contributes no text"
        );
        // Table rows are collected per section (thead/tbody/bare), never
        // via a subtree query that would double-count nested tables.
        assert!(
            !JS_PROJECTION_HELPER.contains("querySelectorAll"),
            "nested tables must not be double-counted by a subtree row query"
        );
    }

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
