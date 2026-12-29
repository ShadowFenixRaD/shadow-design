use crate::util::sleep_ms;
use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

/// Standalone copy-to-clipboard button with visual confirmation feedback.
#[component]
pub fn CopyButton(
    /// Value to copy to the system clipboard.
    #[props(default)]
    value: String,
    /// Duration in milliseconds for the copied feedback state. Defaults to 2000ms.
    #[props(default = 2000)]
    timeout_ms: u32,
    /// Optional label displayed next to the icon before copying.
    #[props(default)]
    label: Option<String>,
    /// Optional label displayed during copied confirmation. Defaults to `locale.copied`.
    #[props(optional)]
    copied_label: Option<String>,
    /// Whether to only show an icon without text label. Defaults to false.
    #[props(default = false)]
    icon_only: bool,
    /// Accessible title / aria-label. Defaults to `locale.copy_to_clipboard`.
    #[props(optional)]
    aria_label: Option<String>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let locale = crate::locale::use_locale();
    let copied_text = copied_label.unwrap_or(locale.copied);
    let aria_text = aria_label.unwrap_or(locale.copy_to_clipboard);
    let mut is_copied = use_signal(|| false);

    let val_to_copy = value.clone();
    let handle_copy = move |e: MouseEvent| {
        e.stop_propagation();
        let text = val_to_copy.clone();
        spawn(async move {
            // The script reports whether the clipboard write actually
            // succeeded; previously any rejection was swallowed and the
            // copied feedback was shown even on failure.
            let mut eval = document::eval(
                r#"
                const text = await dioxus.recv();
                try {
                    if (navigator.clipboard && navigator.clipboard.writeText) {
                        await navigator.clipboard.writeText(text);
                        dioxus.send(true);
                    } else {
                        const el = document.createElement("textarea");
                        el.value = text;
                        document.body.appendChild(el);
                        el.select();
                        const ok = document.execCommand("copy");
                        document.body.removeChild(el);
                        dioxus.send(ok);
                    }
                } catch (err) {
                    dioxus.send(false);
                }
                "#,
            );
            let _ = eval.send(text);
            let ok = eval.recv::<bool>().await.unwrap_or(false);
            let _ = eval.await;
            if ok {
                is_copied.set(true);
                sleep_ms(timeout_ms as u64).await;
                is_copied.set(false);
            }
        });
    };

    let copied = *is_copied.read();
    let copied_class = if copied { "sd-copy-btn--copied" } else { "" };
    let icon_only_class = if icon_only {
        "sd-copy-btn--icon-only"
    } else {
        ""
    };

    rsx! {
        button {
            r#type: "button",
            class: "sd-copy-btn {copied_class} {icon_only_class} {class}",
            title: if copied { &copied_text } else { &aria_text },
            "aria-label": if copied { &copied_text } else { &aria_text },
            onclick: handle_copy,
            if copied {
                Icon { kind: IconKind::Check, size: 15 }
                if !icon_only {
                    span { class: "sd-copy-btn-label", "{copied_text}" }
                }
            } else {
                Icon { kind: IconKind::Copy, size: 15 }
                if let Some(lbl) = label {
                    if !icon_only {
                        span { class: "sd-copy-btn-label", "{lbl}" }
                    }
                }
            }
        }
    }
}
