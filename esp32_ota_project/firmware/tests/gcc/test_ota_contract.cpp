/**
 * @file    test_ota_contract.cpp
 * @brief   Host unit tests for the ESP32 OTA firmware domain logic.
 * @project ESP32 Dual-Partition OTA System
 *
 * @details These tests compile and exercise the REAL production sources
 *          (src/domain/ota_state.cpp, src/domain/heartbeat_domain.h) —
 *          not copies. Platform types (millis, IPAddress, String) are
 *          provided by the host_compat shim; all logic under test is the
 *          exact code that ships in the firmware binary.
 *
 *          Coverage:
 *            - constantTimeCompare() correctness and bypass resistance
 *            - OTA watchdog unlock/countdown/lock state machine
 *            - Rate limiting: strike counting, lockout, expiry, IP scoping
 *            - byteToHex() formatting
 *            - heartbeatValidateInterval() boundaries
 *            - ESP magic byte constant
 */

#include <cassert>
#include <cstdio>
#include <cstring>

#include "src/domain/ota_state.h"
#include "src/domain/heartbeat_domain.h"

/** The test clock — Arduino.h shim reads this for millis(). */
unsigned long mock_millis_ms = 0;

static int failures = 0;

#define CHECK(cond)                                                        \
    do {                                                                   \
        if (!(cond)) {                                                     \
            std::printf("FAIL %s:%d: %s\n", __FILE__, __LINE__, #cond);    \
            failures++;                                                    \
        }                                                                  \
    } while (0)

// ============================================================================
// Test lifecycle helpers — reset ALL production state between scenarios
// ============================================================================

static void resetState() {
    otaStateReset();
    mock_millis_ms = 0;
    // Drain any rate-limit residue by advancing time past lockout expiry
    mock_millis_ms += (OTA_LOCKOUT_DURATION_S * 1000UL) + 1000UL;
    otaIsRateLimited(IPAddress(192, 168, 0, 99));  // triggers expiry cleanup
}

// ============================================================================
// constantTimeCompare
// ============================================================================

static void testConstantTimeCompare() {
    CHECK(constantTimeCompare(OTA_SECRET_TOKEN, OTA_SECRET_TOKEN));
    CHECK(!constantTimeCompare("WrongToken12345", OTA_SECRET_TOKEN));
    CHECK(!constantTimeCompare("", OTA_SECRET_TOKEN));
    // Shorter prefix must not validate — partial-match bypass resistance
    CHECK(!constantTimeCompare("SecretFlash202", OTA_SECRET_TOKEN));
    // Last character flipped
    CHECK(!constantTimeCompare("SecretFlash2027", OTA_SECRET_TOKEN));
}

// ============================================================================
// Watchdog state machine
// ============================================================================

static void testWatchdogUnlockWindow() {
    resetState();
    CHECK(!otaStateIsActive());
    otaStateUnlock();
    CHECK(otaStateIsActive());
    CHECK(otaStateRemainingSeconds() == OTA_TIMEOUT_SECONDS);

    // One tick decrements by one second
    otaStateWatchdogTick();
    CHECK(otaStateRemainingSeconds() == OTA_TIMEOUT_SECONDS - 1);
    CHECK(otaStateIsActive());
}

static void testWatchdogExpiresAndLocks() {
    resetState();
    otaStateUnlock();
    for (unsigned long i = 0; i < OTA_TIMEOUT_SECONDS; i++) {
        otaStateWatchdogTick();
    }
    CHECK(otaStateRemainingSeconds() == 0);
    CHECK(!otaStateIsActive());
}

static void testWatchdogInactiveIsNoOp() {
    resetState();
    // Ticking while locked must never corrupt state or reactivate
    otaStateWatchdogTick();
    CHECK(!otaStateIsActive());
    CHECK(otaStateRemainingSeconds() == 0);
}

static void testWatchdogResetMidWindow() {
    resetState();
    otaStateUnlock();
    otaStateWatchdogTick();
    otaStateReset();
    CHECK(!otaStateIsActive());
    CHECK(otaStateRemainingSeconds() == 0);
}

// ============================================================================
// Rate limiting
// ============================================================================

static void testRateLimitStrikesBelowThreshold() {
    resetState();
    IPAddress client(192, 168, 0, 50);
    for (int i = 0; i < OTA_MAX_FAILED_ATTEMPTS - 1; i++) {
        otaRecordFailedAttempt(client);
    }
    CHECK(!otaIsRateLimited(client));
}

static void testRateLimitLockoutAtThreshold() {
    resetState();
    IPAddress client(192, 168, 0, 50);
    for (int i = 0; i < OTA_MAX_FAILED_ATTEMPTS; i++) {
        otaRecordFailedAttempt(client);
    }
    CHECK(otaIsRateLimited(client));
}

static void testRateLimitScopesToOffendingIpOnly() {
    resetState();
    IPAddress offender(192, 168, 0, 50);
    IPAddress innocent(192, 168, 0, 51);
    for (int i = 0; i < OTA_MAX_FAILED_ATTEMPTS; i++) {
        otaRecordFailedAttempt(offender);
    }
    CHECK(otaIsRateLimited(offender));
    CHECK(!otaIsRateLimited(innocent));
}

static void testRateLimitLockoutExpires() {
    resetState();
    IPAddress client(192, 168, 0, 50);
    for (int i = 0; i < OTA_MAX_FAILED_ATTEMPTS; i++) {
        otaRecordFailedAttempt(client);
    }
    CHECK(otaIsRateLimited(client));

    // Still locked one second before expiry
    mock_millis_ms += (OTA_LOCKOUT_DURATION_S - 1) * 1000UL;
    CHECK(otaIsRateLimited(client));

    // Past the lockout window — must clear
    mock_millis_ms += 2000UL;
    CHECK(!otaIsRateLimited(client));
}

static void testRateLimitCounterResetsOnIpChange() {
    resetState();
    IPAddress first(192, 168, 0, 50);
    IPAddress second(192, 168, 0, 51);
    // Two strikes from one IP, then a strike from another — the counter
    // follows the new IP, so neither reaches the lockout threshold
    otaRecordFailedAttempt(first);
    otaRecordFailedAttempt(first);
    otaRecordFailedAttempt(second);
    CHECK(!otaIsRateLimited(first));
    CHECK(!otaIsRateLimited(second));
}

// ============================================================================
// byteToHex
// ============================================================================

static void testByteToHex() {
    CHECK(std::strcmp(byteToHex(0xE9).c_str(), "E9") == 0);
    CHECK(std::strcmp(byteToHex(0x00).c_str(), "00") == 0);
    CHECK(std::strcmp(byteToHex(0xFF).c_str(), "FF") == 0);
    CHECK(std::strcmp(byteToHex(0x0A).c_str(), "0A") == 0);
}

// ============================================================================
// Heartbeat validation (real inline domain header)
// ============================================================================

static void testHeartbeatValidation() {
    CHECK(heartbeatValidateInterval(HB_MIN_INTERVAL_MS));
    CHECK(heartbeatValidateInterval(HB_MAX_INTERVAL_MS));
    CHECK(heartbeatValidateInterval(HEARTBEAT_INTERVAL_MS));
    CHECK(!heartbeatValidateInterval(HB_MIN_INTERVAL_MS - 1));
    CHECK(!heartbeatValidateInterval(HB_MAX_INTERVAL_MS + 1));
    CHECK(!heartbeatValidateInterval(0));
}

// ============================================================================
// Binary validation constant
// ============================================================================

static void testMagicByteConstant() {
    CHECK(ESP_MAGIC_BYTE == 0xE9);
}

// ============================================================================
// Runner
// ============================================================================

int main() {
    testConstantTimeCompare();
    testWatchdogUnlockWindow();
    testWatchdogExpiresAndLocks();
    testWatchdogInactiveIsNoOp();
    testWatchdogResetMidWindow();
    testRateLimitStrikesBelowThreshold();
    testRateLimitLockoutAtThreshold();
    testRateLimitScopesToOffendingIpOnly();
    testRateLimitLockoutExpires();
    testRateLimitCounterResetsOnIpChange();
    testByteToHex();
    testHeartbeatValidation();
    testMagicByteConstant();

    if (failures == 0) {
        std::printf("PASS: all OTA contract checks\n");
        return 0;
    }
    std::printf("FAIL: %d check(s) failed\n", failures);
    return 1;
}
