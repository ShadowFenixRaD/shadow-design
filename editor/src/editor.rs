use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use dioxus::prelude::*;

use crate::locale::use_rte_locale;

use super::logic::{
    compute_markdown_command_edit, rte_body_class, rte_root_class, wysiwyg_apply_script,
    wysiwyg_prompt_script, wysiwyg_query_formats_script, wysiwyg_read_state_script,
    JS_READ_SELECTION_SCRIPT, JS_SYNC_HTML_SCRIPT, JS_WRITE_SELECTION_SCRIPT,
};
use super::toolbar::DefaultRichTextToolbar;
use super::types::{ActiveFormats, RichTextCommand, RichTextMode};
use crate::commands::CommandArgs;
use crate::selection::{byte_to_utf16, utf16_to_byte};
use crate::transform::Range;
use crate::{doc_to_html, doc_to_markdown, html_to_doc, markdown_to_html, sanitize_url, DocStore};

/// Rich text editor supporting WYSIWYG editing, raw Markdown mode, and Split view.
#[component]
pub fn RichTextEditor(
    #[props(optional)] value: Option<Signal<String>>,
    #[props(default)] placeholder: Option<String>,
    #[props(default = true)] editable: bool,
    #[props(default = true)] sticky_toolbar: bool,
    #[props(default = true)] show_toolbar: bool,
    #[props(default)] toolbar: Option<Element>,
    /// Initial editing mode only: this prop is read once at mount and does not
    /// react to later changes. Switch modes via the toolbar mode switcher.
    #[props(default)]
    mode: Option<RichTextMode>,
    #[props(default)] min_height: Option<String>,
    #[props(default)] on_change: Option<EventHandler<String>>,
    #[props(default)] class: String,
) -> Element {
    let mut value = crate::util::use_controllable_signal(value, String::new);
    let mut current_mode = use_signal(|| mode.unwrap_or(RichTextMode::Wysiwyg));
    let mut last_internal_md = use_signal(|| None::<String>);
    let mut last_mode = use_signal(|| *current_mode.peek());
    let mut active_formats = use_signal(ActiveFormats::default);

    // Issue #177: the live doc model behind the pure #168 command layer.
    // `DocStore::apply` is its single mutation entry point — the component
    // never touches the doc directly. Zero-config: a store that is only ever
    // `sync`ed behaves as a plain doc/selection holder until the first
    // command commits.
    let doc_store = use_signal(DocStore::default);

    // Generation counter coordinating the fire-and-forget `document::eval`
    // tasks (issue #148): every oninput DOM-read task and every effect-driven
    // innerHTML sync bumps the generation; a task that observes an advanced
    // generation aborts its state write so a stale DOM snapshot can never
    // overwrite newer content. NOTE: the original race could not be
    // runtime-confirmed in a webview (uncertain finding); this is defensive
    // ordering insurance.
    let dom_generation = use_signal(|| Arc::new(AtomicU64::new(0)));

    let locale = use_rte_locale();
    let effective_placeholder = placeholder.unwrap_or_else(|| locale.rte_placeholder.clone());
    let h_style = min_height.unwrap_or_else(|| "240px".to_string());
    let editor_id = crate::util::use_unique_id("rte", None);
    let md_id = format!("{editor_id}-md");

    let resolved = crate::util::resolve_component_theme("rich_text", None, &class, "");
    let root_cls = rte_root_class(
        &resolved.base_override,
        &resolved.radius_class,
        &resolved.glow_class,
        &resolved.class_modifiers,
        &class,
    );

    let eid_effect = editor_id.clone();
    let gen_effect = dom_generation.read().clone();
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
                let gen = gen_effect.clone();
                // Claim a generation for this sync: any in-flight oninput read
                // task will see the advance and skip its stale `value.set`.
                let my_gen = gen.fetch_add(1, Ordering::SeqCst) + 1;
                spawn(async move {
                    for attempt in 0..10u32 {
                        // Abort if a newer input/sync superseded this task.
                        if gen.load(Ordering::SeqCst) != my_gen {
                            break;
                        }
                        if attempt > 0 {
                            crate::util::sleep_ms(50).await;
                        }
                        let eval = document::eval(JS_SYNC_HTML_SCRIPT);
                        if eval.send([el_id.clone(), html.clone()]).is_err() {
                            continue;
                        }
                        match eval.await {
                            // 1 = written or intentionally skipped (focused/no-op); 0 = element
                            // missing or eval failed, so retry up to a bounded number of times.
                            Ok(res) if res.as_i64() == Some(1) => break,
                            _ => continue,
                        }
                    }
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
                let eval = document::eval(&wysiwyg_query_formats_script());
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
        let doc_store_cmd = doc_store;
        let gen_cmd = dom_generation.read().clone();
        EventHandler::new(move |cmd: RichTextCommand| {
            if !editable {
                return;
            }
            let mode_now = *current_mode.peek();
            let el_id = eid.clone();
            let textarea_id = mid.clone();
            let loc = locale_for_cmd.clone();
            let mut doc_store = doc_store_cmd;
            let gen = gen_cmd.clone();

            spawn(async move {
                if mode_now == RichTextMode::Markdown {
                    let read_eval = document::eval(JS_READ_SELECTION_SCRIPT);
                    let _ = read_eval.send(textarea_id.clone());
                    if let Ok(res) = read_eval.await {
                        if let Some(arr) = res.as_array() {
                            let before = arr.first().and_then(|v| v.as_str()).unwrap_or("");
                            let selected = arr.get(1).and_then(|v| v.as_str()).unwrap_or("");
                            let after = arr.get(2).and_then(|v| v.as_str()).unwrap_or("");
                            let (new_md, sel_start, sel_end) =
                                compute_markdown_command_edit(&cmd, before, selected, after, &loc);
                            value.set(new_md.clone());
                            if let Some(cb) = on_change {
                                cb.call(new_md.clone());
                            }
                            let write_eval = document::eval(JS_WRITE_SELECTION_SCRIPT);
                            let _ = write_eval.send((textarea_id, new_md, sel_start, sel_end));
                            let _ = write_eval.await;
                        }
                    }
                    return;
                }

                // WYSIWYG/Split: route the command through the pure #168
                // command layer and commit it via `DocStore::apply` (issue
                // #177): read the live DOM projection, import through the
                // HTML pipeline, apply the transaction to the store, then
                // write the result back with the committed selection
                // restored. The legacy `document.execCommand` blob is gone.
                // Claim a generation so in-flight DOM-read tasks cannot
                // clobber the command write with a stale snapshot (#148).
                let my_gen = gen.fetch_add(1, Ordering::SeqCst) + 1;
                // 1. Read the live DOM state: [html, flags, selStart, selEnd].
                let read_eval = document::eval(&wysiwyg_read_state_script());
                let _ = read_eval.send(el_id.clone());
                let read_res = match read_eval.await {
                    Ok(res) => res,
                    Err(_) => return,
                };
                // Abort if a newer input (or an effect sync) superseded this
                // command while the DOM read was in flight.
                if gen.load(Ordering::SeqCst) != my_gen {
                    return;
                }
                let Some(arr) = read_res.as_array() else {
                    return;
                };
                let html = arr.first().and_then(|v| v.as_str()).unwrap_or("");
                // 2. Import the snapshot through the HTML pipeline — the same
                // path browser-native paste lands on — and adopt it into the
                // store. The projected selection arrives in UTF-16 offsets on
                // the `Doc::text()` basis and converts to the byte basis;
                // -1 sentinels mean "not addressable" and degrade to the doc
                // start (the store clamps everything into the doc anyway).
                let doc = html_to_doc(html);
                let text = doc.text();
                let sel_a = arr
                    .get(2)
                    .and_then(|v| v.as_f64())
                    .map(|f| f as i64)
                    .unwrap_or(-1);
                let sel_b = arr
                    .get(3)
                    .and_then(|v| v.as_f64())
                    .map(|f| f as i64)
                    .unwrap_or(-1);
                let sel = if sel_a >= 0 && sel_b >= 0 {
                    Range::new(
                        utf16_to_byte(&text, sel_a as usize),
                        utf16_to_byte(&text, sel_b as usize),
                    )
                } else {
                    Range::collapsed(0)
                };
                doc_store.write().sync(doc, sel);
                // 3. Command arguments: the prompt script only collects input
                // — the URL policy stays in Rust (`sanitize_url`, issue
                // #177). Cancel or unsafe scheme declines the command; the
                // DOM stays untouched.
                let mut args = CommandArgs::default();
                if matches!(
                    cmd,
                    RichTextCommand::InsertLink | RichTextCommand::InsertImage
                ) {
                    let prompt_msg = if matches!(cmd, RichTextCommand::InsertLink) {
                        loc.rte_link_prompt.clone()
                    } else {
                        loc.rte_image_prompt.clone()
                    };
                    let prompt_eval = document::eval(&wysiwyg_prompt_script());
                    let _ = prompt_eval.send(prompt_msg);
                    let raw = match prompt_eval.await {
                        Ok(res) => res.as_str().unwrap_or("").to_string(),
                        Err(_) => return,
                    };
                    if gen.load(Ordering::SeqCst) != my_gen {
                        return;
                    }
                    let url = sanitize_url(&raw);
                    if url.is_empty() {
                        return;
                    }
                    if matches!(cmd, RichTextCommand::InsertLink) {
                        args.href = Some(url);
                    } else {
                        args.src = Some(url);
                    }
                }
                if matches!(cmd, RichTextCommand::InsertTable) {
                    // Issue #303: seed the legacy locale table labels through
                    // the component-side args population — the pure command
                    // layer stays locale-free. Markdown mode already seeds the
                    // same labels via `compute_markdown_command_edit`.
                    args.table_header_1 = Some(loc.rte_table_header_1.clone());
                    args.table_header_2 = Some(loc.rte_table_header_2.clone());
                    args.table_cell_1 = Some(loc.rte_table_cell_1.clone());
                    args.table_cell_2 = Some(loc.rte_table_cell_2.clone());
                }
                args.stored_marks = doc_store.read().stored_marks();
                // 4. The single mutation entry point: the command's
                // transaction commits through `DocStore::apply`, adopting the
                // selection already mapped through the composed StepMap chain
                // and the pending storedMarks (issue #210).
                if !doc_store.write().apply_command(&cmd, &args) {
                    // Declined command: no commit, no DOM write.
                    return;
                }
                // 5. Write the transaction result back into the DOM and
                // restore the committed selection; the script reports the
                // post-write format flags for the toolbar states.
                let out_html;
                let out_md;
                let caret_start;
                let caret_end;
                {
                    let st = doc_store.read();
                    let doc = st.doc();
                    out_html = doc_to_html(doc);
                    out_md = doc_to_markdown(doc);
                    let text = doc.text();
                    caret_start = byte_to_utf16(&text, st.selection().start());
                    caret_end = byte_to_utf16(&text, st.selection().end());
                }
                *last_internal_md.write() = Some(out_md.clone());
                value.set(out_md.clone());
                let apply_eval = document::eval(&wysiwyg_apply_script());
                let _ = apply_eval.send((el_id, out_html, caret_start, caret_end));
                if let Ok(res) = apply_eval.await {
                    if let Some(arr) = res.as_array() {
                        if let Some(flags) = arr.get(1).and_then(|v| v.as_str()) {
                            active_formats.set(ActiveFormats::from_flags(flags));
                        }
                    }
                }
                if let Some(cb) = on_change {
                    cb.call(out_md);
                }
            });
        })
    };

    let mode_now = current_mode();
    let body_cls = rte_body_class(mode_now);
    let eid_sync = editor_id.clone();

    rsx! {
        div { class: "{root_cls}",
            if show_toolbar {
                if let Some(custom_toolbar) = toolbar {
                    {custom_toolbar}
                } else {
                    DefaultRichTextToolbar {
                        sticky: sticky_toolbar,
                        editable: editable,
                        formats: active_formats(),
                        mode: mode_now,
                        locale: locale.clone(),
                        on_command: apply_cmd,
                        on_mode_change: move |next_mode: RichTextMode| {
                            if next_mode == RichTextMode::Markdown {
                                active_formats.set(ActiveFormats::default());
                            }
                            current_mode.set(next_mode);
                        },
                    }
                }
            }

            div { class: "{body_cls}",
                if matches!(mode_now, RichTextMode::Markdown | RichTextMode::Split) {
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

                if matches!(mode_now, RichTextMode::Wysiwyg | RichTextMode::Split) {
                    div {
                        id: "{eid_sync}",
                        class: "sd-rte__editable",
                        style: "min-height: {h_style};",
                        "data-placeholder": "{effective_placeholder}",
                        contenteditable: if editable { "true" } else { "false" },
                        role: "textbox",
                        // Accessible name for the contenteditable region so it
                        // is not announced as an unnamed textbox (#155).
                        aria_label: "{locale.rte_editor_label}",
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
                            let gen = dom_generation.read().clone();
                            let doc_store_in = doc_store;
                            move |_| {
                                let el_id = el_id.clone();
                                let gen = gen.clone();
                                let mut doc_store_in = doc_store_in;
                                // Claim a generation for this read: any older
                                // still-running task aborts its stale write.
                                let my_gen = gen.fetch_add(1, Ordering::SeqCst) + 1;
                                spawn(async move {
                                    let eval = document::eval(&wysiwyg_read_state_script());
                                    let _ = eval.send(el_id);
                                    if let Ok(res) = eval.await {
                                        // Abort if a newer input (or an effect
                                        // sync) advanced the generation while
                                        // this DOM read was in flight (#148).
                                        if gen.load(Ordering::SeqCst) != my_gen {
                                            return;
                                        }
                                        if let Some(arr) = res.as_array() {
                                            let h = arr.first().and_then(|v| v.as_str()).unwrap_or("");
                                            let flags = arr.get(1).and_then(|v| v.as_str()).unwrap_or("");
                                            // Issue #177: parse the snapshot
                                            // once — the markdown derives from
                                            // the same parse — and adopt the
                                            // doc + projected selection into
                                            // the store so the next toolbar
                                            // command targets the caret the
                                            // user actually sees (and pending
                                            // storedMarks follow the issue
                                            // #210 caret rule on `sync`).
                                            let doc = html_to_doc(h);
                                            let md = doc_to_markdown(&doc);
                                            let a = arr.get(2).and_then(|v| v.as_f64()).map(|f| f as i64).unwrap_or(-1);
                                            let b = arr.get(3).and_then(|v| v.as_f64()).map(|f| f as i64).unwrap_or(-1);
                                            let text = doc.text();
                                            let sel = if a >= 0 && b >= 0 {
                                                Range::new(
                                                    utf16_to_byte(&text, a as usize),
                                                    utf16_to_byte(&text, b as usize),
                                                )
                                            } else {
                                                Range::collapsed(0)
                                            };
                                            doc_store_in.write().sync(doc, sel);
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
