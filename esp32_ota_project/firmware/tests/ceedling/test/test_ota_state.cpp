/**
 * @file    test_ota_state.cpp
 * @brief   Ceedling/Unity tests for the ESP32 OTA firmware domain logic.
 * @project ESP32 Dual-Partition OTA System
 *
 * @details Exercises the REAL production ota_state.cpp compiled into the
 *          test executable — not copies. Platform types come from the
 *          host_compat shim. Mirrors the gcc contract suite through the
 *          embedded-oriented Unity runner so both harnesses pin the same
 *          production behaviour.
 */

#include "unity.h"
#include "src/domain/ota_state.h"
#include "src/domain/heartbeat_domain.h"

#include <cstring>

/** The test clock — Arduino.h shim reads this for millis(). */
unsigned long mock_millis_ms = 0;

void setUp(void) {
    otaStateReset();
    mock_millis_ms = 0;
    mock_millis_ms += (OTA_LOCKOUT_DURATION_S * 1000UL) + 1000UL;
    otaIsRateLimited(IPAddress(192, 168, 0, 99));
}

void tearDown(void) {}

// ============================================================================
// constantTimeCompare
// ============================================================================

void test_constant_time_compare_accepts_correct_token(void) {
    TEST_ASSERT_TRUE(constantTimeCompare(OTA_SECRET_TOKEN, OTA_SECRET_TOKEN));
}

void test_constant_time_compare_rejects_bypass_attempts(void) {
    TEST_ASSERT_FALSE(constantTimeCompare("WrongToken12345", OTA_SECRET_TOKEN));
    TEST_ASSERT_FALSE(constantTimeCompare("", OTA_SECRET_TOKEN));
    TEST_ASSERT_FALSE(constantTimeCompare("SecretFlash202", OTA_SECRET_TOKEN));
    TEST_ASSERT_FALSE(constantTimeCompare("SecretFlash2027", OTA_SECRET_TOKEN));
}

// ============================================================================
// Watchdog state machine
// ============================================================================

void test_watchdog_unlock_opens_full_window(void) {
    TEST_ASSERT_FALSE(otaStateIsActive());
    otaStateUnlock();
    TEST_ASSERT_TRUE(otaStateIsActive());
    TEST_ASSERT_EQUAL_UINT(OTA_TIMEOUT_SECONDS, otaStateRemainingSeconds());
}

void test_watchdog_tick_decrements_window(void) {
    otaStateUnlock();
    otaStateWatchdogTick();
    TEST_ASSERT_EQUAL_UINT(OTA_TIMEOUT_SECONDS - 1, otaStateRemainingSeconds());
    TEST_ASSERT_TRUE(otaStateIsActive());
}

void test_watchdog_full_countdown_locks_session(void) {
    otaStateUnlock();
    for (unsigned long i = 0; i < OTA_TIMEOUT_SECONDS; i++) {
        otaStateWatchdogTick();
    }
    TEST_ASSERT_EQUAL_UINT(0, otaStateRemainingSeconds());
    TEST_ASSERT_FALSE(otaStateIsActive());
}

void test_watchdog_tick_while_locked_is_noop(void) {
    otaStateWatchdogTick();
    TEST_ASSERT_FALSE(otaStateIsActive());
    TEST_ASSERT_EQUAL_UINT(0, otaStateRemainingSeconds());
}

// ============================================================================
// Rate limiting
// ============================================================================

void test_rate_limit_locks_at_threshold(void) {
    IPAddress client(192, 168, 0, 50);
    for (int i = 0; i < OTA_MAX_FAILED_ATTEMPTS - 1; i++) {
        otaRecordFailedAttempt(client);
    }
    TEST_ASSERT_FALSE(otaIsRateLimited(client));
    otaRecordFailedAttempt(client);
    TEST_ASSERT_TRUE(otaIsRateLimited(client));
}

void test_rate_limit_scopes_to_offending_ip(void) {
    IPAddress offender(192, 168, 0, 50);
    IPAddress innocent(192, 168, 0, 51);
    for (int i = 0; i < OTA_MAX_FAILED_ATTEMPTS; i++) {
        otaRecordFailedAttempt(offender);
    }
    TEST_ASSERT_TRUE(otaIsRateLimited(offender));
    TEST_ASSERT_FALSE(otaIsRateLimited(innocent));
}

void test_rate_limit_lockout_expires_with_time(void) {
    IPAddress client(192, 168, 0, 50);
    for (int i = 0; i < OTA_MAX_FAILED_ATTEMPTS; i++) {
        otaRecordFailedAttempt(client);
    }
    TEST_ASSERT_TRUE(otaIsRateLimited(client));
    mock_millis_ms += (OTA_LOCKOUT_DURATION_S + 1) * 1000UL;
    TEST_ASSERT_FALSE(otaIsRateLimited(client));
}

// ============================================================================
// byteToHex / heartbeat / magic byte
// ============================================================================

void test_byte_to_hex_formats(void) {
    TEST_ASSERT_EQUAL_STRING("E9", byteToHex(0xE9).c_str());
    TEST_ASSERT_EQUAL_STRING("00", byteToHex(0x00).c_str());
    TEST_ASSERT_EQUAL_STRING("0A", byteToHex(0x0A).c_str());
}

void test_heartbeat_interval_validation_boundaries(void) {
    TEST_ASSERT_TRUE(heartbeatValidateInterval(HB_MIN_INTERVAL_MS));
    TEST_ASSERT_TRUE(heartbeatValidateInterval(HB_MAX_INTERVAL_MS));
    TEST_ASSERT_FALSE(heartbeatValidateInterval(HB_MIN_INTERVAL_MS - 1));
    TEST_ASSERT_FALSE(heartbeatValidateInterval(HB_MAX_INTERVAL_MS + 1));
    TEST_ASSERT_FALSE(heartbeatValidateInterval(0));
}

void test_magic_byte_constant_is_esp32_image_magic(void) {
    TEST_ASSERT_EQUAL_UINT8(0xE9, ESP_MAGIC_BYTE);
}
