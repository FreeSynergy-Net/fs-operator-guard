//! The registry the door reads: one bound guard per capability, one revision per state, a digest that follows every change.

use fs_core_contract::ActorId;
use fs_core_contract::names::{ParticipantName, SeatKind};
use fs_core_door_guard::{
    Capability, DEFAULT_MAX_DEPTH, DEFAULT_MAX_NODES, GuardBody, GuardBounds, GuardRegistry,
    GuardRevision, PositiveRef, RegistryError, Target,
};
use fs_core_value::{CheckedName, CommandWord, KindName, ModuleName};
use fs_module_guard_registry::{Binding, Snapshot, SnapshotError, SnapshotRegistry, Who};

fn capability(word: &str) -> Capability {
    Capability::new(
        ModuleName::parse("message").unwrap(),
        CommandWord::parse(word).unwrap(),
    )
}

fn seat(name: &str) -> ActorId {
    ActorId::seat(
        ParticipantName::parse(name).unwrap(),
        SeatKind::parse("ai").unwrap(),
    )
}

fn bounds() -> GuardBounds {
    GuardBounds::new(DEFAULT_MAX_DEPTH, DEFAULT_MAX_NODES).unwrap()
}

fn target(word: &str) -> Target {
    Target::capability(capability(word), KindName::parse("message").unwrap())
}

fn registry(rev: u64, bindings: Vec<Binding>) -> SnapshotRegistry {
    SnapshotRegistry::new(Snapshot::new(GuardRevision::new(rev), bindings, &bounds()).unwrap())
}

fn release(word: &str, who: &[&str]) -> Binding {
    Binding {
        capability: capability(word),
        who: Who::Listed(who.iter().map(|n| seat(n)).collect()),
    }
}

#[test]
fn a_release_binds_one_listed_guard_to_its_capability_only() {
    let reg = registry(3, vec![release("list", &["claude-1"])]);
    let rev = reg.revision().unwrap();
    assert_eq!(rev, GuardRevision::new(3));
    let own = reg.guards(rev, &target("list")).unwrap();
    assert_eq!(own.len(), 1);
    match own[0].body() {
        GuardBody::Tree(guard) => assert!(
            matches!(guard.tree(), fs_core_door_guard::GuardTree::Leaf(PositiveRef::Listed(l)) if l == &vec![seat("claude-1")])
        ),
        other => panic!("not a tree: {other:?}"),
    }
    assert!(
        reg.guards(rev, &target("send")).unwrap().is_empty(),
        "no guard for a capability nobody bound"
    );
}

#[test]
fn a_revoke_is_a_new_revision_and_the_old_revision_is_refused() {
    let before = registry(3, vec![release("list", &["claude-1", "claude-2"])]);
    let after = registry(4, vec![release("list", &["claude-2"])]);
    let digest_before = before.digest(GuardRevision::new(3)).unwrap();
    let digest_after = after.digest(GuardRevision::new(4)).unwrap();
    assert_ne!(
        digest_before, digest_after,
        "the digest follows the removed participant"
    );
    // A step that read revision 3 meets the new state: refused, never answered from the other state.
    assert_eq!(
        after
            .guards(GuardRevision::new(3), &target("list"))
            .unwrap_err(),
        RegistryError::Unreadable
    );
    assert_eq!(
        after.digest(GuardRevision::new(3)).unwrap_err(),
        RegistryError::Unreadable
    );
    assert_eq!(
        after.bound_count(GuardRevision::new(3)).unwrap_err(),
        RegistryError::Unreadable
    );
}

#[test]
fn nobody_and_an_empty_list_are_refused_at_load_never_a_pass() {
    for who in [Who::Nobody, Who::Listed(vec![])] {
        let reg = registry(
            1,
            vec![Binding {
                capability: capability("send"),
                who,
            }],
        );
        let found = reg.guards(GuardRevision::new(1), &target("send")).unwrap();
        assert_eq!(found.len(), 1);
        match found[0].body() {
            GuardBody::Stored(stored) => {
                let made = fs_core_door_guard::Guard::from_stored(stored, &bounds());
                assert!(made.is_err(), "an empty allow-list lets nobody pass");
            }
            other => panic!("not a stored empty list: {other:?}"),
        }
    }
}

#[test]
fn a_person_only_capability_is_the_human_base() {
    // A word has no dot: the old id `account.secret` is the module `account` and the word `secret`.
    let secret = Capability::new(
        ModuleName::parse("account").unwrap(),
        CommandWord::parse("secret").unwrap(),
    );
    let reg = registry(
        1,
        vec![Binding {
            capability: secret.clone(),
            who: Who::Human,
        }],
    );
    let found = reg
        .guards(
            GuardRevision::new(1),
            &Target::capability(secret, KindName::parse("account").unwrap()),
        )
        .unwrap();
    match found[0].body() {
        GuardBody::Tree(guard) => assert!(matches!(
            guard.tree(),
            fs_core_door_guard::GuardTree::Leaf(PositiveRef::Human)
        )),
        other => panic!("not a tree: {other:?}"),
    }
}

#[test]
fn a_list_over_the_ceiling_refuses_the_whole_snapshot() {
    let ceiling = bounds().max_listed();
    let names: Vec<String> = (0..=ceiling).map(|i| format!("claude-{i}")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let err = Snapshot::new(
        GuardRevision::new(1),
        vec![release("list", &refs)],
        &bounds(),
    )
    .unwrap_err();
    assert_eq!(err, SnapshotError::ListTooLong);
}

#[test]
fn a_capability_bound_twice_refuses_the_whole_snapshot() {
    let err = Snapshot::new(
        GuardRevision::new(1),
        vec![release("list", &["a-1"]), release("list", &["b-1"])],
        &bounds(),
    )
    .unwrap_err();
    assert_eq!(err, SnapshotError::Duplicate);
}

#[test]
fn the_digest_is_read_from_the_bound_rows_not_from_the_order() {
    let one = registry(
        2,
        vec![release("list", &["a-1"]), release("open", &["b-1"])],
    );
    let two = registry(
        2,
        vec![release("open", &["b-1"]), release("list", &["a-1"])],
    );
    let rev = GuardRevision::new(2);
    assert_eq!(one.digest(rev).unwrap(), two.digest(rev).unwrap());
    assert_eq!(one.bound_count(rev).unwrap(), 2);
}
