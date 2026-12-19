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
    let confirm_text = confirm_label.unwrap_or(locale.confirm);
    let cancel_text = cancel_label.unwrap_or(locale.cancel);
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

    let (base_override, _) =
        crate::util::resolve_component_base_and_modifiers("alert_dialog", "");

    rsx! {
        div {
            class: "sd-alert-dialog-backdrop",
            onclick: handle_cancel,
            div {
                role: "alertdialog",
                "aria-modal": "true",
                class: "sd-alert-dialog {glow_class} {base_override} {class}",
                onclick: move |e| e.stop_propagation(),
                div { class: "sd-alert-dialog-icon {icon_variant_class}",
                    Icon { kind: dialog_icon, size: 24 }
                }
                h3 { class: "sd-alert-dialog-title", "{title}" }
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
