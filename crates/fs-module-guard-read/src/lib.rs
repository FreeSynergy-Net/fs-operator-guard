//! The read side of the module contract for the guard: what the guard DECLARES, and nothing it holds.
//!
//! Pattern: Strategy (`ModuleRead`, the reading half of a module) + Null Object (a module that serves no records: every read refuses with a code, the
//! change feed never emits). Deviation: no `ModuleCore` (the changing half) on purpose: a generic `apply` would bypass the device proof of the guard's own
//! methods (every one of them is signed by a device of the owner), so changes stay on the engine.
//!
//! The guard shows nothing through the generic read path: `page`, `blob` and `changes` REFUSE with a code (an empty `Ok` would say "nothing is guarded"),
//! `feed` never emits, `rules` deny every command and hide every field. What it declares ([`Declaration`](fs_kernel_interfaces::module::Declaration)) comes
//! from `GuardMethod::served_word`, the one list of what the guard serves: define once.

mod declared;
mod module;
mod rules;

pub use declared::{Unspecified, declaration, declaration_from};
pub use module::GuardModule;
pub use rules::NoCommands;
