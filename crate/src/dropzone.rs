use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

/// Metadata of a file uploaded or dropped into [`Dropzone`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMetadata {
    /// File name including extension (e.g., "document.pdf").
    pub name: String,
    /// File size in bytes.
    pub size_bytes: u64,
    /// Detected MIME type (e.g., "image/png").
    pub mime_type: Option<String>,
}

impl FileMetadata {
    /// Formats the file size in a human-readable format (B, KB, MB, GB).
    #[must_use]
    pub fn format_size(&self) -> String {
        format_byte_size(self.size_bytes)
    }
}

#[must_use]
fn format_byte_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

#[must_use]
fn build_dropzone_class(
    is_dragging: bool,
    is_rejected: bool,
    loading: bool,
    disabled: bool,
    extra_class: &str,
) -> String {
    let mut root_class = String::from("sd-dropzone");
    if is_dragging {
        root_class.push_str(" sd-dropzone--active");
    }
    if is_rejected {
        root_class.push_str(" sd-dropzone--reject");
    }
    if loading {
        root_class.push_str(" sd-dropzone--loading");
    }
    if disabled {
        root_class.push_str(" sd-dropzone--disabled");
    }
    if !extra_class.is_empty() {
        root_class.push(' ');
        root_class.push_str(extra_class);
    }
    root_class
}

#[must_use]
fn format_default_constraints(
    accept: &[String],
    max_size_bytes: Option<u64>,
    accepted_formats: &str,
) -> String {
    let base = format!("{accepted_formats} {}", accept.join(", "));
    match max_size_bytes {
        Some(max_b) => format!("{base} (Max {} MB)", max_b / (1024 * 1024)),
        None => base,
    }
}

#[must_use]
fn parse_dropped_files_json(items: Vec<serde_json::Value>) -> Vec<FileMetadata> {
    items
        .into_iter()
        .map(|item| {
            let name = item["name"].as_str().unwrap_or("file").to_string();
            // Never invent a size: report 0 when the browser omits it.
            let size_bytes = item["size"].as_u64().unwrap_or(0);
            let mime_type = item["type"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(String::from);
            FileMetadata {
                name,
                size_bytes,
                mime_type,
            }
        })
        .collect()
}

/// Returns true when `pattern` matches `mime` (e.g. `image/*` or `image/png`).
#[must_use]
fn mime_matches(pattern: &str, mime: &str) -> bool {
    if pattern.eq_ignore_ascii_case("*/*") {
        return true;
    }
    let Some((p_type, p_sub)) = pattern.split_once('/') else {
        return false;
    };
    if p_sub == "*" {
        return mime
            .split('/')
            .next()
            .is_some_and(|t| t.eq_ignore_ascii_case(p_type));
    }
    pattern.eq_ignore_ascii_case(mime)
}

/// Returns true when `meta` conforms to the `accept` filter list and the
/// optional `max_size_bytes` limit.
///
/// `accept` entries starting with `.` are matched against the file name
/// extension (case-insensitive); entries containing `/` are matched as MIME
/// types (wildcards such as `image/*` are supported). An empty `accept`
/// accepts any file; files without a known MIME type can still match
/// extension entries.
#[must_use]
fn file_is_acceptable(meta: &FileMetadata, accept: &[String], max_size_bytes: Option<u64>) -> bool {
    if let Some(max_bytes) = max_size_bytes {
        if meta.size_bytes > max_bytes {
            return false;
        }
    }
    if accept.is_empty() {
        return true;
    }
    accept.iter().any(|entry| {
        let entry = entry.trim();
        if let Some(ext) = entry.strip_prefix('.') {
            std::path::Path::new(&meta.name)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case(ext))
        } else if entry.contains('/') {
            meta.mime_type
                .as_deref()
                .is_some_and(|mime| mime_matches(entry, mime))
        } else {
            false
        }
    })
}

/// Splits `files` into (accepted, rejected) according to the constraints.
#[must_use]
fn partition_files(
    files: Vec<FileMetadata>,
    accept: &[String],
    max_size_bytes: Option<u64>,
) -> (Vec<FileMetadata>, Vec<FileMetadata>) {
    let mut valid = Vec::with_capacity(files.len());
    let mut rejected = Vec::new();
    for file in files {
        if file_is_acceptable(&file, accept, max_size_bytes) {
            valid.push(file);
        } else {
            rejected.push(file);
        }
    }
    (valid, rejected)
}

/// Flags the dropzone as rejected: shows the rejection state and auto-clears
/// it after a short delay so the user can try again.
fn flag_rejected(mut is_rejected: Signal<bool>) {
    is_rejected.set(true);
    let mut reset = is_rejected;
    spawn(async move {
        crate::util::sleep_ms(2000).await;
        reset.set(false);
    });
}

fn dropzone_init_script(dropzone_id: &str) -> String {
    let id_js = crate::a11y::js_string(dropzone_id);
    format!(
        r#"
        const el = document.getElementById({id_js});
        if (!el) return;

        function sendFiles(fileList) {{
            const arr = [];
            for (let i = 0; i < fileList.length; i++) {{
                const f = fileList[i];
                arr.push({{
                    name: f.name,
                    size: f.size,
                    type: f.type || ""
                }});
            }}
            if (arr.length > 0) {{
                dioxus.send(arr);
            }}
        }}

        // File-dialog selections are delivered by the Dioxus onchange
        // handler; this script only handles drag-and-drop drops.
        el.ondrop = function(e) {{
            e.preventDefault();
            if (e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length > 0) {{
                sendFiles(e.dataTransfer.files);
            }}
        }};
        "#
    )
}

/// Interactive area for uploading files via drag-and-drop or manual selection,
/// with visual feedback during drag, extension validation, and size limits.
#[component]
pub fn Dropzone(
    /// Callback invoked when one or more valid files are dropped or selected.
    #[props(default)]
    on_drop: Option<EventHandler<Vec<FileMetadata>>>,
    /// Accepted extensions or MIME types (e.g., `vec![".png", ".jpg", "image/*", ".pdf"]`).
    #[props(default)]
    accept: Vec<String>,
    /// Maximum allowed size per individual file in bytes (e.g., 5 * 1024 * 1024 for 5MB).
    #[props(default)]
    max_size_bytes: Option<u64>,
    /// Whether to allow uploading multiple files simultaneously. Defaults to false.
    #[props(default = false)]
    multiple: bool,
    /// Visible title of the dropzone. When omitted, falls back to the
    /// localized `Locale::drop_files_title` (#92).
    #[props(optional)]
    title: Option<String>,
    /// Additional description or instructions (e.g., size limits or formats).
    #[props(default)]
    description: Option<String>,
    /// Whether to show the loading state with a spinner. Defaults to false.
    #[props(default = false)]
    loading: bool,
    /// Whether to disable interaction with the dropzone. Defaults to false.
    #[props(default = false)]
    disabled: bool,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let mut is_dragging = use_signal(|| false);
    let mut is_rejected = use_signal(|| false);

    let locale = crate::locale::use_locale();
    let resolved_title = title.unwrap_or_else(|| locale.drop_files_title.clone());
    let accept_str = accept.join(", ");
    let dropzone_id = crate::a11y::use_unique_id("dropzone", None);

    let accept_for_js = accept.clone();
    let accept_for_form = accept.clone();
    use_effect(use_reactive(
        (&dropzone_id, &disabled, &loading),
        move |(zid, dis, load)| {
            if dis || load {
                return;
            }

            let on_drop_handler = on_drop;
            let accept = accept_for_js.clone();
            spawn(async move {
                let mut eval = document::eval(&dropzone_init_script(&zid));

                while let Ok(serde_json::Value::Array(items)) =
                    eval.recv::<serde_json::Value>().await
                {
                    let files = parse_dropped_files_json(items);
                    if files.is_empty() {
                        continue;
                    }
                    let (valid, rejected) = partition_files(files, &accept, max_size_bytes);
                    if !rejected.is_empty() {
                        flag_rejected(is_rejected);
                    }
                    if !valid.is_empty() {
                        if let Some(ref handler) = on_drop_handler {
                            handler.call(valid);
                        }
                    }
                }
            });
        },
    ));

    let root_class = build_dropzone_class(
        *is_dragging.read(),
        *is_rejected.read(),
        loading,
        disabled,
        &class,
    );

    rsx! {
        div {
            id: "{dropzone_id}",
            class: "{root_class}",
            ondragover: move |e| {
                e.prevent_default();
                // Guard: dragover fires repeatedly; only flip the signal
                // when it actually changes to avoid re-render flicker.
                if !disabled && !loading && !*is_dragging.read() {
                    is_rejected.set(false);
                    is_dragging.set(true);
                }
            },
            ondragleave: move |e| {
                e.prevent_default();
                if *is_dragging.read() {
                    is_dragging.set(false);
                }
                if *is_rejected.read() {
                    is_rejected.set(false);
                }
            },
            ondrop: move |e| {
                e.prevent_default();
                if *is_dragging.read() {
                    is_dragging.set(false);
                }
            },

            // Native hidden input for click-to-browse
            input {
                id: "{dropzone_id}-input",
                r#type: "file",
                class: "sd-dropzone-input",
                disabled: disabled || loading,
                multiple: multiple,
                accept: if accept_str.is_empty() { None } else { Some(accept_str.as_str()) },
                onchange: move |e: Event<FormData>| {
                    // Only real File API entries are reported: previously a
                    // fallback synthesized a FileMetadata with a fabricated
                    // 512 KB size whenever the form data carried no files.
                    let mut files = Vec::new();
                    for file_data in e.files() {
                        files.push(FileMetadata {
                            name: file_data.name(),
                            size_bytes: file_data.size(),
                            mime_type: file_data.content_type(),
                        });
                    }
                    if files.is_empty() {
                        return;
                    }
                    let (valid, rejected) =
                        partition_files(files, &accept_for_form, max_size_bytes);
                    if !rejected.is_empty() {
                        flag_rejected(is_rejected);
                    }
                    if !valid.is_empty() {
                        if let Some(ref handler) = on_drop {
                            handler.call(valid);
                        }
                    }
                },
            }

            // Centered visual content
            div { class: "sd-dropzone-content",
                if loading {
                    div { class: "sd-dropzone-icon sd-dropzone-icon--loading",
                        Icon { kind: IconKind::Spinner, size: 36, class: "animate-spin text-purple-400" }
                    }
                } else if *is_rejected.read() {
                    div { class: "sd-dropzone-icon sd-dropzone-icon--reject",
                        Icon { kind: IconKind::XCircle, size: 36, class: "text-rose-400" }
                    }
                } else if *is_dragging.read() {
                    div { class: "sd-dropzone-icon sd-dropzone-icon--active",
                        Icon { kind: IconKind::Upload, size: 36, class: "text-purple-300 animate-bounce" }
                    }
                } else {
                    div { class: "sd-dropzone-icon",
                        Icon { kind: IconKind::Upload, size: 36, class: "text-zinc-400" }
                    }
                }

                div { class: "sd-dropzone-text-group",
                    span { class: "sd-dropzone-title", "{resolved_title}" }
                    if let Some(desc) = &description {
                        span { class: "sd-dropzone-desc", "{desc}" }
                    } else if !accept.is_empty() {
                        span { class: "sd-dropzone-desc",
                            "{format_default_constraints(&accept, max_size_bytes, &locale.accepted_formats)}"
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[must_use]
    fn meta(name: &str, size: u64, mime: Option<&str>) -> FileMetadata {
        FileMetadata {
            name: name.to_string(),
            size_bytes: size,
            mime_type: mime.map(String::from),
        }
    }

    #[test]
    fn accepts_anything_without_constraints() {
        assert!(file_is_acceptable(&meta("a.pdf", 10, None), &[], None));
        assert!(file_is_acceptable(
            &meta("a.pdf", u64::MAX, None),
            &[],
            None
        ));
    }

    #[test]
    fn extension_filter_is_case_insensitive() {
        let accept = vec![".png".to_string(), ".JPG".to_string()];
        assert!(file_is_acceptable(
            &meta("photo.png", 10, Some("image/png")),
            &accept,
            None
        ));
        assert!(file_is_acceptable(
            &meta("photo.PNG", 10, None),
            &accept,
            None
        ));
        assert!(file_is_acceptable(
            &meta("holiday.JPG", 10, None),
            &accept,
            None
        ));
        assert!(!file_is_acceptable(
            &meta("doc.pdf", 10, Some("application/pdf")),
            &accept,
            None
        ));
        // A known MIME type does not satisfy an extension-only filter.
        assert!(!file_is_acceptable(
            &meta("noext", 10, Some("image/png")),
            &accept,
            None
        ));
    }

    #[test]
    fn mime_filter_supports_wildcards() {
        let accept = vec!["image/*".to_string()];
        assert!(file_is_acceptable(
            &meta("x", 10, Some("image/png")),
            &accept,
            None
        ));
        assert!(!file_is_acceptable(
            &meta("x", 10, Some("text/plain")),
            &accept,
            None
        ));
        // No MIME type known: cannot match a MIME filter.
        assert!(!file_is_acceptable(&meta("x.png", 10, None), &accept, None));

        let exact = vec!["application/pdf".to_string()];
        assert!(file_is_acceptable(
            &meta("x", 10, Some("application/pdf")),
            &exact,
            None
        ));
        assert!(!file_is_acceptable(
            &meta("x", 10, Some("application/postscript")),
            &exact,
            None
        ));
    }

    #[test]
    fn size_limit_is_enforced() {
        let accept: Vec<String> = vec![];
        assert!(file_is_acceptable(
            &meta("a.bin", 1024, None),
            &accept,
            Some(1024)
        ));
        assert!(!file_is_acceptable(
            &meta("a.bin", 1025, None),
            &accept,
            Some(1024)
        ));
    }

    #[test]
    fn partition_splits_by_constraints() {
        let accept = vec![".png".to_string()];
        let files = vec![
            meta("ok.png", 10, Some("image/png")),
            meta("bad.pdf", 10, Some("application/pdf")),
            meta("big.png", 10_000, Some("image/png")),
        ];
        let (valid, rejected) = partition_files(files, &accept, Some(1024));
        assert_eq!(valid.len(), 1);
        assert_eq!(valid[0].name, "ok.png");
        assert_eq!(rejected.len(), 2);
    }

    #[test]
    fn rejected_state_adds_class() {
        let cls = build_dropzone_class(false, true, false, false, "");
        assert!(cls.contains("sd-dropzone--reject"));
        let cls = build_dropzone_class(false, false, false, false, "");
        assert!(!cls.contains("sd-dropzone--reject"));
    }

    #[test]
    fn parse_dropped_files_keeps_real_sizes() {
        let items = vec![serde_json::json!({"name": "a.png", "size": 42u64, "type": "image/png"})];
        let files = parse_dropped_files_json(items);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].size_bytes, 42);
        assert_eq!(files[0].mime_type.as_deref(), Some("image/png"));
    }
}
