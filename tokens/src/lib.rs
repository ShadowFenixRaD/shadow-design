//! Reactive theme engine extracted from `shadow-design` (issue #81).
//!
//! This crate is consumed through a re-export shim in the `shadow-design`
//! facade, so every item remains reachable at its historical path
//! (`shadow_design::theme::*`). It exists to compile and cache independently
//! of the component library. The SCSS token sources stay in `shadow-design`
//! because the user-facing `STYLES` asset resolves relative to that crate.

pub mod theme;
