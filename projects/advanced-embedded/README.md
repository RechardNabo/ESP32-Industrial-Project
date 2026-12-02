# ESP32 Advanced Embedded / Avionics Track

Central shared workspace: [SoC-Linux-Systems/projects/avionics-platform](../../../SoC-Linux-Systems/projects/avionics-platform)

**Target role:** Logic-level ARINC 429 emulator and dual-core interference measurement target.

This directory is the target-specific entry point for the advanced-embedded /
avionics-platform labs. It is intentionally separate from the generic sensor
sensor/integration project set elsewhere in this repo.

## Boundary

Keep portable protocol, PAL and requirements-based logic in the central
`SoC-Linux-Systems/projects/avionics-platform` workspace. Put only target
startup, peripheral binding, pin/clock configuration, timing measurement and
hardware-specific evidence here. Do not copy the portable core into this repo
unless a deliberate shared-library import mechanism is introduced.

## Initial target work

- [ ] Use the RMT peripheral to generate logic-level ARINC 429-style bit sequences.
- [ ] Decode generated sequences and compare them with the central codec test vectors.
- [ ] Add controlled bad-parity, timing and gap-error injection.
- [ ] Measure timing jitter on one core while deliberately loading the other core.
- [ ] Keep all output explicitly labelled as logic-level emulation, not electrical ARINC 429 signalling.

## Evidence expected

RMT capture/transmit configuration, logic-analyzer captures, bit-exact test logs, and jitter plots.

## Done when

- the target binding builds without hiding warnings;
- the central host tests still pass;
- target behaviour is captured in a repeatable test or measurement log;
- limitations and electrical assumptions are written down.

## Test suites

This project includes its own Ceedling/Unity, standalone GCC, and Python
hardware-mock tests for RMT cell timing validation. Run all three from this directory:

```sh
make test
```

Use `make test-ceedling`, `make test-gcc`, or `make test-python` to run one
layer. The hardware mock does not replace on-board HIL checks. See
[`tests/README.md`](tests/README.md) for scope and boundaries.
