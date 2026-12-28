//! The reader of the rules file: what it refuses, and what the shipped file says.

use fs_operator_guard_rules::{CapabilityRule, RiskClass, Rules, RulesError};

fn with(extra_top: &str, extra_entry: &str) -> String {
    format!(
        "format = \"fs-guard-rules/1\"\n{extra_top}\nsecret_words = [\"key\"]\nreleasable = [\"readsOnly\"]\nnever_for_ai_names = []\nnever_for_ai_prefixes = [\"guard.\"]\n[[capability]]\nid = \"a.read\"\nrule = \"readsOnly\"\n{extra_entry}"
    )
}

#[test]
fn the_shipped_file_is_valid() {
    let rules = Rules::shipped();
    assert_eq!(rules.table().len(), 51);
}

#[test]
fn a_valid_small_file_reads() {
    let rules = Rules::parse(&with("", "")).unwrap();
    assert_eq!(
        rules.rule_for("a.read"),
        CapabilityRule::Risk(RiskClass::ReadsOnly)
    );
}

#[test]
fn the_format_key_must_come_first() {
    let text = "secret_words = []\nformat = \"fs-guard-rules/1\"\n";
    assert_eq!(Rules::parse(text).unwrap_err(), RulesError::Format);
}

#[test]
fn another_format_is_refused() {
    let text = with("", "").replace("fs-guard-rules/1", "fs-guard-rules/2");
    assert_eq!(Rules::parse(&text).unwrap_err(), RulesError::Format);
}

#[test]
fn an_unknown_key_is_refused() {
    assert!(matches!(
        Rules::parse(&with("extra = 1", "")).unwrap_err(),
        RulesError::Shape(_)
    ));
}

#[test]
fn an_unknown_class_is_refused() {
    let text = with("", "[[capability]]\nid = \"b\"\nrule = \"harmless\"\n");
    assert!(matches!(
        Rules::parse(&text).unwrap_err(),
        RulesError::Shape(_)
    ));
}

#[test]
fn a_repeated_capability_is_refused() {
    let text = with("", "[[capability]]\nid = \"a.read\"\nrule = \"destroys\"\n");
    assert_eq!(
        Rules::parse(&text).unwrap_err(),
        RulesError::Duplicate("a.read".into())
    );
}

#[test]
fn an_empty_word_is_refused() {
    let text = with("", "").replace("[\"key\"]", "[\"\"]");
    assert_eq!(Rules::parse(&text).unwrap_err(), RulesError::Empty);
}

#[test]
fn only_reads_and_changes_can_be_released_in_the_shipped_file() {
    let rules = Rules::shipped();
    assert!(
        rules.can_be_released(RiskClass::ReadsOnly) && rules.can_be_released(RiskClass::Changes)
    );
    for class in [
        RiskClass::ActsForPerson,
        RiskClass::Destroys,
        RiskClass::Unknown,
    ] {
        assert!(!rules.can_be_released(class), "{class:?}");
    }
}

#[test]
fn a_secret_name_is_never_plain_whatever_the_table_says() {
    let text = with(
        "",
        "[[capability]]\nid = \"vault.key\"\nrule = \"readsOnly\"\n",
    );
    assert_eq!(
        Rules::parse(&text).unwrap().rule_for("vault.key"),
        CapabilityRule::NeverForAi
    );
}

#[test]
fn a_guard_name_in_any_spelling_is_for_a_person_only() {
    let rules = Rules::shipped();
    for name in [
        "guard.new",
        " GUARD.x",
        "toolcall.decide",
        "Messenger.Guard",
    ] {
        assert_eq!(rules.rule_for(name), CapabilityRule::NeverForAi, "{name}");
    }
    assert_eq!(
        rules.rule_for("nobody.knows"),
        CapabilityRule::Risk(RiskClass::Unknown)
    );
}

#[test]
fn look_alike_secret_spellings_are_refused() {
    let rules = Rules::shipped();
    for name in [
        "account.t\u{043e}ken",
        "account.\u{ff54}oken",
        "wallet.P\u{0130}N",
        "account.to\u{0301}ken",
        "vault.pa\u{0455}sword",
    ] {
        assert!(rules.is_secret(name), "{name}");
    }
    for name in ["message.send", "conversation.list", "draft.list"] {
        assert!(!rules.is_secret(name), "{name}");
    }
}

#[test]
fn a_table_line_cannot_loosen_a_guard_name() {
    let text = with(
        "",
        "[[capability]]\nid = \"guard.stop\"\nrule = \"readsOnly\"\n",
    );
    assert_eq!(
        Rules::parse(&text).unwrap_err(),
        RulesError::Loosened("guard.stop".into())
    );
    // The same line with the person-only rule is fine.
    let ok = with(
        "",
        "[[capability]]\nid = \"guard.stop\"\nrule = \"neverForAi\"\n",
    );
    assert_eq!(
        Rules::parse(&ok).unwrap().rule_for("guard.stop"),
        CapabilityRule::NeverForAi
    );
}

#[test]
fn the_never_names_are_read_before_the_table_at_the_call() {
    let rules = Rules::parse(&with("", "")).unwrap();
    assert_eq!(
        rules.rule_for(" GUARD.anything"),
        CapabilityRule::NeverForAi
    );
}

#[test]
fn a_class_that_can_never_be_released_is_refused_in_releasable() {
    for class in ["unknown", "destroys", "actsForPerson"] {
        let text = with("", "").replace(
            "releasable = [\"readsOnly\"]",
            &format!("releasable = [\"readsOnly\", \"{class}\"]"),
        );
        assert_eq!(
            Rules::parse(&text).unwrap_err(),
            RulesError::Floor,
            "{class}"
        );
    }
}
