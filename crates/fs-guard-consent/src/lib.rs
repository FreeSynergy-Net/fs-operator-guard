//! Pattern: Value Object – the kind `Consent`: the owner's consent for an AI to READ one record or every record of one kind of the owner.
//!
//! Absent means no: [`allows`] is `false` unless a live consent covers the ask. A consent names its owner, its subject (a record or a kind),
//! its grantee (the AI seats, or one named seat), the one word `read`, a required expiry and a revoked flag. Only the owner IN PERSON grants
//! or revokes (no run, no AI, no machine, no other person). There is no undo, restore, trash or layer-copy word for a consent here: a
//! revoked consent stays revoked. The host asks [`allows`] for a read whose origin is at the AI ceiling; this crate decides nothing else.

mod ask;
mod consent;
mod maker;
mod refused;

pub use ask::{Ask, Asker, allows};
pub use consent::{CONSENT_LIFE_MAX_MILLIS, Consent, ConsentWord, Grantee, Subject};
pub use maker::Maker;
pub use refused::Refused;
