# Changelog

Version = tag.

## Unreleased

- The registry of our crates is read from the sparse index of the Repository: the address in `.cargo/config.toml` and the source lines of `Cargo.lock` are switched with the tool (`fs-ci pin-deps --registry`); no package or version changes. (AI-assisted by Claude Sonnet 5.5)
- Rename (breaking, never released): crate `fs-guard` becomes `fs-operator-guard`, the trait `Gate` becomes `CallCheck`; no logic changed. Written with the help of Claude (Anthropic).
- Clock (audit A3): the guard's own `Clock` and `SystemClock` are removed (never released); the engine and the `ConsentBook` take the shared `fs_kernel_types::Clock` (`now() -> Utc`, millisecond since the epoch). Tests use their own steppable clock over that trait. Written with the help of Claude (Anthropic).
- Repository initialised.
- First slice (not released): the legacy fs-messages-guard moved in as crate `fs-guard` (now `fs-operator-guard`) with its 284 tests, on the old pins.
