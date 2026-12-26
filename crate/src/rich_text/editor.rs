use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use dioxus::prelude::*;

use crate::locale::use_locale;

use super::html::html_to_markdown;
use super::logic::{
    build_wysiwyg_command_args, compute_markdown_command_edit, rte_body_class, rte_root_class,
    wysiwyg_exec_script, wysiwyg_query_formats_script, wysiwyg_read_state_script,
    JS_READ_SELECTION_SCRIPT, JS_SYNC_HTML_SCRIPT, JS_WRITE_SELECTION_SCRIPT,
};
use super::markdown::markdown_to_html;
use super::toolbar::DefaultRichTextToolbar;
use super::types::{ActiveFormats, RichTextCommand, RichTextMode};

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

    // Generation counter coordinating the fire-and-forget `document::eval`
    // tasks (issue #148): every oninput DOM-read task and every effect-driven
    // innerHTML sync bumps the generation; a task that observes an advanced
    // generation aborts its state write so a stale DOM snapshot can never
    // overwrite newer content. NOTE: the original race could not be
    // runtime-confirmed in a webview (uncertain finding); this is defensive
    // ordering insurance.
    let dom_generation = use_signal(|| Arc::new(AtomicU64::new(0)));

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

                let args = build_wysiwyg_command_args(&cmd, el_id, &loc);
                let eval = document::eval(&wysiwyg_exec_script());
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
                            move |_| {
                                let el_id = el_id.clone();
                                let gen = gen.clone();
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
