//! The door's registry over one snapshot.
//!
//! Pattern: Repository (the door's trait) over an immutable value; a new state is a NEW registry, so the revision a step reads cannot
//! change under it.

use fs_core_door_guard::{
    Digest, GuardRef, GuardRegistry, GuardRevision, RegistryError, Target, guard_set_digest,
};

use crate::Snapshot;

/// The registry of the guard module at one snapshot.
#[derive(Clone, Debug)]
pub struct SnapshotRegistry {
    snapshot: Snapshot,
}

impl SnapshotRegistry {
    /// The registry over a snapshot.
    #[must_use]
    pub fn new(snapshot: Snapshot) -> Self {
        Self { snapshot }
    }

    /// The snapshot.
    #[must_use]
    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }

    /// A read at another revision than the one this registry holds is refused: the state moved, the step starts again.
    fn at(&self, rev: GuardRevision) -> Result<(), RegistryError> {
        if rev == self.snapshot.revision() {
            Ok(())
        } else {
            Err(RegistryError::Unreadable)
        }
    }
}

impl GuardRegistry for SnapshotRegistry {
    fn revision(&self) -> Result<GuardRevision, RegistryError> {
        Ok(self.snapshot.revision())
    }

    fn bound_count(&self, rev: GuardRevision) -> Result<u64, RegistryError> {
        self.at(rev)?;
        Ok(self.snapshot.count())
    }

    fn digest(&self, rev: GuardRevision) -> Result<Digest, RegistryError> {
        self.at(rev)?;
        Ok(guard_set_digest(&self.snapshot.all()))
    }

    fn guards(&self, rev: GuardRevision, target: &Target) -> Result<Vec<GuardRef>, RegistryError> {
        self.at(rev)?;
        Ok(self.snapshot.for_capability(target.capability_word()))
    }
}
