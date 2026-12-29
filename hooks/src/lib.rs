//! Utility hooks and shared helpers extracted from `shadow-design` (issue #81).
//!
//! Consumed through re-export shims in the `shadow-design` facade, so every
//! item remains reachable at its historical path (`shadow_design::hooks::*`).
//! `util` and `listener_task` travel with the hooks because the listener-style
//! hooks depend on them; the facade keeps private shims at their old
//! `crate::util` / `crate::listener_task` paths.

pub mod hooks;
pub mod listener_task;
pub mod util;
