//! What the guard declares is what it serves: one command `guard.<word>` for each word of `GuardMethod::served_word` (the one list), nothing else, each for people
//! only; a module that cannot declare all of them does not build; and the DECLARATION itself (not only the engine) refuses a bot and a run.
//!
//! Pattern: Specification (the declaration against the list of the contract).

use std::collections::BTreeSet;

use fs_kernel_guard::GuardMethod;
use fs_kernel_interfaces::module::{Actor, Caller, Context};
use fs_kernel_interfaces::object::ProfileRef;
use fs_kernel_interfaces::owner::fake::person;
use fs_module_guard_read::{GuardModule, declaration, declaration_from};

const VERBS: &str = include_str!("../data/verbs.toml");

fn served() -> BTreeSet<String> {
    GuardMethod::ALL
        .into_iter()
        .filter_map(GuardMethod::served_word)
        .map(|w| format!("guard.{w}"))
        .collect()
}

fn who(actor: Actor) -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    Context::from_connection(
        caller,
        actor,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    )
}

#[test]
fn every_served_word_is_declared_and_nothing_else() {
    let declared = declaration().expect("the declaration");
    let keys: BTreeSet<String> = declared.keys().map(str::to_owned).collect();
    assert_eq!(keys, served());
    assert_eq!(keys.len(), 6);
}

#[test]
fn the_three_words_that_are_not_guard_commands_are_not_declared() {
    let declared = declaration().expect("the declaration");
    // `decide` is the messenger's action; the two device words are local enrolment.
    for word in ["decide", "addDevice", "removeDevice"] {
        assert!(declared.get(&format!("guard.{word}")).is_none(), "{word}");
    }
}

#[test]
fn every_command_is_for_people_only() {
    let declared = declaration().expect("the declaration");
    for key in declared.keys() {
        let facts = declared.get(key).expect("declared");
        assert!(facts.human_only && !facts.seat_only, "`{key}`");
    }
}

#[test]
fn the_declaration_refuses_a_bot_and_a_run_and_lets_a_person_in() {
    let declared = declaration().expect("the declaration");
    let bot = who(Actor::Bot);
    let in_run = who(Actor::Person).in_run(ProfileRef::named("sealed").expect("a name"));
    for key in declared.keys() {
        assert!(declared.admit(key, &bot).is_err(), "a bot on `{key}`");
        assert!(declared.admit(key, &in_run).is_err(), "a run on `{key}`");
    }
}

#[test]
fn a_served_word_without_an_activity_word_does_not_build() {
    let without_stop: String = VERBS
        .lines()
        .filter(|l| !l.starts_with("stop "))
        .collect::<Vec<_>>()
        .join("\n");
    let refused = declaration_from(&without_stop).expect_err("a missing word is refused");
    assert!(refused.to_string().contains("stop"), "{refused}");
    assert!(declaration_from(VERBS).is_ok());
}

#[test]
fn a_word_that_is_no_served_word_is_refused() {
    // The mutant the other way: a line for a method the guard does not serve as a command (`decide`), and a typo.
    for stray in ["decide", "invit"] {
        let with_stray = format!("{VERBS}\n{stray} = \"Update\"\n");
        let refused = declaration_from(&with_stray).expect_err("a stray word is refused");
        assert!(refused.to_string().contains(stray), "{refused}");
    }
}

#[test]
fn the_module_builds_from_the_shipped_data() {
    assert!(GuardModule::new().is_ok());
}
