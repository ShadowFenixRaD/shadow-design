//! Cancellation tracking for eval-recv listener tasks (issue #99).
//!
//! The listener-style hooks (`use_click_outside`, `use_hotkey`, `use_idle`,
//! `use_intersection_observer`, `use_media_query`, `use_window_scroll`) and the
//! `Affix` component each run a `use_effect` whose body spawns a task that
//! loops on `eval.recv::<...>()`. That loop only ends when the JS side closes
//! the channel — which never happens for these listeners — or when the task is
//! cancelled. Dioxus cancels scope-spawned tasks automatically on unmount, but
//! an effect **re-run** (any tracked signal change, e.g. a prop update) spawns
//! a fresh task while the previous one stays blocked on `recv` forever, leaking
//! one task per re-run until unmount (#99).
//!
//! [`RecvTaskSlot`] stores the current run's task in hook state so each effect
//! re-run can cancel the stale task before installing the new listener.

use std::rc::Rc;

/// Slot holding the active effect run's eval-recv task so stale tasks can be
/// cancelled on effect re-runs instead of leaking (issue #99).
///
/// The inner state lives behind an [`Rc`], and cloning a slot yields another
/// handle pointing at the SAME underlying slot (never a copy): `use_hook`
/// requires its state type to be `Clone`, and every clone of the hook value
/// must observe and mutate one shared task cell. Do not replace this with a
/// plain derive over owned state — that would break slot-sharing semantics.
///
/// Create it with [`RecvTaskSlot::new`] inside a hook context, call
/// [`RecvTaskSlot::cancel_stale`] at the start of every `use_effect` body, and
/// record the freshly spawned task with [`RecvTaskSlot::set`]. Tasks are
/// cancelled again automatically by Dioxus when the owning component unmounts.
#[derive(Clone)]
pub(crate) struct RecvTaskSlot(Rc<std::cell::RefCell<Option<dioxus::prelude::dioxus_core::Task>>>);

impl Default for RecvTaskSlot {
    fn default() -> Self {
        Self(Rc::new(std::cell::RefCell::new(None)))
    }
}

impl RecvTaskSlot {
    /// Create the slot in hook state (must be called from a hook context).
    #[must_use]
    pub fn new() -> Self {
        dioxus::prelude::use_hook(Self::default)
    }

    /// Cancel the task spawned by the previous effect run, if any.
    ///
    /// Call this at the top of the `use_effect` body before spawning a new
    /// recv loop; without it every re-run leaks a task blocked on `eval.recv()`
    /// until unmount (#99). Cancelling an already-finished or already-removed
    /// task is a no-op.
    pub fn cancel_stale(&self) {
        // Take the stale task out and drop the borrow BEFORE cancelling:
        // `Task::cancel` must not run while the cell is borrowed.
        let stale = self.0.borrow_mut().take();
        if let Some(stale) = stale {
            stale.cancel();
        }
    }

    /// Record the task spawned by the current effect run.
    pub fn set(&self, task: dioxus::prelude::dioxus_core::Task) {
        *self.0.borrow_mut() = Some(task);
    }
}
