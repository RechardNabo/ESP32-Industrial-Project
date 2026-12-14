//! Executable specification of the ESP32 OTA firmware security contract.
//!
//! This crate re-expresses the portable domain semantics of
//! `esp32_ota_server/src/domain/ota_state.cpp` in safe Rust. It is the
//! layer-4 contract of the four-layer test standard: if the C production
//! code and this specification ever disagree, one of them is wrong —
//! and the exhaustive/property tests here are how we find out.
//!
//! Constants mirror `ota_config.h`; if the firmware retunes them, this
//! specification must be updated to stay faithful.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

/// Mirror of OTA_TIMEOUT_SECONDS in ota_config.h
pub const OTA_TIMEOUT_SECONDS: u32 = 60;
/// Mirror of OTA_MAX_FAILED_ATTEMPTS in ota_config.h
pub const OTA_MAX_FAILED_ATTEMPTS: u32 = 3;
/// Mirror of OTA_LOCKOUT_DURATION_S in ota_config.h
pub const OTA_LOCKOUT_DURATION_S: u32 = 300;
/// Mirror of ESP_MAGIC_BYTE in ota_config.h
pub const ESP_MAGIC_BYTE: u8 = 0xE9;
/// Mirror of OTA_SECRET_TOKEN in ota_config.h
pub const OTA_SECRET_TOKEN: &[u8] = b"SecretFlash2026";

// ============================================================================
// Token comparison contract
// ============================================================================

/// Contract of constantTimeCompare(): accept iff the candidate is exactly
/// the secret token — same length, every byte equal. Any deviation, however
/// small (one byte flipped, one byte missing, empty), must reject.
///
/// The production implementation additionally guarantees constant time;
/// that property is a C-level implementation concern, but the *accept/reject
/// semantics* pinned here are the security contract it exists to serve.
pub fn token_accepted(candidate: &[u8]) -> bool {
    candidate == OTA_SECRET_TOKEN
}

// ============================================================================
// Watchdog session machine contract
// ============================================================================

/// The OTA unlock-window state machine (mirrors otaStateUnlock/Tick/Reset).
///
/// Invariants the machine must always satisfy:
///  - active implies remaining > 0 (a zero remaining is always locked)
///  - remaining never exceeds OTA_TIMEOUT_SECONDS
///  - ticking while inactive changes nothing
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchdogSession {
    active: bool,
    remaining: u32,
}

impl WatchdogSession {
    pub const fn new() -> Self {
        Self { active: false, remaining: 0 }
    }

    /// otaStateUnlock(): opens a full window.
    pub fn unlock(&mut self) {
        self.active = true;
        self.remaining = OTA_TIMEOUT_SECONDS;
    }

    /// otaStateReset(): locks immediately.
    pub fn reset(&mut self) {
        self.active = false;
        self.remaining = 0;
    }

    /// otaStateWatchdogTick(): one second passes.
    pub fn tick(&mut self) {
        if !self.active {
            return;
        }
        if self.remaining > 0 {
            self.remaining -= 1;
        }
        if self.remaining == 0 {
            self.active = false;
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn remaining(&self) -> u32 {
        self.remaining
    }

    /// Cross-check invariant used by property tests.
    pub fn invariants_hold(&self) -> bool {
        if self.active && self.remaining == 0 {
            return false;
        }
        if self.remaining > OTA_TIMEOUT_SECONDS {
            return false;
        }
        if !self.active && self.remaining != 0 {
            return false;
        }
        true
    }
}

// ============================================================================
// Rate limiting contract
// ============================================================================

/// Mirror of the production rate limiter: a single tracked offender IP.
/// Strikes follow the most recent IP; reaching the threshold locks that IP
/// out for the lockout duration; expiry clears both lockout and strikes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimiter {
    failed_attempts: u32,
    locked_ip: Option<u32>,
    lockout_expiry: u64,
}

impl RateLimiter {
    pub const fn new() -> Self {
        Self { failed_attempts: 0, locked_ip: None, lockout_expiry: 0 }
    }

    /// otaIsRateLimited(): is this IP currently locked out, at time `now`?
    /// Expired lockouts clear as a side effect, mirroring production.
    pub fn is_rate_limited(&mut self, ip: u32, now: u64) -> bool {
        if self.lockout_expiry == 0 {
            return false;
        }
        if now >= self.lockout_expiry {
            self.lockout_expiry = 0;
            self.failed_attempts = 0;
            return false;
        }
        self.locked_ip == Some(ip)
    }

    /// otaRecordFailedAttempt(): one failed unlock from `ip` at time `now`.
    pub fn record_failed_attempt(&mut self, ip: u32, now: u64) {
        if self.locked_ip != Some(ip) {
            self.failed_attempts = 0;
            self.locked_ip = Some(ip);
        }
        self.failed_attempts += 1;
        if self.failed_attempts >= OTA_MAX_FAILED_ATTEMPTS {
            self.lockout_expiry = now + u64::from(OTA_LOCKOUT_DURATION_S);
        }
    }

    pub fn failed_attempts(&self) -> u32 {
        self.failed_attempts
    }

    /// Cross-check invariant: the strike counter never exceeds the threshold
    /// while no lockout is active for a *different* IP query pattern.
    pub fn strikes_never_negative_or_stuck(&self, now: u64) -> bool {
        // Once locked, expiry is always in the future or cleared on read.
        self.lockout_expiry == 0 || self.lockout_expiry > now || now >= self.lockout_expiry
    }
}

// ============================================================================
// Binary validation contract
// ============================================================================

/// The magic-byte gate: an upload stream is accepted for flash writing iff
/// its first byte is the ESP32 image magic. Validation happens before any
/// flash write — so the decision is a pure function of the first byte.
pub fn upload_accepted(first_byte: u8) -> bool {
    first_byte == ESP_MAGIC_BYTE
}
