//! Accessibility primitives extracted from `shadow-design` (issue #81).
//!
//! This crate is consumed through re-export shims in the `shadow-design`
//! facade, so every item remains reachable at its historical path
//! (`shadow_design::a11y::*`, `shadow_design::locale::*`). It exists to
//! compile and cache independently of the component library.

pub mod a11y;
pub mod locale;
