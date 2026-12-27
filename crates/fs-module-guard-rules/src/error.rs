//! Why a rules file was refused.
//!
//! Pattern: Value Object (a closed set of reasons; every one is a refusal of the whole file).

/// A refused rules file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RulesError {
    /// The text is not the typed form (a syntax error, an unknown key, a missing key, an unknown class).
    Shape(String),
    /// The first key `format` is missing or names another format.
    Format,
    /// A capability id is listed twice.
    Duplicate(String),
    /// A capability id or a secret word is empty.
    Empty,
}

impl std::fmt::Display for RulesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Shape(why) => write!(f, "the rules file has the wrong shape: {why}"),
            Self::Format => write!(
                f,
                "the rules file does not start with format = \"fs-guard-rules/1\""
            ),
            Self::Duplicate(id) => write!(f, "the capability {id} is listed twice"),
            Self::Empty => write!(f, "an empty capability id or secret word"),
        }
    }
}

impl std::error::Error for RulesError {}
