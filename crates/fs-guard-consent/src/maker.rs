//! Pattern: Value Object (closed set) – who asks to make or revoke a consent.

use fs_core_value::Reference;

/// Who makes or revokes a consent. Only [`Maker::Person`] with the owner's own reference can; every other maker is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Maker {
    /// A person in person, by their reference.
    Person(Reference),
    /// A workflow run (even one started by the owner).
    Run,
    /// An AI seat.
    Ai,
    /// A machine seat.
    Machine,
}
