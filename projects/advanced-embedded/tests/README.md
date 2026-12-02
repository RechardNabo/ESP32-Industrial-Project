# ESP32 test suites

This target project owns three complementary test layers for its first portable
contract module: ESP32 RMT timing-cell acceptance logic; this does not define ARINC electrical or bit timing.

| Suite | Command | Purpose |
|---|---|---|
| Ceedling / Unity | `make test-ceedling` | Unit tests with the embedded-oriented Ceedling runner |
| Generic GCC | `make test-gcc` | Standalone host tests without Unity/Ceedling runtime dependencies |
| Python hardware mock | `make test-python` | Model peripheral/bus interactions and failure injection without a board |

Run all layers with `make test` from this directory. The Python fake is not a
replacement for HIL. It verifies the host-visible contract only; real pin timing,
interrupt latency, bus voltage and silicon behaviour still require target tests.
