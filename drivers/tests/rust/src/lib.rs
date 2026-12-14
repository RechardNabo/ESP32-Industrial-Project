//! Executable specification of the KY-040 quadrature decoder contract.
//!
//! Layer-4 mirror of `drivers/devices/quad_enc/quad_enc.c`. The state
//! machine is the debounce: valid AB transitions count steps, impossible
//! bit jumps (bounce/noise) are rejected by carrying zero weight in the
//! transition table. Detents are truncating quarter-counts, mirroring C
//! integer division exactly.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

/// Transition table identical to production: indexed by (last << 2) | cur,
/// where cur/last are 2-bit AB states (A in bit 1, B in bit 0).
/// +1/-1 count a step; 0 rejects the transition as bounce or no-change.
pub const TRANSITIONS: [i8; 16] = [
    0, 1, -1, 0, // last 00
    -1, 0, 0, 1, // last 01
    1, 0, 0, -1, // last 10
    0, -1, 1, 0, // last 11
];

/// KY-040: four quadrature steps per detent.
pub const STEPS_PER_DETENT: i32 = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuadEnc {
    last_state: u8,
    count: i32,
    direction: i8,
}

impl QuadEnc {
    /// direction is +1 or -1, mirroring the production config field.
    pub const fn new(direction: i8) -> Self {
        Self { last_state: 0, count: 0, direction }
    }

    /// One sample of the AB lines. `a`/`b` are the logical pin levels.
    /// Mirrors quad_enc_sample(): the state always advances to cur —
    /// even a rejected (zero-weight) transition updates last_state.
    pub fn sample(&mut self, a: bool, b: bool) {
        let cur = ((a as u8) << 1) | (b as u8);
        let idx = ((self.last_state << 2) | cur) as usize;
        let step = TRANSITIONS[idx];
        if step != 0 {
            self.count += i32::from(step) * i32::from(self.direction);
        }
        self.last_state = cur;
    }

    pub fn count(&self) -> i32 {
        self.count
    }

    /// Detents are count / 4 with truncation toward zero — identical
    /// semantics in C99 and Rust for both positive and negative counts.
    pub fn detents(&self) -> i32 {
        self.count / STEPS_PER_DETENT
    }

    pub fn reset(&mut self) {
        self.count = 0;
    }

    pub fn last_state(&self) -> u8 {
        self.last_state
    }
}
