use crate::button::{Button, ButtonSize, ButtonVariant};
use shadow_icons::{Icon, IconKind};
use dioxus::prelude::*;

/// Modal alert dialog for critical confirmations and destructive actions.
#[component]
pub fn AlertDialog(
    /// Signal controlling the visibility of the dialog.
    #[props(optional)]
    opened: Option<Signal<bool>>,
    /// Dialog title.
    #[props(default)]
    title: String,
    /// Detailed description or confirmation message.
    #[props(default)]
    description: String,
    /// Label for the confirmation button. Defaults to `locale.confirm`.
    #[props(optional)]
    confirm_label: Option<String>,
    /// Label for the cancellation button. Defaults to `locale.cancel`.
    #[props(optional)]
    cancel_label: Option<String>,
    /// Whether clicking the backdrop cancels the dialog. Defaults to `true`
    /// (prior behavior). Set to `false` to prevent accidental dismissal of
    /// in-progress input (issue #91).
    #[props(optional)]
    close_on_backdrop: Option<bool>,
    /// Whether pressing the Escape key cancels the dialog. Defaults to `true`
    /// (same default as Modal/Drawer); set to `false` to disable
    /// keyboard dismissal (issue #91).
    #[props(optional)]
    close_on_escape: Option<bool>,
    /// Whether the action is destructive (renders danger styling and crimson glow). Defaults to true.
    #[props(default = true)]
    is_destructive: bool,
    /// Optional custom icon. Defaults to [`IconKind::AlertTriangle`] for destructive dialogs
    /// and [`IconKind::CheckCircle`] for non-destructive confirmations.
    #[props(default)]
    icon: Option<IconKind>,
    /// Callback triggered when the confirm button is pressed.
    #[props(default)]
    on_confirm: Option<EventHandler<()>>,
    /// Callback triggered when the cancel button or backdrop is clicked.
    #[props(default)]
    on_cancel: Option<EventHandler<()>>,
    /// Perimetric optical glow.
    #[props(default)]
    glow: Option<bool>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Optional supplementary content rendered between description and actions.
    #[props(default)]
    children: Option<Element>,
) -> Element {
    let mut opened = crate::util::use_controllable_signal(opened, || false);
    let locale = crate::locale::use_locale();
    // Stable per-instance id so the title can be referenced via
    // aria-labelledby and the focus trap can scope its query (issue #91).
    let dialog_id = crate::a11y::use_unique_id("sd-alert-dialog", None);
    // Restore focus to the opener when the dialog closes (APG pattern,
    // same hook as Modal/Drawer).
    crate::a11y::use_focus_restore(opened, format!("alert-dialog-{dialog_id}"));
    let confirm_text = confirm_label.unwrap_or(locale.confirm);
    let cancel_text = cancel_label.unwrap_or(locale.cancel);
    let dismiss_on_backdrop = close_on_backdrop.unwrap_or(true);
    let dismiss_on_escape = close_on_escape.unwrap_or(true);
    let is_open = *opened.read();

    if !is_open {
        return rsx! {};
    }

    // Destructive dialogs warn; plain confirmations indicate a positive action.
    let dialog_icon = icon.unwrap_or(if is_destructive {
        IconKind::AlertTriangle
    } else {
        IconKind::CheckCircle
    });

    let glow_class = if glow == Some(true) || (glow.is_none() && is_destructive) {
        "sd-alert-dialog--glow"
    } else {
        ""
    };

    let icon_variant_class = if is_destructive {
        "sd-alert-dialog-icon--destructive"
    } else {
        "sd-alert-dialog-icon--primary"
    };

    let handle_confirm = move |_| {
        *opened.write() = false;
        if let Some(h) = on_confirm {
            h.call(());
        }
    };

    let handle_cancel = move |_| {
        *opened.write() = false;
        if let Some(h) = on_cancel {
            h.call(());
        }
    };

    // Escape cancels the dialog, like the cancel button (issue #91). The
    // handler sits on the backdrop and relies on event bubbling from the
    // focused dialog content, mirroring the Modal pattern.
    let handle_escape = move |e: KeyboardEvent| {
        if dismiss_on_escape && e.key() == Key::Escape {
            e.stop_propagation();
            *opened.write() = false;
            if let Some(h) = on_cancel {
                h.call(());
            }
        }
    };

    let (base_override, _) =
        crate::util::resolve_component_base_and_modifiers("alert_dialog", "");

    rsx! {
        div {
            class: "sd-alert-dialog-backdrop",
            onclick: move |_| {
                if dismiss_on_backdrop {
                    *opened.write() = false;
                    if let Some(h) = on_cancel {
                        h.call(());
                    }
                }
            },
            onkeydown: handle_escape,
            div {
                role: "alertdialog",
                id: "{dialog_id}",
                tabindex: "-1",
                "aria-modal": "true",
                "aria-labelledby": "{dialog_id}-title",
                class: "sd-alert-dialog {glow_class} {base_override} {class}",
                // Move focus into the dialog when it opens so keyboard
                // users land inside the modal immediately (issue #91).
                onmounted: move |m| {
                    let data = m.data();
                    spawn(async move {
                        let _ = data.set_focus(true).await;
                    });
                },
                // Focus trap: cycle Tab/Shift+Tab between the focusable
                // elements inside the dialog (same pattern as Modal).
                onkeydown: {
                    let trap_id = dialog_id.clone();
                    move |e: KeyboardEvent| {
                        if e.key() == Key::Tab {
                            let shift = e.modifiers().contains(Modifiers::SHIFT);
                            let trap_id = trap_id.clone();
                            e.prevent_default();
                            spawn(async move {
                                let id_js = crate::a11y::js_string(&trap_id);
                                let script = format!(
                                    r#"
                                    const dialog = document.getElementById({id_js});
                                    if (!dialog) return;
                                    const focusable = dialog.querySelectorAll('button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])');
                                    if (focusable.length === 0) return;
                                    const first = focusable[0];
                                    const last = focusable[focusable.length - 1];
                                    if ({shift_flag}) {{
                                        if (document.activeElement === first) {{
                                            last.focus();
                                        }} else {{
                                            const idx = Array.prototype.indexOf.call(focusable, document.activeElement);
                                            if (idx > 0) focusable[idx - 1].focus();
                                            else last.focus();
                                        }}
                                    }} else {{
                                        if (document.activeElement === last) {{
                                            first.focus();
                                        }} else {{
                                            const idx = Array.prototype.indexOf.call(focusable, document.activeElement);
                                            if (idx >= 0 && idx < focusable.length - 1) focusable[idx + 1].focus();
                                            else first.focus();
                                        }}
                                    }}
                                    "#,
                                    shift_flag = if shift { "true" } else { "false" }
                                );
                                let _ = document::eval(&script).await;
                            });
                        }
                    }
                },
                onclick: move |e| e.stop_propagation(),
                div { class: "sd-alert-dialog-icon {icon_variant_class}",
                    Icon { kind: dialog_icon, size: 24 }
                }
                h3 { id: "{dialog_id}-title", class: "sd-alert-dialog-title", "{title}" }
                p { class: "sd-alert-dialog-desc", "{description}" }

                if let Some(ch) = children {
                    div { class: "mb-6", {ch} }
                }

                div { class: "sd-alert-dialog-actions",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: handle_cancel,
                        "{cancel_text}"
                    }
                    Button {
                        variant: if is_destructive { ButtonVariant::Destructive } else { ButtonVariant::Primary },
                        size: ButtonSize::Sm,
                        onclick: handle_confirm,
                        "{confirm_text}"
                    }
                }
            }
        }
    }
}

/// Convenience alias for [`AlertDialog`].
#[component]
pub fn ConfirmDialog(
    #[props(optional)] opened: Option<Signal<bool>>,
    #[props(default)] title: String,
    #[props(default)] description: String,
    #[props(optional)] confirm_label: Option<String>,
    #[props(optional)] cancel_label: Option<String>,
    #[props(optional)] close_on_backdrop: Option<bool>,
    #[props(optional)] close_on_escape: Option<bool>,
    #[props(default = false)] is_destructive: bool,
    #[props(default)] icon: Option<IconKind>,
    #[props(default)] on_confirm: Option<EventHandler<()>>,
    #[props(default)] on_cancel: Option<EventHandler<()>>,
    #[props(default)] glow: Option<bool>,
    #[props(default)] class: String,
    #[props(default)] children: Option<Element>,
) -> Element {
    rsx! {
        AlertDialog {
            opened,
            title,
            description,
            confirm_label,
            cancel_label,
            close_on_backdrop,
            close_on_escape,
            is_destructive,
            icon,
            on_confirm,
            on_cancel,
            glow,
            class,
            children,
        }
    }
}
