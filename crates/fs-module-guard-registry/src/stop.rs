//! The stop state: a read side for the door and a separate write side for the human-only verbs.
//!
//! Pattern: Port with a split write side. The reader is the door's `StopSource` and has no way to write; the writer is not `Clone` and is
//! handed only to the module's human-only verbs (stop, reopen). Until the first write the reader is unreadable (the door refuses: fail
//! closed at boot). The age is measured on this module's own monotonic clock.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use fs_core_door_guard::{StopReading, StopSource, StopState, StopUnreadable};

type Cell = Arc<Mutex<Option<(StopState, Instant)>>>;

/// The write side of the stop state.
#[derive(Debug)]
pub struct StopWriter {
    cell: Cell,
}

/// The read side of the stop state: what the door reads.
#[derive(Clone, Debug)]
pub struct StopReader {
    cell: Cell,
}

/// A writer and a reader of one stop state; the state starts unreadable.
#[must_use]
pub fn stop_pair() -> (StopWriter, StopReader) {
    let cell: Cell = Arc::new(Mutex::new(None));
    (
        StopWriter {
            cell: Arc::clone(&cell),
        },
        StopReader { cell },
    )
}

impl StopWriter {
    /// Records the state as read just now (a refresh with the same state keeps the age small; the source refreshes at least as often as
    /// the ceiling of the door).
    pub fn record(&self, state: StopState) {
        // A poisoned lock still holds a state; the new write replaces it.
        let mut cell = self
            .cell
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *cell = Some((state, Instant::now()));
    }
}

impl StopSource for StopReader {
    fn reading(&self) -> Result<StopReading, StopUnreadable> {
        // A poisoned lock means a writer panicked: the state is not trusted, the door refuses.
        let cell = self.cell.lock().map_err(|_| StopUnreadable)?;
        let (state, at) = (*cell).ok_or(StopUnreadable)?;
        Ok(StopReading {
            state,
            age: at.elapsed(),
        })
    }
}
