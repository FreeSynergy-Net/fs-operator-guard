//! One immutable state of the bound guards.
//!
//! Pattern: Value Object (immutable, made whole or refused). Who may call a capability is one of three things: a person (human only),
//! a listed set (a release: participants released for this program and class), or nobody (a class that asks every time and has no release).

use std::collections::BTreeSet;

use fs_core_contract::ActorId;
use fs_core_door_guard::{
    BindingLevel, Capability, Guard, GuardBody, GuardBounds, GuardFamily, GuardRef, GuardRevision,
    GuardTree, InstanceName, OperatorKind, OperatorRef, PositiveRef, StoredActor, StoredBase,
    StoredTree,
};
use fs_core_value::CheckedName;

/// Who may call a capability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Who {
    /// Only a human (the capability is for a person only).
    Human,
    /// These actors (a release). An empty list is the same as [`Who::Nobody`], by the door's rule that no list lets nobody pass.
    Listed(Vec<ActorId>),
    /// Nobody: the class asks every time, there is no release.
    Nobody,
}

/// One bound guard: a capability and who may call it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    /// The capability the guard is bound to (capability level, every kind).
    pub capability: Capability,
    /// Who may call it.
    pub who: Who,
}

/// A snapshot was refused whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotError {
    /// A list is longer than the ceiling of the door (`GuardBounds::max_listed`).
    ListTooLong,
    /// The same capability is bound twice.
    Duplicate,
    /// The name of a bound guard could not be made (cannot happen for a valid capability).
    Name,
}

/// The bound guards at one revision, each with the capability it is bound to.
#[derive(Clone, Debug)]
pub struct Snapshot {
    revision: GuardRevision,
    bound: Vec<(Capability, GuardRef)>,
}

impl Snapshot {
    /// The snapshot of `bindings` at `revision`; any flaw refuses the whole snapshot.
    ///
    /// # Errors
    /// [`SnapshotError`]: a list over the ceiling, a capability bound twice.
    pub fn new(
        revision: GuardRevision,
        bindings: Vec<Binding>,
        bounds: &GuardBounds,
    ) -> Result<Self, SnapshotError> {
        let mut seen = BTreeSet::new();
        let mut bound = Vec::with_capacity(bindings.len());
        for binding in bindings {
            let key = format!(
                "{}.{}",
                binding.capability.module(),
                binding.capability.word()
            );
            if !seen.insert(key.clone()) {
                return Err(SnapshotError::Duplicate);
            }
            let body = body_of(binding.who, bounds)?;
            let operator = OperatorRef::new(
                OperatorKind::fixed("guard.actors"),
                InstanceName::parse(&instance_of(&key)).map_err(|_| SnapshotError::Name)?,
            );
            bound.push((
                binding.capability,
                GuardRef::new(
                    operator,
                    GuardFamily::Actors,
                    BindingLevel::Capability,
                    body,
                ),
            ));
        }
        Ok(Self { revision, bound })
    }

    /// The revision.
    #[must_use]
    pub fn revision(&self) -> GuardRevision {
        self.revision
    }

    /// How many guards are bound.
    #[must_use]
    pub fn count(&self) -> u64 {
        self.bound.len() as u64
    }

    /// Every bound guard.
    #[must_use]
    pub fn all(&self) -> Vec<GuardRef> {
        self.bound.iter().map(|(_, guard)| guard.clone()).collect()
    }

    /// The guards bound to a capability.
    #[must_use]
    pub fn for_capability(&self, capability: &Capability) -> Vec<GuardRef> {
        self.bound
            .iter()
            .filter(|(c, _)| c == capability)
            .map(|(_, guard)| guard.clone())
            .collect()
    }
}

/// The instance name of the guard of a capability: lower-case, `-` for anything the name does not allow, at most 64 bytes.
fn instance_of(key: &str) -> String {
    let plain: String = key
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let mut name = format!("release-{plain}");
    name.truncate(64);
    name
}

fn body_of(who: Who, bounds: &GuardBounds) -> Result<GuardBody, SnapshotError> {
    match who {
        Who::Human => Ok(GuardBody::Tree(
            Guard::bounded(GuardTree::Leaf(PositiveRef::Human), bounds)
                .map_err(|_| SnapshotError::Name)?,
        )),
        Who::Listed(list) if !list.is_empty() => {
            if list.len() > bounds.max_listed() {
                return Err(SnapshotError::ListTooLong);
            }
            let guard = Guard::bounded(GuardTree::Leaf(PositiveRef::Listed(list)), bounds)
                .map_err(|_| SnapshotError::ListTooLong)?;
            Ok(GuardBody::Tree(guard))
        }
        // Nobody: an empty list is refused when the door loads it, so the target is refused (a coded refusal, never a pass).
        Who::Listed(_) | Who::Nobody => Ok(GuardBody::Stored(StoredTree::Leaf(
            StoredBase::Listed(Vec::<StoredActor>::new()),
        ))),
    }
}
