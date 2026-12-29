use dioxus::prelude::*;

use crate::avatar::{Avatar, AvatarSize, PersonaProps};
use shadow_icons::{Icon, IconKind};

/// Rich card for documents and files with thumbnail preview, author metadata, and action buttons.
#[component]
pub fn DocumentCard(
    /// Document name shown as the card title (and as the preview `alt` text).
    #[props(default)]
    file_name: String,
    /// File type/extension used for the badge label and its color (e.g.
    /// "pdf", "docx", "rs"); unknown types get the neutral badge style.
    #[props(default)]
    file_type: String,
    /// Optional preformatted size string shown in the meta row (e.g.
    /// "2.4 MB"); omitted when `None`.
    #[props(default)]
    file_size: Option<String>,
    /// Optional thumbnail image URL; without it the card shows a file icon.
    #[props(default)]
    preview_url: Option<String>,
    /// Author persona (avatar, name, presence status) shown in the footer.
    #[props(default)]
    author: PersonaProps,
    /// Optional view count shown with an eye icon in the meta row.
    #[props(default)]
    views: Option<usize>,
    /// Optional modification-date display string for the meta row. It is not
    /// validated or parsed — pass a preformatted string. When empty (the
    /// default) nothing is rendered for it (issue #94: the empty-string span
    /// was always rendered and the prop undocumented).
    #[props(default)]
    modified_at: String,
    /// Callback for the quick download action button.
    #[props(default)]
    on_download: Option<EventHandler<MouseEvent>>,
    /// Callback for the quick share action button.
    #[props(default)]
    on_share: Option<EventHandler<MouseEvent>>,
    /// Callback for the quick delete action button.
    #[props(default)]
    on_delete: Option<EventHandler<MouseEvent>>,
    /// Callback fired when the card body is clicked.
    #[props(default)]
    on_click: Option<EventHandler<MouseEvent>>,
    /// Additional CSS classes for the card root.
    #[props(default)]
    class: String,
) -> Element {
    let locale = crate::locale::use_locale();
    let ftype = file_type.to_uppercase();

    // Badge color style by file extension/type
    let type_badge_style = match ftype.as_str() {
        "PDF" => "color: #fca5a5; background: rgba(239, 68, 68, 0.2); border-color: rgba(239, 68, 68, 0.4);",
        "DOCX" | "DOC" => "color: #93c5fd; background: rgba(59, 130, 246, 0.2); border-color: rgba(59, 130, 246, 0.4);",
        "XLSX" | "XLS" | "CSV" => "color: #6ee7b7; background: rgba(16, 185, 129, 0.2); border-color: rgba(16, 185, 129, 0.4);",
        "RS" | "TS" | "JS" | "PY" => "color: #d8b4fe; background: rgba(168, 85, 247, 0.2); border-color: rgba(168, 85, 247, 0.4);",
        "ZIP" | "TAR" | "GZ" => "color: #fcd34d; background: rgba(245, 158, 11, 0.2); border-color: rgba(245, 158, 11, 0.4);",
        _ => "color: #d4d4d8; background: rgba(39, 39, 42, 0.8); border-color: rgba(82, 82, 91, 0.5);",
    };

    let has_actions = on_download.is_some() || on_share.is_some() || on_delete.is_some();

    rsx! {
        div {
            class: "sd-doc-card group {class}",
            onclick: move |evt| {
                if let Some(handler) = &on_click {
                    handler.call(evt);
                }
            },

            // Thumbnail or File Icon area
            div { class: "sd-doc-card__preview",
                if let Some(url) = &preview_url {
                    img {
                        src: "{url}",
                        alt: "{file_name}",
                    }
                    span {
                        class: "sd-doc-card__badge",
                        style: "{type_badge_style}",
                        "{ftype}"
                    }
                } else {
                    div { class: "sd-doc-card__center-icon",
                        Icon { kind: IconKind::FileText, size: 36, class: "text-zinc-500" }
                        span {
                            class: "text-[11px] font-mono px-2 py-0.5 rounded border",
                            style: "{type_badge_style}",
                            "{ftype}"
                        }
                    }
                }

                // Quick actions bar positioned accurately at top right
                if has_actions {
                    div {
                        class: "sd-doc-card__actions",
                        onclick: move |e| e.stop_propagation(),

                        if let Some(d_h) = on_download {
                            button {
                                r#type: "button",
                                class: "sd-doc-card__action-btn",
                                title: "{locale.download}",
                                onclick: move |evt| d_h.call(evt),
                                Icon { kind: IconKind::Download, size: 14 }
                            }
                        }
                        if let Some(s_h) = on_share {
                            button {
                                r#type: "button",
                                class: "sd-doc-card__action-btn",
                                title: "{locale.share}",
                                onclick: move |evt| s_h.call(evt),
                                Icon { kind: IconKind::Share2, size: 14 }
                            }
                        }
                        if let Some(del_h) = on_delete {
                            button {
                                r#type: "button",
                                class: "sd-doc-card__action-btn sd-doc-card__action-btn--delete",
                                title: "{locale.delete}",
                                onclick: move |evt| del_h.call(evt),
                                Icon { kind: IconKind::Trash2, size: 14 }
                            }
                        }
                    }
                }
            }

            // Document metadata and details
            div { class: "sd-doc-card__body",
                div { class: "sd-doc-card__title-row",
                    h4 {
                        class: "sd-doc-card__title",
                        title: "{file_name}",
                        "{file_name}"
                    }
                }

                // Author, size, and modified date
                div { class: "sd-doc-card__footer",
                    div { class: "sd-doc-card__author",
                        Avatar {
                            src: author.avatar_url.clone(),
                            name: Some(author.name.clone()),
                            size: AvatarSize::Xs,
                            status: author.status,
                        }
                        span { class: "truncate max-w-[100px]", "{author.name}" }
                    }

                    div { class: "sd-doc-card__meta",
                        if let Some(sz) = &file_size {
                            span { "{sz}" }
                        }
                        if let Some(v) = views {
                            span { class: "flex items-center gap-1",
                                Icon { kind: IconKind::Eye, size: 12 }
                                "{v}"
                            }
                        }
                        if !modified_at.is_empty() {
                            span { "{modified_at}" }
                        }
                    }
                }
            }
        }
    }
}
