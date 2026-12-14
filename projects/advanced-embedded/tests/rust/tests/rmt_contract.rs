use rmt_contract_tests::*;
use proptest::prelude::*;

// ============================================================================
// Exhaustive boundary sweeps — the acceptance surface is small enough to
// verify exhaustively along each dimension that matters
// ============================================================================

#[test]
fn zero_phase_always_rejected() {
    for expected in [1u16, 10, 1000, u16::MAX] {
        for tolerance in [0u16, 1, 100] {
            assert!(!cell_valid(0, 10, expected, tolerance), "zero high must reject");
            assert!(!cell_valid(10, 0, expected, tolerance), "zero low must reject");
        }
    }
}

#[test]
fn zero_expected_always_rejected() {
    // Even a perfectly matching measurement is meaningless with no expectation
    assert!(!cell_valid(5, 5, 0, 10));
    assert!(!cell_valid(5, 5, 0, 0));
}

#[test]
fn tolerance_boundary_is_inclusive() {
    // Exactly at tolerance: accept. One beyond: reject.
    for tolerance in [0u16, 1, 5, 1000] {
        let expected = 1000u16;
        let measured_at_edge = expected + tolerance;
        // split the sum across the two phases
        let high = measured_at_edge / 2;
        let low = measured_at_edge - high;
        if high > 0 && low > 0 {
            assert!(
                cell_valid(high, low, expected, tolerance),
                "delta exactly {tolerance} must accept"
            );
        }
        let over = expected + tolerance + 1;
        let high = over / 2;
        let low = over - high;
        if high > 0 && low > 0 {
            assert!(
                !cell_valid(high, low, expected, tolerance),
                "delta {} must reject",
                tolerance + 1
            );
        }
    }
}

#[test]
fn undershoot_and_overshoot_symmetric() {
    // The delta is absolute: 5 under and 5 over behave identically
    assert_eq!(
        cell_valid(2, 3, 10, 5),   // measured 5, delta 5 under
        cell_valid(7, 8, 10, 5)    // measured 15, delta 5 over
    );
    assert!(cell_valid(2, 3, 10, 5));
}

#[test]
fn reference_vectors_from_c_suite() {
    // Same vectors the C tests pin — cross-implementation agreement is mandatory
    assert!(cell_valid(5, 5, 10, 0));
    assert!(cell_valid(5, 6, 10, 1));
    assert!(!cell_valid(5, 7, 10, 1));
    assert!(!cell_valid(0, 10, 10, 0));
}

// ============================================================================
// Property-based: acceptance is exactly the contract region, everywhere
// ============================================================================

proptest! {
    #[test]
    fn acceptance_exactly_matches_contract_region(
        high in any::<u16>(),
        low in any::<u16>(),
        expected in any::<u16>(),
        tolerance in any::<u16>(),
    ) {
        let result = cell_valid(high, low, expected, tolerance);
        if high == 0 || low == 0 || expected == 0 {
            prop_assert!(!result, "any zero input must reject");
        } else {
            let measured = high as u32 + low as u32;
            let delta = measured.abs_diff(expected as u32);
            prop_assert_eq!(result, delta <= tolerance as u32,
                "acceptance must equal delta-within-tolerance for every input");
        }
    }

    #[test]
    fn zero_tolerance_accepts_only_exact_period(
        high in 1u16..1000,
        low in 1u16..1000,
    ) {
        let measured = high + low;
        prop_assert!(cell_valid(high, low, measured, 0));
        if measured > 1 {
            prop_assert!(!cell_valid(high, low, measured - 1, 0));
        }
    }

    #[test]
    fn u16_overflow_cannot_corrupt_the_sum(
        high in 60000u16..=u16::MAX,
        low in 60000u16..=u16::MAX,
    ) {
        // high + low overflows u16 but the contract is defined in u32 —
        // the spec (like production) must never wrap: measured up to 131070
        let expected = high / 2 + low / 2; // any in-range expectation
        let result = cell_valid(high, low, expected, 0);
        let true_measured = high as u32 + low as u32;
        prop_assert_eq!(result, true_measured == expected as u32);
    }
}
