use dioxus::prelude::*;
use shadow_icons::Icon;

use crate::locale::Locale;

use super::logic::{rte_control_class, rte_mode_btn_class, rte_toolbar_class};
use super::types::{ActiveFormats, RichTextCommand, RichTextMode};

/// Single toolbar control button for [`RichTextEditor`](super::RichTextEditor).
#[component]
pub fn RichTextControl(
    command: RichTextCommand,
    #[props(default)] active: bool,
    #[props(default)] disabled: bool,
    onclick: EventHandler<RichTextCommand>,
) -> Element {
    let cmd = command.clone();
    let lbl = command.label();
    let icon_kind = command.icon();
    let control_cls = rte_control_class(active, disabled);

    rsx! {
        button {
            r#type: "button",
            class: "{control_cls}",
            title: "{lbl}",
            aria_label: "{lbl}",
            aria_pressed: if active { "true" } else { "false" },
            disabled: disabled,
            onmousedown: move |e| e.prevent_default(),
            onclick: move |_| {
                if !disabled {
                    onclick.call(cmd.clone());
                }
            },
            Icon { kind: icon_kind, size: 15 }
        }
    }
}

/// Visual button group within [`RichTextToolbar`].
#[component]
pub fn RichTextControlsGroup(children: Element) -> Element {
    rsx! {
        div { class: "sd-rte__group",
            {children}
        }
    }
}

/// Modular toolbar container for [`RichTextEditor`](super::RichTextEditor).
#[component]
pub fn RichTextToolbar(
    #[props(default = true)] sticky: bool,
    children: Element,
) -> Element {
    let toolbar_cls = rte_toolbar_class(sticky);

    rsx! {
        div {
            class: "{toolbar_cls}",
            {children}
        }
    }
}

#[component]
pub(crate) fn DefaultRichTextToolbar(
    sticky: bool,
    editable: bool,
    formats: ActiveFormats,
    mode: RichTextMode,
    locale: Locale,
    on_command: EventHandler<RichTextCommand>,
    on_mode_change: EventHandler<RichTextMode>,
) -> Element {
    let btn_preview_cls = rte_mode_btn_class(mode == RichTextMode::Wysiwyg);
    let btn_md_cls = rte_mode_btn_class(mode == RichTextMode::Markdown);
    let btn_split_cls = rte_mode_btn_class(mode == RichTextMode::Split);

    rsx! {
        RichTextToolbar { sticky: sticky,
            RichTextControlsGroup {
                RichTextControl { command: RichTextCommand::Bold, active: formats.bold, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::Italic, active: formats.italic, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::Underline, active: formats.underline, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::Strikethrough, active: formats.strikethrough, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::Highlight, active: formats.highlight, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::ClearFormat, disabled: !editable, onclick: on_command }
            }

            RichTextControlsGroup {
                RichTextControl { command: RichTextCommand::Heading(1), active: formats.h1, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::Heading(2), active: formats.h2, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::Heading(3), active: formats.h3, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::Blockquote, active: formats.blockquote, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::BulletList, active: formats.bullet_list, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::OrderedList, active: formats.ordered_list, disabled: !editable, onclick: on_command }
            }

            RichTextControlsGroup {
                RichTextControl { command: RichTextCommand::CodeBlock, active: formats.code_block, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::InsertTable, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::InsertLink, disabled: !editable, onclick: on_command }
                RichTextControl { command: RichTextCommand::InsertImage, disabled: !editable, onclick: on_command }
            }

            div { class: "sd-rte__mode-switcher",
                // aria-pressed exposes the active mode to assistive tech, which
                // previously relied on the CSS class alone (#155).
                button {
                    r#type: "button",
                    class: "{btn_preview_cls}",
                    aria_pressed: if mode == RichTextMode::Wysiwyg { "true" } else { "false" },
                    onclick: move |_| on_mode_change.call(RichTextMode::Wysiwyg),
                    "{locale.rte_mode_visual}"
                }
                button {
                    r#type: "button",
                    class: "{btn_md_cls}",
                    aria_pressed: if mode == RichTextMode::Markdown { "true" } else { "false" },
                    onclick: move |_| on_mode_change.call(RichTextMode::Markdown),
                    "{locale.rte_mode_markdown}"
                }
                button {
                    r#type: "button",
                    class: "{btn_split_cls}",
                    aria_pressed: if mode == RichTextMode::Split { "true" } else { "false" },
                    onclick: move |_| on_mode_change.call(RichTextMode::Split),
                    "{locale.rte_mode_split}"
                }
            }
        }
    }
}
