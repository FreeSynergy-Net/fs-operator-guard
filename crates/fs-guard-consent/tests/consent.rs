//! The owner consent for an AI read: absent means no; only the owner in person grants or revokes; a consent covers one record or one
//! kind of the owner, for the AI seats or one seat, `read` only, until its expiry.

use fs_core_time::Utc;
use fs_core_value::{CheckedName as _, KindName, ObjectId, Reference};
use fs_guard_consent::{
    Ask, Asker, CONSENT_LIFE_MAX_MILLIS, Consent, Grantee, Maker, Refused, Subject, allows,
};

const HOUR: i64 = 3_600_000;

fn now() -> Utc {
    Utc::from_millis(1_800_000_000_000)
}

fn later(millis: i64) -> Utc {
    Utc::from_millis(now().millis() + millis)
}

fn owner() -> Reference {
    Reference::parse("person:owner").expect("a reference")
}

fn record(n: u8) -> ObjectId {
    ObjectId::from_bytes([n, 1, 1, 1, 1, 1, 0x70, 1, 0x80, 1, 1, 1, 1, 1, 1, 1]).expect("an id")
}

fn kind() -> KindName {
    KindName::parse("Text").expect("a kind")
}

fn in_person() -> Maker {
    Maker::Person(owner())
}

fn grant(subject: Subject, grantee: Grantee, life: i64) -> Result<Consent, Refused> {
    Consent::grant(owner(), subject, grantee, later(life), &in_person(), now())
}

fn ask(n: u8, seat: &str, ai: bool) -> Ask {
    Ask {
        record: record(n),
        kind: kind(),
        owner: owner(),
        asker: Asker {
            seat: Reference::parse(seat).expect("a seat"),
            ai,
        },
    }
}

#[test]
fn no_consent_at_all_means_no() {
    assert!(!allows(&[], &ask(1, "seat:claude-1", true), now()));
}

#[test]
fn a_live_consent_for_the_record_lets_an_ai_seat_read_it_and_nothing_else() {
    let consent = grant(Subject::Record(record(1)), Grantee::AnyAi, HOUR).expect("granted");
    let all = [consent];
    assert!(allows(&all, &ask(1, "seat:claude-1", true), now()));
    assert!(
        !allows(&all, &ask(2, "seat:claude-1", true), now()),
        "another record"
    );
}

#[test]
fn a_consent_for_a_kind_covers_every_record_of_that_kind_of_the_owner() {
    let consent = grant(Subject::Kind(kind()), Grantee::AnyAi, HOUR).expect("granted");
    let all = [consent];
    assert!(allows(&all, &ask(1, "seat:claude-1", true), now()));
    assert!(allows(&all, &ask(9, "seat:claude-1", true), now()));
    let mut other_kind = ask(1, "seat:claude-1", true);
    other_kind.kind = KindName::parse("Password").expect("a kind");
    assert!(!allows(&all, &other_kind, now()), "another kind");
}

#[test]
fn a_consent_never_covers_a_record_of_another_owner() {
    let consent = grant(Subject::Kind(kind()), Grantee::AnyAi, HOUR).expect("granted");
    let mut theirs = ask(1, "seat:claude-1", true);
    theirs.owner = Reference::parse("person:other").expect("a reference");
    assert!(!allows(&[consent], &theirs, now()));
}

#[test]
fn the_grantee_is_the_ai_seats_or_one_named_seat() {
    let any = grant(Subject::Record(record(1)), Grantee::AnyAi, HOUR).expect("granted");
    assert!(allows(
        &[any.clone()],
        &ask(1, "seat:claude-2", true),
        now()
    ));
    assert!(
        !allows(&[any], &ask(1, "seat:helper", false), now()),
        "a seat that is not an AI seat is not covered by the AI kind"
    );
    let one = grant(
        Subject::Record(record(1)),
        Grantee::Seat(Reference::parse("seat:claude-1").expect("a seat")),
        HOUR,
    )
    .expect("granted");
    assert!(allows(
        &[one.clone()],
        &ask(1, "seat:claude-1", true),
        now()
    ));
    assert!(!allows(&[one], &ask(1, "seat:claude-2", true), now()));
}

#[test]
fn an_expired_consent_is_no_consent_and_the_expiry_instant_itself_is_over() {
    let consent = grant(Subject::Record(record(1)), Grantee::AnyAi, HOUR).expect("granted");
    let all = [consent];
    assert!(allows(
        &all,
        &ask(1, "seat:claude-1", true),
        later(HOUR - 1)
    ));
    assert!(!allows(&all, &ask(1, "seat:claude-1", true), later(HOUR)));
    assert!(!allows(
        &all,
        &ask(1, "seat:claude-1", true),
        later(HOUR + 1)
    ));
}

#[test]
fn the_expiry_is_required_in_the_future_and_has_a_ceiling() {
    for life in [0, -1, -HOUR] {
        assert_eq!(
            grant(Subject::Record(record(1)), Grantee::AnyAi, life).err(),
            Some(Refused::ExpiryNotInFuture),
            "life {life}"
        );
    }
    assert!(
        grant(
            Subject::Record(record(1)),
            Grantee::AnyAi,
            CONSENT_LIFE_MAX_MILLIS
        )
        .is_ok()
    );
    assert_eq!(
        grant(
            Subject::Record(record(1)),
            Grantee::AnyAi,
            CONSENT_LIFE_MAX_MILLIS + 1
        )
        .err(),
        Some(Refused::ExpiryTooFar)
    );
}

#[test]
fn only_the_owner_in_person_grants() {
    for maker in [
        Maker::Run,
        Maker::Ai,
        Maker::Machine,
        Maker::Person(Reference::parse("person:other").expect("a reference")),
    ] {
        assert_eq!(
            Consent::grant(
                owner(),
                Subject::Record(record(1)),
                Grantee::AnyAi,
                later(HOUR),
                &maker,
                now()
            )
            .err(),
            Some(Refused::NotTheOwnerInPerson),
            "{maker:?}"
        );
    }
}

#[test]
fn a_revoked_consent_is_no_consent_and_only_the_owner_in_person_revokes() {
    let mut consent = grant(Subject::Record(record(1)), Grantee::AnyAi, HOUR).expect("granted");
    for maker in [Maker::Run, Maker::Ai, Maker::Machine] {
        assert_eq!(
            consent.revoke(&maker).err(),
            Some(Refused::NotTheOwnerInPerson)
        );
    }
    assert_eq!(
        consent
            .revoke(&Maker::Person(
                Reference::parse("person:other").expect("a reference")
            ))
            .err(),
        Some(Refused::NotTheOwnerInPerson)
    );
    assert!(allows(
        &[consent.clone()],
        &ask(1, "seat:claude-1", true),
        now()
    ));
    consent.revoke(&in_person()).expect("revoked");
    assert!(consent.is_revoked());
    assert!(!allows(&[consent], &ask(1, "seat:claude-1", true), now()));
}

#[test]
fn the_word_is_read_and_nothing_can_widen_it() {
    let consent = grant(Subject::Record(record(1)), Grantee::AnyAi, HOUR).expect("granted");
    assert_eq!(consent.word().as_str(), "read");
}

#[test]
fn one_live_consent_among_dead_ones_is_enough() {
    let mut dead = grant(Subject::Record(record(1)), Grantee::AnyAi, HOUR).expect("granted");
    dead.revoke(&in_person()).expect("revoked");
    let live = grant(Subject::Record(record(1)), Grantee::AnyAi, HOUR).expect("granted");
    assert!(allows(&[dead, live], &ask(1, "seat:claude-1", true), now()));
}

#[test]
fn the_refusals_have_stable_codes() {
    assert_eq!(
        Refused::ExpiryNotInFuture.code(),
        "consent-expiry-not-in-future"
    );
    assert_eq!(Refused::ExpiryTooFar.code(), "consent-expiry-too-far");
    assert_eq!(
        Refused::NotTheOwnerInPerson.code(),
        "consent-not-the-owner-in-person"
    );
}
