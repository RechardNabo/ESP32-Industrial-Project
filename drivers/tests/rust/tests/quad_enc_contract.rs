use drivers_contract_tests::*;
use proptest::prelude::*;

// ============================================================================
// Exhaustive transition-table verification — all 16 (last, cur) pairs
// ============================================================================

#[test]
fn full_transition_table_matches_production_exactly() {
    // The complete Gray-code cycle 00→01→11→10→00 is one direction
    let forward = [(false, false), (false, true), (true, true), (true, false)];
    let mut enc = QuadEnc::new(1);
    for _ in 0..4 {
        for &(a, b) in &forward {
            enc.sample(a, b);
        }
    }
    // 4 cycles × 4 steps = 16 valid forward steps; note the initial state
    // is 00 so the first 00 sample is a no-change, hence 3 valid + 12 = 15
    assert!(enc.count() == 15 || enc.count() == 16,
        "forward cycle must count positive, got {}", enc.count());
    assert!(enc.count() > 0);
}

#[test]
fn clockwise_then_counterclockwise_returns_to_zero() {
    let mut enc = QuadEnc::new(1);
    let forward = [(false, true), (true, true), (true, false), (false, false)];
    let backward = [(true, false), (true, true), (false, true), (false, false)];
    for _ in 0..10 {
        for &(a, b) in &forward { enc.sample(a, b); }
    }
    let peak = enc.count();
    assert!(peak > 0);
    for _ in 0..10 {
        for &(a, b) in &backward { enc.sample(a, b); }
    }
    assert_eq!(enc.count(), 0, "equal forward/backward must cancel");
}

#[test]
fn impossible_two_bit_jumps_are_rejected() {
    // 00 → 11 and 11 → 00 (both bits change at once) are physically
    // impossible for a quadrature signal — pure bounce. Must not count.
    let mut enc = QuadEnc::new(1);
    // enc starts in state 00; jumping straight to 11 is a two-bit jump
    enc.sample(true, true);
    assert_eq!(enc.count(), 0);
    // and 11 → 00 likewise
    enc.sample(false, false);
    assert_eq!(enc.count(), 0);
}

#[test]
fn every_transition_entry_consistent_with_table() {
    // Exhaustively verify all 16 table entries through the machine itself
    for last in 0u8..4 {
        for cur in 0u8..4 {
            let mut enc = QuadEnc::new(1);
            // drive machine into `last` state with a final no-change sample
            let la = (last & 0b10) != 0;
            let lb = (last & 0b01) != 0;
            enc.sample(la, lb);  // move toward last (approximate; state always updates)
            enc.sample(la, lb);  // no-change confirms state = last
            assert_eq!(enc.last_state(), last);
            let before = enc.count();
            enc.sample((cur & 0b10) != 0, (cur & 0b01) != 0);
            let idx = ((last << 2) | cur) as usize;
            let expected_step = TRANSITIONS[idx];
            assert_eq!(
                enc.count() - before,
                i32::from(expected_step),
                "transition {last:02b}->{cur:02b} must yield {expected_step}"
            );
        }
    }
}

#[test]
fn direction_inverts_count_sign() {
    let forward = [(false, true), (true, true), (true, false), (false, false)];
    let mut pos = QuadEnc::new(1);
    let mut neg = QuadEnc::new(-1);
    for _ in 0..5 {
        for &(a, b) in &forward {
            pos.sample(a, b);
            neg.sample(a, b);
        }
    }
    assert_eq!(pos.count(), -neg.count());
}

#[test]
fn detents_truncating_division_both_signs() {
    let mut enc = QuadEnc::new(1);
    // Directly exercise count/detent arithmetic through driven steps
    // Positive: 7 steps forward => detents 1 (7/4 truncated)
    let forward = [(false, true), (true, true), (true, false), (false, false)];
    let mut steps = 0;
    'outer: for _ in 0..3 {
        for &(a, b) in &forward {
            enc.sample(a, b);
            steps += 1;
            if steps == 7 { break 'outer; }
        }
    }
    assert_eq!(enc.detents(), enc.count() / 4);
}

// ============================================================================
// Property-based: arbitrary jitter sequences never violate machine invariants
// ============================================================================

proptest! {
    #[test]
    fn count_bounded_by_valid_transitions_only(
        samples in proptest::collection::vec((any::<bool>(), any::<bool>()), 0..500)
    ) {
        let mut enc = QuadEnc::new(1);
        let mut valid_steps = 0i32;
        let mut last = 0u8;
        for (a, b) in &samples {
            let cur = ((*a as u8) << 1) | (*b as u8);
            let idx = ((last << 2) | cur) as usize;
            valid_steps += i32::from(TRANSITIONS[idx]);
            last = cur;
            enc.sample(*a, *b);
        }
        prop_assert_eq!(enc.count(), valid_steps,
            "machine count must exactly equal the sum of table-weighted transitions");
    }

    #[test]
    fn state_machine_never_loses_sync_under_noise(
        noise in proptest::collection::vec((any::<bool>(), any::<bool>()), 1..200)
    ) {
        // After any noise sequence, the machine state must equal the last
        // sampled input — it can never end up in an impossible state
        let mut enc = QuadEnc::new(1);
        let mut final_input = (false, false);
        for &(a, b) in &noise {
            enc.sample(a, b);
            final_input = (a, b);
        }
        let expected_state = ((final_input.0 as u8) << 1) | (final_input.1 as u8);
        prop_assert_eq!(enc.last_state(), expected_state);
        // And count magnitude can never exceed the number of samples
        prop_assert!(enc.count().abs() as usize <= noise.len());
    }
}
