//! Pattern: Value Object – one consent and the rules that make and revoke it.

use fs_core_time::Utc;
use fs_core_value::{KindName, ObjectId, Reference};

use crate::{Maker, Refused};

/// The longest life of a consent: 30 days in milliseconds. A longer wish is a new consent made again.
pub const CONSENT_LIFE_MAX_MILLIS: i64 = 30 * 24 * 3_600_000;

/// What a consent covers.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Subject {
    /// One record.
    Record(ObjectId),
    /// Every record of this kind of the owner.
    Kind(KindName),
}

/// Who may read under a consent.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Grantee {
    /// Every AI seat (the seat kind `ai`).
    AnyAi,
    /// One named seat.
    Seat(Reference),
}

/// The word a consent allows: `read`, and nothing can widen it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConsentWord(());

impl ConsentWord {
    /// The word as text.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        "read"
    }
}

/// The owner's consent for an AI read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Consent {
    owner: Reference,
    subject: Subject,
    grantee: Grantee,
    expires: Utc,
    revoked: bool,
}

impl Consent {
    /// Makes a consent of `owner`, expiring at `expires`.
    ///
    /// # Errors
    /// [`Refused::NotTheOwnerInPerson`] unless `by` is the owner in person; [`Refused::ExpiryNotInFuture`] when `expires` is not after
    /// `now`; [`Refused::ExpiryTooFar`] when it is more than [`CONSENT_LIFE_MAX_MILLIS`] after `now`.
    pub fn grant(
        owner: Reference,
        subject: Subject,
        grantee: Grantee,
        expires: Utc,
        by: &Maker,
        now: Utc,
    ) -> Result<Self, Refused> {
        if !is_owner_in_person(&owner, by) {
            return Err(Refused::NotTheOwnerInPerson);
        }
        let life = expires.millis().saturating_sub(now.millis());
        if life <= 0 {
            return Err(Refused::ExpiryNotInFuture);
        }
        if life > CONSENT_LIFE_MAX_MILLIS {
            return Err(Refused::ExpiryTooFar);
        }
        Ok(Self {
            owner,
            subject,
            grantee,
            expires,
            revoked: false,
        })
    }

    /// Revokes the consent for good.
    ///
    /// # Errors
    /// [`Refused::NotTheOwnerInPerson`] unless `by` is the owner in person.
    pub fn revoke(&mut self, by: &Maker) -> Result<(), Refused> {
        if !is_owner_in_person(&self.owner, by) {
            return Err(Refused::NotTheOwnerInPerson);
        }
        self.revoked = true;
        Ok(())
    }

    /// Whether the consent was revoked.
    #[must_use]
    pub const fn is_revoked(&self) -> bool {
        self.revoked
    }

    /// The word the consent allows.
    #[must_use]
    pub const fn word(&self) -> ConsentWord {
        ConsentWord(())
    }

    /// The owner who made it.
    #[must_use]
    pub const fn owner(&self) -> &Reference {
        &self.owner
    }

    /// What it covers.
    #[must_use]
    pub const fn subject(&self) -> &Subject {
        &self.subject
    }

    /// Who may read under it.
    #[must_use]
    pub const fn grantee(&self) -> &Grantee {
        &self.grantee
    }

    /// The instant it ends; at this instant itself it is over.
    #[must_use]
    pub const fn expires(&self) -> Utc {
        self.expires
    }

    /// Whether it is neither revoked nor expired at `now`.
    #[must_use]
    pub fn is_live(&self, now: Utc) -> bool {
        !self.revoked && now < self.expires
    }
}

fn is_owner_in_person(owner: &Reference, by: &Maker) -> bool {
    matches!(by, Maker::Person(person) if person == owner)
}
