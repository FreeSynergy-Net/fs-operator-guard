//! Pattern: Value Object (a closed refusal) – why a consent was not made or not changed; the codes are stable.

/// Why a consent was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refused {
    /// The expiry is not after now (a consent always has a future expiry).
    ExpiryNotInFuture,
    /// The expiry is further away than the ceiling.
    ExpiryTooFar,
    /// The maker is not the owner in person (a run, an AI, a machine or another person).
    NotTheOwnerInPerson,
}

impl Refused {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::ExpiryNotInFuture => "consent-expiry-not-in-future",
            Self::ExpiryTooFar => "consent-expiry-too-far",
            Self::NotTheOwnerInPerson => "consent-not-the-owner-in-person",
        }
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for Refused {}
