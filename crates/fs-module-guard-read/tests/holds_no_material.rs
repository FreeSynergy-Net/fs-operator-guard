//! The module can hold no material: `cargo tree` of this crate names none of the crates that holds the guard's state or opens a store (the
//! contract and the data of the declaration are all it needs). The positive control keeps the check from passing by looking at nothing.
//!
//! Pattern: Gate test (the dependency tree is read by the same cargo that runs the tests).

use std::process::Command;

fn tree() -> String {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "tree",
            "-p",
            "fs-module-guard-read",
            "--offline",
            "-e",
            "normal,build",
            "--prefix",
            "none",
        ])
        .output()
        .expect("cargo runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("utf-8")
}

#[test]
fn the_tree_names_no_crate_that_can_hold_material() {
    let tree = tree();
    let names: Vec<&str> = tree
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    assert!(
        names.contains(&"fs-kernel-interfaces"),
        "the control: the contract is in the tree"
    );
    for banned in [
        "fs-guard",
        "fs-objects",
        "turso",
        "fs-module-message-contract",
    ] {
        assert!(
            !names.contains(&banned),
            "`{banned}` is in the tree of fs-module-guard-read"
        );
    }
}
