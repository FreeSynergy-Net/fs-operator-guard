//! What the guard module hands to the door (plan step 4, PLAN-guard-on-core-door.md).
//!
//! * [`SnapshotRegistry`] - the door's `GuardRegistry` over ONE immutable [`Snapshot`]: a revision and one bound guard per capability
//!   (who may call it). A release or a revoke makes a NEW snapshot with the next revision; the door reads at one revision per step, and a
//!   read at another revision is a refusal (fail closed). The digest is computed from the bound rows at every read, never stored.
//! * [`stop_pair`] - the stop state as a read-only `StopSource` for the door and a separate [`StopWriter`] for the human-only verbs. The
//!   reader is unreadable until the first write (fail closed at boot) and reports the age of the state on its own monotonic clock.
//!
//! No store, no clock of the wall, no repository: the module's state document builds the snapshot and writes the stop.
//!
//! Pattern: Repository behind the door's trait (the registry) + Port with a split write side (the stop).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod registry;
mod snapshot;
mod stop;

pub use registry::SnapshotRegistry;
pub use snapshot::{Binding, Snapshot, SnapshotError, Who};
pub use stop::{StopReader, StopWriter, stop_pair};
