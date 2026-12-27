//! Names that hand out a secret: a rule, not a list.
//!
//! Pattern: Specification: a pure predicate over a name, with no state and no side effect. The rule, word for word: normalise the name
//! (NFKD, lower case, combining marks dropped, the skeleton of confusable characters, lower case again), split it at every character
//! that is not a letter or a digit, and the name is secret if any part CONTAINS a secret word. Containing is deliberate (`apikey`,
//! `credentials`); the price is false alarms (`keyboard`), by design: in doubt, shut.

/// The name as the rule compares it.
fn normalised(name: &str) -> String {
    use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
    use unicode_security::confusable_detection::skeleton;
    let folded: String = name
        .nfkd()
        .flat_map(char::to_lowercase)
        .filter(|c| !is_combining_mark(*c))
        .collect();
    skeleton(&folded).flat_map(char::to_lowercase).collect()
}

/// Whether `name` is the name of a secret, by the given words (folded the same way, since the skeleton changes letters).
#[must_use]
pub fn is_secret_name(name: &str, words: &[String]) -> bool {
    let folded: Vec<String> = words.iter().map(|word| normalised(word)).collect();
    normalised(name)
        .split(|c: char| !c.is_alphanumeric())
        .any(|part| folded.iter().any(|word| part.contains(word.as_str())))
}
