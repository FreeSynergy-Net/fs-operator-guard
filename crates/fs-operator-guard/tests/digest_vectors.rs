//! The bytes a device signs are pinned: fixed vectors of the arguments digest.
//!
//! Pattern: Table of rows - every vector is the SHA-256 of the length-prefixed fields (context, caller, conversation, tool, input), computed
//! independently of the code under test; a change of the digest changes these rows first.

use fs_operator_guard::{Arguments, arguments_digest};
use std::fmt::Write as _;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

#[test]
fn the_digest_of_a_call_without_conversation_and_input_is_fixed() {
    let digest = arguments_digest("advisor", None, "message.open", &Arguments::none());
    assert_eq!(
        hex(&digest),
        "aad0494598e778def14e79a87de6f1bd641cd3b640ca50d00bcc0aa75420f289"
    );
}

#[test]
fn the_digest_of_a_call_in_a_conversation_is_fixed_and_differs() {
    let digest = arguments_digest("advisor", Some("c-1"), "message.open", &Arguments::none());
    assert_eq!(
        hex(&digest),
        "fca75898f2a83a9a6f7e5fd0bcfc781eb1c51bca9b6b24d51909062497a8ed1d"
    );
}
