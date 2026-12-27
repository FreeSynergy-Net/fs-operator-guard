//! The typed form of the rules file and the rule of one capability.
//!
//! Pattern: Registry (capability id to rule) read from data; Value Object for the parsed file. The reader is typed: unknown keys are
//! refused (`deny_unknown_fields`), no flatten and no untagged, a repeated id is refused by an explicit check, the key `format` is first.

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::{RulesError, is_secret_name};

/// The format word the file must carry.
const FORMAT: &str = "fs-guard-rules/1";

/// The risk of what a capability does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RiskClass {
    /// Only reads.
    ReadsOnly,
    /// Changes something the person can change back.
    Changes,
    /// Acts in the person's name towards others.
    ActsForPerson,
    /// Loses something.
    Destroys,
    /// Not known: asks every time, offers no release.
    Unknown,
}

/// What the table says about a capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapabilityRule {
    /// Goes through release and brake with this risk.
    Risk(RiskClass),
    /// Only a person may do this; refused for every AI without asking anyone.
    NeverForAi,
}

/// The word of a rule in the file (one flat word, so the file stays plain).
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Word {
    ReadsOnly,
    Changes,
    ActsForPerson,
    Destroys,
    Unknown,
    NeverForAi,
}

impl Word {
    fn rule(self) -> CapabilityRule {
        match self {
            Self::ReadsOnly => CapabilityRule::Risk(RiskClass::ReadsOnly),
            Self::Changes => CapabilityRule::Risk(RiskClass::Changes),
            Self::ActsForPerson => CapabilityRule::Risk(RiskClass::ActsForPerson),
            Self::Destroys => CapabilityRule::Risk(RiskClass::Destroys),
            Self::Unknown => CapabilityRule::Risk(RiskClass::Unknown),
            Self::NeverForAi => CapabilityRule::NeverForAi,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: String,
    rule: Word,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    format: String,
    secret_words: Vec<String>,
    releasable: Vec<RiskClass>,
    never_for_ai_names: Vec<String>,
    never_for_ai_prefixes: Vec<String>,
    capability: Vec<Entry>,
}

/// Whether a name is held by the never-for-AI names or prefixes (trimmed, lower case).
fn held(names: &[String], prefixes: &[String], name: &str) -> bool {
    let plain = name.trim().to_ascii_lowercase();
    names.contains(&plain) || prefixes.iter().any(|p| plain.starts_with(p.as_str()))
}

/// The rules of the guard, read once from data.
#[derive(Debug, Clone)]
pub struct Rules {
    secret_words: Vec<String>,
    releasable: Vec<RiskClass>,
    never_names: Vec<String>,
    never_prefixes: Vec<String>,
    table: Vec<(String, CapabilityRule)>,
}

impl Rules {
    /// Reads the rules from the text of a file; any flaw refuses the whole file.
    ///
    /// # Errors
    /// [`RulesError`] names the flaw: the format key, the shape, an empty word, a repeated capability.
    pub fn parse(text: &str) -> Result<Self, RulesError> {
        // The format key must come first in the text, so a reader never guesses the shape from later keys.
        let first = text
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with('#'));
        if first.is_none_or(|l| !l.starts_with("format")) {
            return Err(RulesError::Format);
        }
        let file: File =
            toml::from_str(text).map_err(|e| RulesError::Shape(e.message().to_owned()))?;
        if file.format != FORMAT {
            return Err(RulesError::Format);
        }
        if file
            .secret_words
            .iter()
            .chain(&file.never_for_ai_names)
            .chain(&file.never_for_ai_prefixes)
            .any(String::is_empty)
        {
            return Err(RulesError::Empty);
        }
        // The floor in code: a class that loses, acts for the person or is unknown can never be released, whatever a data line says.
        if file
            .releasable
            .iter()
            .any(|c| !matches!(c, RiskClass::ReadsOnly | RiskClass::Changes))
        {
            return Err(RulesError::Floor);
        }
        let mut seen = BTreeSet::new();
        let mut table = Vec::with_capacity(file.capability.len());
        for entry in file.capability {
            if entry.id.is_empty() {
                return Err(RulesError::Empty);
            }
            if !seen.insert(entry.id.clone()) {
                return Err(RulesError::Duplicate(entry.id));
            }
            let rule = entry.rule.rule();
            // Refuse wins: a table line may not give another rule to a name the never-for-AI names or prefixes hold.
            if rule != CapabilityRule::NeverForAi
                && held(
                    &file.never_for_ai_names,
                    &file.never_for_ai_prefixes,
                    &entry.id,
                )
            {
                return Err(RulesError::Loosened(entry.id));
            }
            table.push((entry.id, rule));
        }
        Ok(Self {
            secret_words: file.secret_words,
            releasable: file.releasable,
            never_names: file.never_for_ai_names,
            never_prefixes: file.never_for_ai_prefixes,
            table,
        })
    }

    /// The shipped rules.
    ///
    /// # Panics
    /// Never for a released file: a row reads the shipped text.
    #[must_use]
    pub fn shipped() -> Self {
        Self::parse(crate::SHIPPED).expect("the shipped rules file is valid (a row reads it)")
    }

    /// Whether a person may release this class at all.
    #[must_use]
    pub fn can_be_released(&self, risk: RiskClass) -> bool {
        self.releasable.contains(&risk)
    }

    /// Whether the name is one of a secret.
    #[must_use]
    pub fn is_secret(&self, name: &str) -> bool {
        is_secret_name(name, &self.secret_words)
    }

    /// The rule for a capability id: a secret name and a guard name first (no entry can make them plain), then the exact table entry,
    /// and what is in no entry is `unknown`.
    #[must_use]
    pub fn rule_for(&self, capability: &str) -> CapabilityRule {
        if self.is_secret(capability) {
            return CapabilityRule::NeverForAi;
        }
        if let Some((_, rule)) = self.table.iter().find(|(id, _)| id == capability) {
            return *rule;
        }
        let plain = capability.trim().to_ascii_lowercase();
        if self.never_names.contains(&plain)
            || self
                .never_prefixes
                .iter()
                .any(|p| plain.starts_with(p.as_str()))
        {
            return CapabilityRule::NeverForAi;
        }
        CapabilityRule::Risk(RiskClass::Unknown)
    }

    /// The table, in file order.
    #[must_use]
    pub fn table(&self) -> &[(String, CapabilityRule)] {
        &self.table
    }
}
