//! The rules of the guard as data and pure functions (plan step 3: PLAN-guard-on-core-door.md).
//!
//! * [`Rules`] - the typed form of `data/rules.toml` (format key first, unknown keys refused, a repeated capability refused).
//! * [`Rules::rule_for`] - the rule of a capability: a secret name and a guard name are for a person only, whatever the table says.
//! * [`is_secret_name`] - the UTS #39 rule on names that hand out a secret.
//!
//! No repository, no clock, no store: the door's guards and the module's state call these functions, they hold nothing.
//!
//! Pattern: Specification (pure predicates over a name or a class) + Registry (capability to rule, read from data).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod error;
mod rules;
mod secret;

pub use error::RulesError;
pub use rules::{CapabilityRule, RiskClass, Rules};
use secret::is_secret_name;

/// The shipped rules file.
pub const SHIPPED: &str = include_str!("../data/rules.toml");
