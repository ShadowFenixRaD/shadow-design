use crate::group::{AlignItems, JustifyContent, SpacingToken};
use dioxus::prelude::*;

/// Primitiva Flexbox verticale a colonna con spaziatura tokenizzata e allineamento uniforme.
#[component]
pub fn Stack(
    #[props(default)] gap: SpacingToken,
    #[props(default = AlignItems::Stretch)] align: AlignItems,
    #[props(default)] justify: JustifyContent,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let gap_class = gap.scss_stack_gap_class();
    let align_class = align.scss_stack_class();
    let justify_class = justify.scss_stack_class();

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("stack", &class);

    rsx! {
        div {
            class: "sd-stack {gap_class} {align_class} {justify_class} {base_override} {class_modifiers} {class}",
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stack_gap_classes() {
        assert_eq!(
            SpacingToken::None.scss_stack_gap_class(),
            "sd-stack--gap-none"
        );
        assert_eq!(SpacingToken::Xs.scss_stack_gap_class(), "sd-stack--gap-xs");
        assert_eq!(SpacingToken::Md.scss_stack_gap_class(), "sd-stack--gap-md");
        assert_eq!(SpacingToken::Lg.scss_stack_gap_class(), "sd-stack--gap-lg");
    }

    #[test]
    fn test_stack_align_classes() {
        assert_eq!(
            AlignItems::Stretch.scss_stack_class(),
            "sd-stack--align-stretch"
        );
        assert_eq!(
            AlignItems::Center.scss_stack_class(),
            "sd-stack--align-center"
        );
    }
}
