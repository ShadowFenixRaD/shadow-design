use dioxus::prelude::*;

use super::{AccordionContext, AccordionItemContext, AccordionVariant};

/// Individual collapsible item container within an [`super::Accordion`].
///
/// Wraps an [`super::AccordionControl`] trigger and an [`super::AccordionPanel`] content region,
/// exposing contextual state to both subcomponents.
///
/// Outside a parent [`super::Accordion`], the item renders in a degraded
/// standalone state (collapsed, non-toggling) instead of panicking.
#[component]
pub fn AccordionItem(
    /// Unique identifier for this item within the parent [`super::Accordion`].
    value: String,
    /// Disables this item, preventing toggling.
    #[props(default)]
    disabled: bool,
    /// Additional CSS or SCSS classes.
    #[props(default)]
    class: String,
    /// Must contain [`super::AccordionControl`] and [`super::AccordionPanel`].
    children: Element,
) -> Element {
    let fallback_multiple = use_signal(|| false);
    let fallback_value = use_signal(Vec::<String>::new);
    let fallback_base_id = crate::a11y::use_unique_id("accordion-item", None);
    let owned_ctx = AccordionContext {
        multiple: fallback_multiple,
        value: fallback_value,
        variant: AccordionVariant::Default,
        base_id: fallback_base_id,
    };
    let acc_ctx = try_use_context::<AccordionContext>().unwrap_or(owned_ctx);
    let is_expanded = acc_ctx.is_expanded(&value);

    let val_slug = value.replace(' ', "-").to_lowercase();
    let control_id = format!("{}-control-{}", acc_ctx.base_id, val_slug);
    let panel_id = format!("{}-panel-{}", acc_ctx.base_id, val_slug);

    let item_ctx = AccordionItemContext {
        value: value.clone(),
        disabled,
        is_expanded,
        control_id,
        panel_id,
    };
    provide_context(item_ctx);

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("accordion-item", &class);


    let expanded_class = if is_expanded {
        "sd-accordion__item--expanded"
    } else {
        ""
    };
    let disabled_class = if disabled {
        "sd-accordion__item--disabled"
    } else {
        ""
    };

    rsx! {
        div {
            class: "sd-accordion__item {expanded_class} {disabled_class} {base_override} {class_modifiers} {class}",
            "data-expanded": "{is_expanded}",
            "data-disabled": "{disabled}",
            {children}
        }
    }
}
