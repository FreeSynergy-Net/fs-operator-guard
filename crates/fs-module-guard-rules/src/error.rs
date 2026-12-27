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
    /// `releasable` holds a class that can never be released (unknown, destroys, acts for the person).
    Floor,
    /// A table line gives a rule other than never-for-AI to a name the never-for-AI names or prefixes hold.
    Loosened(String),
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
            Self::Floor => write!(f, "releasable holds a class that can never be released"),
            Self::Loosened(id) => write!(
                f,
                "the capability {id} is held as never-for-AI and the table loosens it"
            ),
        }
    }
}

impl std::error::Error for RulesError {}
