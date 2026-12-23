# Changelog

Version = tag.

## Unreleased

- Changed (breaking; AI-written, Claude Sonnet 5.5, c4; MSRV order of C10, 23.12.): `rust-version` is 1.95 (the 0.8.6 kernel crates require it; the workspace declared 1.89 and could not have built on it).
- Clock (audit A3): the guard's own `Clock` and `SystemClock` are removed (never released); the engine and the `ConsentBook` take the shared `fs_kernel_types::Clock` (`now() -> Utc`, millisecond since the epoch). Tests use their own steppable clock over that trait. Written with the help of Claude (Anthropic).
- Repository initialised.
- First slice (not released): the legacy fs-messages-guard moved in as crate `fs-guard` with its 284 tests, on the old pins.
