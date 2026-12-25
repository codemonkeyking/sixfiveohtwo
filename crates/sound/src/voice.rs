use crate::STEP_RATE;
use crate::registers::*;

/// Phase of a whole wave.
const WAVE: u64 = 1 << 32;
const NOISE_SEED: u32 = 0x7f_fff8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Envelope {
    #[default]
    Releasing,
    Attacking,
    Decaying,
}

/// An oscillator and its envelope.
#[derive(Clone, Debug)]
pub(crate) struct Voice {
    pub control: u8,
    duty: u64,
    /// Cycles.
    period: u64,
    /// Phase a step adds.
    stride: u64,
    phase: u64,
    /// Whether the last step started a wave.
    wrapped: bool,
    noise: u32,

    // Cycles for one step of the envelope.
    attack: u64,
    decay: u64,
    release: u64,
    sustain: i64,
    state: Envelope,
    /// 0 to 255.
    env: i64,
    /// Cycles since the envelope's last step.
    count: u64,
    /// Steps skipped, near silence.
    slow: u32,
}

/// How long an envelope step takes for each rate. An attack is 255 steps, so
/// these give 2, 8, 16, 24, 38, 56, 68, 80, 100, 250, 500, 800, 1000, 3000,
/// 5000 and 8000 ms at 1,023,000 Hz. Decay and release take about three times
/// as long, because they slow down.
const ENV_CYCLES: [u64; 16] = [
    8, 32, 64, 96, 152, 225, 273, 321, 401, 1003, 2006, 3209, 4012, 12035, 20059, 32094,
];

/// How many steps' time one step down takes at a level.
fn slowdown(level: i64) -> u32 {
    match level {
        94.. => 1,
        55.. => 2,
        27.. => 4,
        15.. => 8,
        7.. => 16,
        _ => 30,
    }
}

impl Voice {
    pub fn new() -> Self {
        Voice {
            control: 0,
            duty: 0,
            period: 0,
            stride: 0,
            phase: 0,
            wrapped: false,
            noise: NOISE_SEED,
            attack: 0,
            decay: 0,
            release: 0,
            sustain: 0,
            state: Envelope::Releasing,
            env: 0,
            count: 0,
            slow: 0,
        }
    }

    /// Takes a voice's registers. The gate starts and ends the envelope only
    /// when it changes.
    pub fn set(&mut self, hz: u64, regs: &[u8]) {
        let reg = |reg: u8| regs[usize::from(reg)];
        let rates = |reg: u8| (usize::from(reg >> 4), usize::from(reg & 15));
        let control = reg(REG_CONTROL);
        if (control ^ self.control) & GATE != 0 {
            (self.count, self.slow) = (0, 0);
            self.state = if control & GATE != 0 {
                Envelope::Attacking
            } else {
                Envelope::Releasing
            };
        }
        self.control = control;
        self.duty = u64::from(reg(REG_DUTY));
        let period = u64::from(word(regs, REG_PERIOD));
        if period != self.period {
            (self.period, self.stride) = (period, 0);
            if period >= 2 {
                self.stride = WAVE.wrapping_mul(hz) / (period * STEP_RATE);
            }
        }
        let (attack, decay) = rates(reg(REG_ATTACK));
        (self.attack, self.decay) = (ENV_CYCLES[attack], ENV_CYCLES[decay]);
        let (sustain, release) = rates(reg(REG_SUSTAIN));
        (self.sustain, self.release) = (sustain as i64 * 17, ENV_CYCLES[release]);
        if control & TEST != 0 {
            (self.phase, self.noise, self.wrapped) = (0, NOISE_SEED, false);
        }
    }

    /// Moves the wave on by a step and the envelope by `cycles`.
    pub fn advance(&mut self, cycles: u64) {
        self.count += cycles;
        while self.env_step() {}
        if self.control & TEST != 0 {
            return;
        }
        let next = self.phase + self.stride;
        // The noise takes a new level 16 times a wave.
        for _ in 0..(next >> 28) - (self.phase >> 28) {
            let bit = ((self.noise >> 22) ^ (self.noise >> 17)) & 1;
            self.noise = ((self.noise << 1) & 0x7f_ffff) | bit;
        }
        self.wrapped = next >= WAVE;
        self.phase = next % WAVE;
    }

    /// Takes one step of the envelope if its time has come.
    fn env_step(&mut self) -> bool {
        let step = match self.state {
            Envelope::Attacking => self.attack,
            Envelope::Decaying => self.decay,
            Envelope::Releasing => self.release,
        };
        if self.count < step {
            return false;
        }
        self.count -= step;
        if self.state == Envelope::Attacking {
            self.env = (self.env + 1).min(255);
            if self.env == 255 {
                self.state = Envelope::Decaying;
            }
            return true;
        }
        if self.env == 0 || self.state == Envelope::Decaying && self.env <= self.sustain {
            (self.count, self.slow) = (0, 0);
            return false;
        }
        self.slow += 1;
        if self.slow >= slowdown(self.env) {
            self.slow = 0;
            self.env -= 1;
        }
        true
    }

    /// Restarts the wave when `source` has just started one, from the moment it
    /// did so.
    pub fn sync_to(&mut self, source: &Source) {
        if source.wrapped && self.period >= 2 && self.control & TEST == 0 {
            self.phase = source.phase * source.period / self.period % WAVE;
        }
    }

    /// What another voice needs of this one.
    pub fn source(&self) -> Source {
        Source {
            phase: self.phase,
            period: self.period,
            wrapped: self.wrapped,
        }
    }

    /// The wave, scaled by the envelope: up to `VOICE_PEAK` either way.
    pub fn level(&self, source: &Source) -> i64 {
        if self.env == 0 || self.control & WAVES == 0 || self.period < 2 {
            return 0;
        }
        let mut out = 0xfff;
        if self.control & TRIANGLE != 0 {
            let mut p = self.phase;
            if self.control & RING != 0 && source.phase >= WAVE / 2 {
                p ^= WAVE / 2;
            }
            if p >= WAVE / 2 {
                p = WAVE - 1 - p;
            }
            out &= p >> 19;
        }
        if self.control & SAWTOOTH != 0 {
            out &= self.phase >> 20;
        }
        if self.control & PULSE != 0 && self.phase >> 24 >= self.duty {
            out = 0;
        }
        if self.control & NOISE != 0 {
            out &= noise_level(self.noise);
        }
        (2 * out as i64 - 4095) * self.env
    }
}

/// The voice that syncs and ring modulates another.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Source {
    phase: u64,
    period: u64,
    wrapped: bool,
}

/// Spreads eight bits of the shift register over a level, as the SID does, so
/// that levels that follow each other are not alike.
fn noise_level(n: u32) -> u64 {
    let bits = [20, 18, 14, 11, 9, 5, 2, 0];
    let out = bits.iter().fold(0, |out, bit| out << 1 | (n >> bit) & 1);
    u64::from(out) << 4
}
