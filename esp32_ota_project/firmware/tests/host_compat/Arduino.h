/**
 * @file Arduino.h
 * @brief Minimal host-side stand-in for the Arduino core header.
 *
 * Platform shim only — see WString.h for the shim contract.
 *
 * millis() is test-controllable: it reads the global mock_millis_ms,
 * which every test executable defines exactly once. Tests advance it
 * to exercise time-dependent production logic (rate-limit lockout
 * windows, watchdog countdowns) deterministically.
 */

#ifndef HOSTCOMPAT_ARDUINO_H
#define HOSTCOMPAT_ARDUINO_H

#include <cstdint>
#include <cstddef>
#include <cstdio>
#include <cstring>

#include "WString.h"
#include "IPAddress.h"

/** Tests define this exactly once per executable. */
extern unsigned long mock_millis_ms;

/** Arduino-compatible uptime in milliseconds — reads the test clock. */
inline unsigned long millis() {
    return mock_millis_ms;
}

#endif // HOSTCOMPAT_ARDUINO_H
