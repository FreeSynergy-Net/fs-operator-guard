//! Pattern: Specification – the one question the host asks: may this asker READ this record now?

use fs_core_time::Utc;
use fs_core_value::{KindName, ObjectId, Reference};

use crate::{Consent, Grantee, Subject};

/// Who asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asker {
    /// The seat of the asker.
    pub seat: Reference,
    /// Whether the seat kind is `ai`.
    pub ai: bool,
}

/// A read of one record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    /// The record.
    pub record: ObjectId,
    /// Its kind.
    pub kind: KindName,
    /// Its owner.
    pub owner: Reference,
    /// Who asks.
    pub asker: Asker,
}

/// Whether a live consent of the record's owner covers the read. No consent, an expired or a revoked one, another owner's, another
/// record's or kind's, or another seat's all give `false`: absent means no.
#[must_use]
pub fn allows(consents: &[Consent], ask: &Ask, now: Utc) -> bool {
    consents.iter().any(|consent| {
        consent.is_live(now)
            && consent.owner() == &ask.owner
            && covers_subject(consent, ask)
            && covers_asker(consent, ask)
    })
}

fn covers_subject(consent: &Consent, ask: &Ask) -> bool {
    match consent.subject() {
        Subject::Record(record) => *record == ask.record,
        Subject::Kind(kind) => *kind == ask.kind,
    }
}

fn covers_asker(consent: &Consent, ask: &Ask) -> bool {
    match consent.grantee() {
        Grantee::AnyAi => ask.asker.ai,
        Grantee::Seat(seat) => *seat == ask.asker.seat,
    }
}
