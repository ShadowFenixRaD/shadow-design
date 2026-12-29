//! Type annotation chips for the Unfold node canvas (issue #140).
//!
//! Signature-level type information renders as small chips next to the
//! function card signature: `impl Trait` constraints, written-vs-desugared
//! argument-position sugar, and `for<'a>` HRTB bounds. Lifetime declaration
//! chips ([`LifetimeChip`](crate::node::LifetimeChip)) render through the
//! same chip primitive ([`ChipPrimitive`]), so every annotation chip on a
//! card stays visually consistent.
//!
//! The pure model ([`TypeAnnotation`]) does not depend on Dioxus and can be
//! used and tested headlessly.
//!
//! Fidelity contract (decision D4): the chip always shows the WRITTEN form.
//! The desugared form is analysis, not representation — macro-style
//! expansion in the graph is forbidden in v1, so the expansion view only
//! renders when the consumer opts in via
//! [`TypeAnnotationChip::show_desugared`].

use dioxus::prelude::*;

/// State variants of a type annotation chip (issue #140). Each variant is a
/// distinct visual state (BEM modifier class) and always renders its written
/// form on the chip; only [`TypeAnnotation::Desugared`] carries the extra
/// analysis text for the optional expansion view.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TypeAnnotation {
    /// `impl Trait` chip: the written constraint text, for example
    /// `impl Iterator<Item = u32>` on a function card's return.
    ImplTrait {
        /// The written constraint, e.g. `impl Iterator<Item = u32>`.
        constraint: String,
    },
    /// Argument-position sugar for a generic bound: `impl Fn(i32) -> i32`
    /// in argument position is sugar for `<F: Fn(i32) -> i32>`. The chip
    /// shows the written form; `desugared` carries the desugared form for
    /// the optional expansion view (analysis only — decision D4 keeps
    /// macro-style expansion out of the graph).
    Desugared {
        /// The written form shown on the chip, e.g. `impl Fn(i32) -> i32`.
        written: String,
        /// The desugared form shown by the expansion view only, e.g.
        /// `<F: Fn(i32) -> i32>`.
        desugared: String,
    },
    /// HRTB chip: the `for<'a>` quantifier shown on the bound. Structural
    /// lifetime scoping is deferred (issue #140), so the quantifier is a
    /// plain string rather than a bound structure.
    Hrtb {
        /// The quantifier, e.g. `for<'a>`.
        quantifier: String,
        /// The bound the quantifier scopes, e.g. `Fn(&'a str) -> &'a str`.
        bound: String,
    },
}

impl TypeAnnotation {
    /// Text rendered on the chip: always the written form (fidelity
    /// contract). For [`TypeAnnotation::Hrtb`] the quantifier and bound are
    /// joined with a space.
    #[must_use]
    pub fn written_text(&self) -> String {
        match self {
            TypeAnnotation::ImplTrait { constraint } => constraint.clone(),
            TypeAnnotation::Desugared { written, .. } => written.clone(),
            TypeAnnotation::Hrtb { quantifier, bound } => {
                format!("{quantifier} {bound}")
            }
        }
    }

    /// The desugared form of this annotation, if it has one; only
    /// [`TypeAnnotation::Desugared`] carries it. The expansion view of
    /// [`TypeAnnotationChip`] renders this text when opted in.
    #[must_use]
    pub const fn desugared_text(&self) -> Option<&str> {
        match self {
            TypeAnnotation::Desugared { desugared, .. } => Some(desugared.as_str()),
            TypeAnnotation::ImplTrait { .. } | TypeAnnotation::Hrtb { .. } => None,
        }
    }

    /// BEM modifier class for this state variant; the variants are visually
    /// distinct via theme tokens (issue #140).
    #[must_use]
    pub const fn scss_class(&self) -> &'static str {
        match self {
            TypeAnnotation::ImplTrait { .. } => "sd-node--annotation-impl-trait",
            TypeAnnotation::Desugared { .. } => "sd-node--annotation-desugared",
            TypeAnnotation::Hrtb { .. } => "sd-node--annotation-hrtb",
        }
    }
}

/// Shared chip primitive: renders `span.sd-node__chip` with a state-specific
/// BEM modifier class. [`TypeAnnotationChip`] and
/// [`LifetimeChip`](crate::node::LifetimeChip) both render through this
/// primitive, so lifetime declarations and type annotations stay visually
/// consistent on every card.
#[component]
pub(crate) fn ChipPrimitive(class: String, text: String) -> Element {
    rsx! {
        span {
            class: "sd-node__chip {class}",
            "{text}"
        }
    }
}

/// Renders a [`TypeAnnotation`] chip: the written form on the chip itself,
/// plus an optional expansion view for the desugared form. Zero config
/// (`show_desugared` unset) renders the written form only, reproducing the
/// plain chip behavior; the expansion view is caller opt-in because the
/// desugared form is analysis, not representation (decision D4).
#[component]
pub fn TypeAnnotationChip(
    /// The annotation to render; the chip always shows its written form.
    annotation: TypeAnnotation,
    /// Opt-in expansion view: when `true` and the annotation is
    /// [`TypeAnnotation::Desugared`], also renders the desugared form with
    /// `desugared_label`. Defaults to `false`.
    #[props(default)]
    show_desugared: bool,
    /// Label shown before the desugared text in the expansion view;
    /// user-visible text should come from the caller.
    #[props(default = "// desugars to".to_string())]
    desugared_label: String,
) -> Element {
    let text = annotation.written_text();
    let class = annotation.scss_class().to_string();
    let expansion = if show_desugared {
        annotation.desugared_text().map(str::to_string)
    } else {
        None
    };
    rsx! {
        ChipPrimitive { class, text }
        if let Some(desugared) = expansion {
            span {
                class: "sd-node__chip-desugared",
                "{desugared_label} {desugared}"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TypeAnnotation;

    fn impl_trait() -> TypeAnnotation {
        TypeAnnotation::ImplTrait {
            constraint: "impl Iterator<Item = u32>".into(),
        }
    }

    fn desugared() -> TypeAnnotation {
        TypeAnnotation::Desugared {
            written: "impl Fn(i32) -> i32".into(),
            desugared: "<F: Fn(i32) -> i32>".into(),
        }
    }

    fn hrtb() -> TypeAnnotation {
        TypeAnnotation::Hrtb {
            quantifier: "for<'a>".into(),
            bound: "Fn(&'a str) -> &'a str".into(),
        }
    }

    #[test]
    fn impl_trait_chip_shows_written_constraint() {
        assert_eq!(impl_trait().written_text(), "impl Iterator<Item = u32>");
        assert_eq!(impl_trait().desugared_text(), None);
    }

    #[test]
    fn desugared_chip_shows_written_form_and_carries_expansion() {
        let annotation = desugared();
        // Fidelity contract: the written form is what the chip shows.
        assert_eq!(annotation.written_text(), "impl Fn(i32) -> i32");
        // The desugared form is analysis data for the opt-in expansion view.
        assert_eq!(annotation.desugared_text(), Some("<F: Fn(i32) -> i32>"));
    }

    #[test]
    fn hrtb_chip_joins_quantifier_and_bound() {
        assert_eq!(hrtb().written_text(), "for<'a> Fn(&'a str) -> &'a str");
        assert_eq!(hrtb().desugared_text(), None);
    }

    #[test]
    fn state_variants_have_distinct_classes() {
        let classes = [
            impl_trait().scss_class(),
            desugared().scss_class(),
            hrtb().scss_class(),
        ];
        for (i, a) in classes.iter().enumerate() {
            for (j, b) in classes.iter().enumerate() {
                if i != j {
                    assert_ne!(a, b, "state variants must be visually distinct");
                }
            }
        }
    }

    #[test]
    fn only_desugared_variant_carries_expansion_text() {
        assert!(impl_trait().desugared_text().is_none());
        assert!(hrtb().desugared_text().is_none());
        assert!(desugared().desugared_text().is_some());
    }
}
