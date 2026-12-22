//! The declaration of the guard: one command for each word the guard serves, no more.
//!
//! Pattern: Factory (`GuardMethod::ALL` + `served_word`, the one list of what the guard serves, becomes the facts of the contract). Every served word is signed by a
//! device of the owner, so every command is for people only; only the AS2 activity word is data here.

use fs_kernel_guard::{GuardMethod, ServedWord};
use fs_kernel_interfaces::module::{CommandFacts, Declaration};
use fs_kernel_types::{CheckedName, CommandKey, KindName};

/// The activity words, by wire word of the action.
const VERBS: &str = include_str!("../data/verbs.toml");

/// The kind of object the guard's commands are for.
const KIND: &str = "Guard";

/// Why no declaration could be made: a fact is missing or not a word of the contract. Never a guess, never a default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unspecified(pub String);

impl std::fmt::Display for Unspecified {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the guard declaration is not complete: {}", self.0)
    }
}

impl std::error::Error for Unspecified {}

/// The declaration of the guard, from the words it serves and the activity words.
///
/// # Errors
/// A served word has no activity word, or a word is not one of the contract: the module does not build (fail closed).
pub fn declaration() -> Result<Declaration, Unspecified> {
    declaration_from(VERBS)
}

/// [`declaration`] over the activity words `verbs` (a TOML table by wire word): the seam of the tests, where a word is taken away.
///
/// # Errors
/// As [`declaration`].
pub fn declaration_from(verbs: &str) -> Result<Declaration, Unspecified> {
    let verbs: toml::Table = verbs
        .parse()
        .map_err(|e: toml::de::Error| Unspecified(e.message().to_owned()))?;
    let served: Vec<&'static str> = GuardMethod::ALL
        .into_iter()
        .filter_map(GuardMethod::served_word)
        .map(ServedWord::as_str)
        .collect();
    // The equality holds both ways: a word that is no served word is a line that declares nothing and hides a typo.
    if let Some(stray) = verbs.keys().find(|word| !served.contains(&word.as_str())) {
        return Err(Unspecified(format!(
            "`{stray}` is no word the guard serves"
        )));
    }
    let kind = KindName::parse(KIND).map_err(|e| Unspecified(e.to_string()))?;
    let mut commands = Vec::new();
    for word in served {
        let activity = verbs
            .get(word)
            .and_then(toml::Value::as_str)
            .ok_or_else(|| Unspecified(format!("no activity for the served word `{word}`")))?;
        let key = CommandKey::parse(&format!("guard.{word}"))
            .map_err(|e| Unspecified(format!("`guard.{word}`: {e}")))?;
        // Signed by a device of the owner: a person's work, for people only.
        commands.push(CommandFacts::new(key, kind.clone(), activity).for_people_only());
    }
    Declaration::of(commands).map_err(|r| Unspecified(r.detail().to_owned()))
}
