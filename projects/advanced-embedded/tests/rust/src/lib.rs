//! Executable specification of the ESP32 RMT timing-cell acceptance contract.
//!
//! Layer-4 mirror of `src/esp32_rmt.c` in the advanced-embedded project:
//! a timing cell is accepted iff both phases are non-zero and their sum is
//! within tolerance of the expected period. Pure logic, no peripherals.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

/// Contract of esp32_rmt_cell_valid().
///
/// Production semantics (mirrored exactly from src/esp32_rmt.c):
///   valid iff high > 0 AND low > 0 AND expected > 0 AND
///   |(high + low) - expected| <= tolerance
pub fn cell_valid(high_ticks: u16, low_ticks: u16, expected_ticks: u16, tolerance_ticks: u16) -> bool {
    if high_ticks == 0 || low_ticks == 0 || expected_ticks == 0 {
        return false;
    }
    let measured = u32::from(high_ticks) + u32::from(low_ticks);
    let expected = u32::from(expected_ticks);
    let diff = measured.abs_diff(expected);
    diff <= u32::from(tolerance_ticks)
}
