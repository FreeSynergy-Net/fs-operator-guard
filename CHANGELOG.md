# Changelog

Version = tag.

## Unreleased

- Rename (breaking, never released): crate `fs-guard` becomes `fs-operators-guard-actors`, the trait `Gate` becomes `CallCheck`; no logic changed. Written with the help of Claude (Anthropic).
- Clock (audit A3): the guard's own `Clock` and `SystemClock` are removed (never released); the engine and the `ConsentBook` take the shared `fs_kernel_types::Clock` (`now() -> Utc`, millisecond since the epoch). Tests use their own steppable clock over that trait. Written with the help of Claude (Anthropic).
- Repository initialised.
- First slice (not released): the legacy fs-messages-guard moved in as crate `fs-guard` (now `fs-operators-guard-actors`) with its 284 tests, on the old pins.
