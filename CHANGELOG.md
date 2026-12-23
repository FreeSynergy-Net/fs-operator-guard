# Changelog

Version = tag.

## Unreleased

- Method words (AI-written, Claude Sonnet 5.5, c4): `fs_guard::Method` is deleted (breaking, never released: no alias); the nine words of the signed protocol are `fs_kernel_guard::GuardMethod` (`ALL`, `as_str` = the exact signed word, `parse`, `served_word`). The bytes a device signs are unchanged; every verifier match is exhaustive (the enum is closed). Needs the tag of `fs-kernel-guard` that carries `GuardMethod`.
- G1 (advisors 1 + 2, 23.12.): new crate `fs-module-guard-read`, the read side of the module contract (`ModuleRead`, no `ModuleCore`). `declared()` is made from `GuardMethod::served_word`: the six commands `guard.invite`, `release`, `revoke`, `stop`, `reopen`, `uninvite`, each for people only (`decide` is the messenger's action, `addDevice` and `removeDevice` are local enrolment: not declared); the AS2 activity words are data (`data/verbs.toml`, a missing or stray word refuses the module). `page`, `blob` and `changes` refuse with the code `guard-shows-nothing`, the feed never emits, the rules deny every command and hide every field. Rows: every served word declared and nothing else, the declaration itself refuses a bot and a run, a refusal row for each read, a dependency-tree row that the crate names nothing that holds the guard's state (mutant checked: adding `fs-guard` turns it red).
- Changed (breaking; AI-written, Claude Sonnet 5.5, c4; MSRV order of C10, 23.12.): `rust-version` is 1.95 (the 0.8.6 kernel crates require it; the workspace declared 1.89 and could not have built on it).
- Clock (audit A3): the guard's own `Clock` and `SystemClock` are removed (never released); the engine and the `ConsentBook` take the shared `fs_kernel_types::Clock` (`now() -> Utc`, millisecond since the epoch). Tests use their own steppable clock over that trait. Written with the help of Claude (Anthropic).
- Repository initialised.
- First slice (not released): the legacy fs-messages-guard moved in as crate `fs-guard` with its 284 tests, on the old pins.
