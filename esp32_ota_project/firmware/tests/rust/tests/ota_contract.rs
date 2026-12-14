//! Contract tests for the OTA firmware security semantics.
//!
//! Three families: exhaustive tests where the input space allows,
//! boundary/bypass tests for the security-critical surfaces, and
//! property-based tests over random operation sequences checking that
//! the state-machine invariants can never be violated.

use ota_contract_tests::*;
use proptest::prelude::*;

// ============================================================================
// Exhaustive: magic byte acceptance over the entire byte space
// ============================================================================

#[test]
fn magic_byte_exactly_one_accepted_of_256() {
    let accepted: Vec<u16> = (0u16..=255)
        .filter(|&b| upload_accepted(b as u8))
        .collect();
    assert_eq!(accepted, vec![0xE9u16]);
}

// ============================================================================
// Token comparison: exhaustive single-byte corruption + length attacks
// ============================================================================

#[test]
fn correct_token_accepted() {
    assert!(token_accepted(OTA_SECRET_TOKEN));
}

#[test]
fn every_single_bit_corruption_rejected() {
    for byte_idx in 0..OTA_SECRET_TOKEN.len() {
        for bit in 0..8 {
            let mut candidate = OTA_SECRET_TOKEN.to_vec();
            candidate[byte_idx] ^= 1 << bit;
            assert!(
                !token_accepted(&candidate),
                "corruption at byte {byte_idx} bit {bit} must reject"
            );
        }
    }
}

#[test]
fn every_truncation_and_extension_rejected() {
    // All proper prefixes (including empty)
    for len in 0..OTA_SECRET_TOKEN.len() {
        assert!(!token_accepted(&OTA_SECRET_TOKEN[..len]), "prefix len {len}");
    }
    // Extensions, whatever the appended byte
    for extra in 0u16..=255 {
        let mut candidate = OTA_SECRET_TOKEN.to_vec();
        candidate.push(extra as u8);
        assert!(!token_accepted(&candidate), "extension byte {extra:#04x}");
    }
}

// ============================================================================
// Watchdog: exhaustive countdown + boundary behaviour
// ============================================================================

#[test]
fn full_countdown_locks_exactly_at_timeout() {
    let mut s = WatchdogSession::new();
    s.unlock();
    assert!(s.is_active());
    assert_eq!(s.remaining(), OTA_TIMEOUT_SECONDS);
    for elapsed in 1..OTA_TIMEOUT_SECONDS {
        s.tick();
        assert!(s.is_active(), "must stay active at {elapsed} ticks");
        assert_eq!(s.remaining(), OTA_TIMEOUT_SECONDS - elapsed);
    }
    s.tick();
    assert!(!s.is_active(), "must lock exactly when the window ends");
    assert_eq!(s.remaining(), 0);
}

#[test]
fn ticking_locked_session_never_activates() {
    let mut s = WatchdogSession::new();
    for _ in 0..(OTA_TIMEOUT_SECONDS * 2) {
        s.tick();
        assert!(!s.is_active());
        assert_eq!(s.remaining(), 0);
    }
}

#[test]
fn reset_mid_window_locks_immediately() {
    let mut s = WatchdogSession::new();
    s.unlock();
    for ticks in 0..OTA_TIMEOUT_SECONDS {
        let mut s = WatchdogSession::new();
        s.unlock();
        for _ in 0..ticks {
            s.tick();
        }
        s.reset();
        assert!(!s.is_active());
        assert_eq!(s.remaining(), 0);
    }
}

// ============================================================================
// Rate limiting: boundary strikes, scoping, expiry
// ============================================================================

#[test]
fn lockout_engages_exactly_at_threshold() {
    let mut rl = RateLimiter::new();
    let ip = 0xC0A80032; // 192.168.0.50
    for strike in 1..OTA_MAX_FAILED_ATTEMPTS {
        rl.record_failed_attempt(ip, 1000);
        assert!(
            !rl.is_rate_limited(ip, 1000),
            "strike {strike} must not lock (below threshold)"
        );
    }
    rl.record_failed_attempt(ip, 1000);
    assert!(rl.is_rate_limited(ip, 1000), "threshold strike must lock");
}

#[test]
fn lockout_scopes_to_offender_only() {
    let mut rl = RateLimiter::new();
    let offender = 0xC0A80032;
    let innocent = 0xC0A80033;
    for _ in 0..OTA_MAX_FAILED_ATTEMPTS {
        rl.record_failed_attempt(offender, 1000);
    }
    assert!(rl.is_rate_limited(offender, 1000));
    assert!(!rl.is_rate_limited(innocent, 1000));
}

#[test]
fn lockout_expiry_exact_boundary() {
    let mut rl = RateLimiter::new();
    let ip = 0xC0A80032;
    for _ in 0..OTA_MAX_FAILED_ATTEMPTS {
        rl.record_failed_attempt(ip, 1000);
    }
    let expiry = 1000 + u64::from(OTA_LOCKOUT_DURATION_S);
    assert!(rl.is_rate_limited(ip, expiry - 1), "one second before expiry must still lock");
    assert!(!rl.is_rate_limited(ip, expiry), "at expiry the lockout must clear");
}

#[test]
fn strikes_follow_most_recent_ip() {
    let mut rl = RateLimiter::new();
    let a = 0xC0A80032;
    let b = 0xC0A80033;
    // Two strikes from A, then one from B: the counter resets to follow B,
    // so neither IP reaches the threshold.
    rl.record_failed_attempt(a, 1000);
    rl.record_failed_attempt(a, 1000);
    rl.record_failed_attempt(b, 1000);
    assert!(!rl.is_rate_limited(a, 1000));
    assert!(!rl.is_rate_limited(b, 1000));
    assert_eq!(rl.failed_attempts(), 1);
}

// ============================================================================
// Property-based: random operation sequences can never break invariants
// ============================================================================

#[derive(Debug, Clone)]
enum SessionOp {
    Unlock,
    Tick,
    Reset,
}

fn arb_session_op() -> impl Strategy<Value = SessionOp> {
    prop_oneof![
        2 => Just(SessionOp::Unlock),
        6 => Just(SessionOp::Tick),
        1 => Just(SessionOp::Reset),
    ]
}

proptest! {
    #[test]
    fn watchdog_invariants_hold_under_any_operation_sequence(
        ops in proptest::collection::vec(arb_session_op(), 0..200)
    ) {
        let mut s = WatchdogSession::new();
        for op in ops {
            match op {
                SessionOp::Unlock => s.unlock(),
                SessionOp::Tick => s.tick(),
                SessionOp::Reset => s.reset(),
            }
            prop_assert!(s.invariants_hold(), "invariants violated after {:?}", op);
        }
    }

    #[test]
    fn rate_limiter_never_locks_before_threshold(
        strikes in 0usize..(OTA_MAX_FAILED_ATTEMPTS as usize - 1)
    ) {
        let mut rl = RateLimiter::new();
        let ip = 42u32;
        for _ in 0..strikes {
            rl.record_failed_attempt(ip, 1000);
        }
        prop_assert!(!rl.is_rate_limited(ip, 1000));
    }

    #[test]
    fn random_byte_is_accepted_iff_magic(byte in any::<u8>()) {
        prop_assert_eq!(upload_accepted(byte), byte == ESP_MAGIC_BYTE);
    }

    #[test]
    fn random_token_neq_secret_always_rejected(
        candidate in proptest::collection::vec(any::<u8>(), 0..64)
            .prop_filter("must differ from the secret", |c| c.as_slice() != OTA_SECRET_TOKEN)
    ) {
        prop_assert!(!token_accepted(&candidate));
    }
}
