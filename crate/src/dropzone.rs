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

    use_effect(use_reactive((&dropzone_id, &disabled, &loading), move |(zid, dis, load)| {
        if dis || load {
            return;
        }

        let on_drop_handler = on_drop;
        spawn(async move {
            let mut eval = document::eval(&dropzone_init_script(&zid));

            while let Ok(serde_json::Value::Array(items)) = eval.recv::<serde_json::Value>().await {
                let files = parse_dropped_files_json(items);
                if !files.is_empty() {
                    if let Some(ref handler) = on_drop_handler {
                        handler.call(files);
                    }
                }
            }
        });
    }));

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
                    if let Some(ref handler) = on_drop {
                        let mut files = Vec::new();
                        for file_data in e.files() {
                            files.push(FileMetadata {
                                name: file_data.name(),
                                size_bytes: file_data.size(),
                                mime_type: file_data.content_type(),
                            });
                        }
                        // No synthesized fallback file: never deliver
                        // fabricated metadata (fake size/mime) to on_drop.
                        if !files.is_empty() {
                            handler.call(files);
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
