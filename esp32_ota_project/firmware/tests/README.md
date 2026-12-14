# ESP32 OTA firmware test suites

This firmware owns three complementary test layers for its portable domain
logic: OTA session state machine, constant-time token comparison, rate
limiting, heartbeat validation, and the device-level update contract.

**Every layer exercises the real production sources** (`src/domain/ota_state.cpp`,
`src/domain/heartbeat_domain.h`) — never inline copies. Platform types
(`millis`, `IPAddress`, `String`) come from the `host_compat/` shim, which
provides only the Arduino API surface, no firmware logic. `millis()` reads a
test-controllable clock so time-dependent behaviour (lockout windows,
watchdog countdown) is pinned deterministically.

| Suite | Command | Purpose |
|---|---|---|
| Ceedling / Unity | `make test-ceedling` | Unit tests with the embedded-oriented Ceedling runner |
| Generic GCC | `make test-gcc` | Standalone host tests without Unity/Ceedling runtime dependencies |
| Python device mock | `make test-python` | End-to-end session contract, A/B slot switching, failure injection without a board |

Run all layers with `make test` from this directory.

## What each layer pins

- **gcc + Ceedling** (unit level, same production objects): token comparison
  bypass resistance, watchdog unlock/countdown/lock transitions, rate-limit
  strike counting, lockout expiry, per-IP scoping, byte formatting,
  heartbeat interval boundaries, magic-byte constant.
- **python** (device level): unlock → push → reboot protocol flow, magic-byte
  rejection before any flash write, mid-upload abort leaving no bootable
  image, A/B slot alternation across updates, boot fallback when the
  selected slot is corrupt, session lockout after success or failure.

The Python mock is not a replacement for HIL. It verifies the host-visible
contract only; real flash timing, power loss mid-write, interrupt behaviour,
and silicon boot fallback still require target tests on hardware.

## Ceedling/C++ notes

The domain logic is C++, so `ceedling/project.yml` sets `:extension: :source: .cpp`
and uses `g++` for compile and link. Do not add a `:test_fixture:` override —
the fixture tool *runs* the test executable; overriding its `:executable:` makes
Ceedling invoke that binary against the test executable instead of executing it.
