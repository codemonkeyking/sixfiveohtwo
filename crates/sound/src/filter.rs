use crate::registers::{BAND_PASS, HIGH_PASS, LOW_PASS};
use crate::{AMPLITUDE, STEP_RATE, VOICE_PEAK};

/// What the filter counts as 1, so that quiet sounds keep their detail.
pub(crate) const FILTER_ONE: i64 = 256;

const COEF_ONE: i64 = 1 << 24;
/// 2 pi, in 1/`COEF_ONE`.
const TWO_PI: u64 = 105_414_357;
/// The top cutoff frequency in Hertz.
const HIGHEST: u64 = 16000;
/// A filter level that rounds to a sample of 0.
const INAUDIBLE: i64 = FILTER_ONE * VOICE_PEAK / AMPLITUDE / 4;

/// A two-integrator state-variable filter: 12 dB an octave.
#[derive(Clone, Debug, Default)]
pub(crate) struct Filter {
    low: i64,
    band: i64,
    /// 2 pi cutoff/`STEP_RATE`, in 1/`COEF_ONE`.
    coef: i64,
    /// 1/Q, in 1/`COEF_ONE`.
    damp: i64,
}

impl Filter {
    /// Takes the cutoff as the period of its frequency, and a resonance from 0
    /// (Q 0.707, flat) to 15 (Q 1.707).
    pub fn set(&mut self, hz: u64, period: u16, resonance: u8) {
        self.coef = (TWO_PI * HIGHEST / STEP_RATE) as i64;
        if period > 0 {
            let coef = TWO_PI.wrapping_mul(hz) / (u64::from(period) * STEP_RATE);
            self.coef = self.coef.min(coef as i64);
        }
        self.damp = COEF_ONE * 15000 / (10607 + 1000 * i64::from(resonance));
    }

    /// Takes the next input and returns the sum of the outputs that `mode`
    /// asks for. Division rounds toward zero, so a filter left alone goes
    /// quiet.
    pub fn step(&mut self, input: i64, mode: u8) -> i64 {
        if input == 0 && self.low.abs() < INAUDIBLE && self.band.abs() < INAUDIBLE {
            (self.low, self.band) = (0, 0);
            return 0;
        }
        self.low += self.band * self.coef / COEF_ONE;
        let high = input - self.low - self.band * self.damp / COEF_ONE;
        self.band += high * self.coef / COEF_ONE;
        let pass = |bit, level| if mode & bit != 0 { level } else { 0 };
        pass(LOW_PASS, self.low) + pass(BAND_PASS, self.band) + pass(HIGH_PASS, high)
    }
}
