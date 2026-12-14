# Agent Operating Rules — ESP32-Industrial-Project

## MANDATORY: Four-layer testing for portable logic

Any portable, hardware-independent logic written or modified in this
repository — parsers, validators, state machines, protocol framing, CRCs,
ring buffers, domain rules, calculations — MUST carry all four test layers
before the work is considered done:

1. **Ceedling/Unity** unit tests (`ceedling test:all`)
2. **Generic GCC** host tests — strict flags, no framework dependency
3. **Python physical mock** — device-level contract + failure injection
4. **Rust contract tests** — `cargo test`: executable specification in
   `no_std`, `forbid(unsafe_code)` Rust with exhaustive/property-based
   coverage (proptest)

Construction rules (non-negotiable):

- Test the real production sources, never inline copies. A copied
  implementation in a test file is documentation, not a test.
- Host shims provide platform types only (`millis`, `IPAddress`, register
  surfaces) — never firmware decisions.
- Time is test-controllable; lockout windows and watchdogs are deterministic.
- The Python mock is not HIL — board-present verification is additional.
- Suites must be mutation-sensitive: breaking one production line must
  fail tests.

Reference implementations inside this repo:

- `projects/advanced-embedded/tests/` — ceedling + gcc + python layout
- `esp32_ota_project/firmware/tests/` — full 3-layer harness for the OTA
  firmware incl. C++/ceedling configuration notes
- `drivers/tests/` — driver library ceedling + gcc + HIL stubs

Canonical standard (binding): `standards/four_layer_testing/README.md` in
the EmberCore-Solutions-PTY base repo, including the Rust reference crate.

Do not present logic as complete when any layer is missing — list the
missing layers explicitly instead.
