//! The data answers like the old table of fs-guard for every id of it and for spellings around it (proof; goes with the old table).

use fs_module_guard_rules::{CapabilityRule as New, RiskClass, Rules};
use fs_module_message_contract::ToolCallRisk as R;
use fs_operators_guard_actors::{CapabilityRule as Old, capability_rule, provisional_table};

fn same(old: Old, new: New) -> bool {
    match (old, new) {
        (Old::NeverForAi, New::NeverForAi) => true,
        (Old::Risk(o), New::Risk(n)) => {
            matches!(
                (o, n),
                (R::ReadsOnly, RiskClass::ReadsOnly)
                    | (R::Changes, RiskClass::Changes)
                    | (R::ActsForPerson, RiskClass::ActsForPerson)
                    | (R::Destroys, RiskClass::Destroys)
                    | (R::Unknown, RiskClass::Unknown)
            )
        }
        _ => false,
    }
}

#[test]
fn every_id_of_the_old_table_has_the_same_rule() {
    let rules = Rules::shipped();
    assert_eq!(rules.table().len(), provisional_table().len());
    for (id, old) in provisional_table() {
        assert!(same(*old, rules.rule_for(id)), "{id}");
    }
}

#[test]
fn spellings_around_the_table_have_the_same_rule() {
    let rules = Rules::shipped();
    for name in [
        "guard.x",
        "GUARD.stop",
        " guard.state",
        "Toolcall.Decide",
        "account.apiKey",
        "x.keyboard",
        "unknown.thing",
        "message.SEND",
        "account.t\u{043e}ken",
    ] {
        assert!(same(capability_rule(name), rules.rule_for(name)), "{name}");
    }
}
