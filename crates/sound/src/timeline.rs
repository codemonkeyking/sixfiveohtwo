use crate::registers::{PERIOD_ONE, SAMPLE_16, SAMPLE_RUN, SAMPLE_STEREO};

/// Works out how much of the sample channel's sound is over at a cycle (ADR
/// 0122). It knows how many bytes there are, not what they hold, so the
/// computer can answer a program while nobody listens, and the renderer, which
/// is told the same things at the same cycles, agrees with it.
#[derive(Clone, Debug, Default)]
pub struct Timeline {
    /// Bytes in a sample.
    pub(crate) size: u64,
    /// Of a sample, in 1/`PERIOD_ONE` cycles; 0 holds.
    pub(crate) period: u64,
    /// Bytes left at the cycle `since`.
    pub(crate) have: u64,
    pub(crate) since: u64,
    /// How long the first sample has sounded, as `period`.
    pub(crate) part: u64,
    /// The bytes are a file's.
    file: bool,
}

impl Timeline {
    /// Takes the samples that are over at `cycle` and returns their bytes.
    pub(crate) fn settle(&mut self, cycle: u64) -> u64 {
        let passed = cycle.saturating_sub(self.since);
        self.since = cycle;
        if self.period == 0 || !self.sounds() {
            return 0;
        }
        self.part = self.part.wrapping_add(passed.wrapping_mul(PERIOD_ONE));
        let over = (self.part / self.period).min(self.have / self.size);
        self.part -= over * self.period;
        self.have -= over * self.size;
        let mut gone = over * self.size;
        if !self.sounds() {
            self.part = 0;
            if self.file {
                gone += self.have;
                (self.have, self.file) = (0, false);
            }
        }
        gone
    }

    pub(crate) fn sounds(&self) -> bool {
        self.have >= self.size.max(1)
    }

    /// Takes a new control register and period, and returns the bytes that are
    /// over.
    pub fn set(&mut self, cycle: u64, control: u8, period: u16) -> u64 {
        let gone = self.settle(cycle);
        let bits = u32::from(control & SAMPLE_16 != 0) + u32::from(control & SAMPLE_STEREO != 0);
        self.size = 1 << bits;
        self.period = if control & SAMPLE_RUN == 0 {
            0
        } else {
            u64::from(period)
        };
        if self.period != 0 {
            self.part = self.part.min(self.period);
        }
        gone
    }

    /// Queues `n` bytes and returns the bytes that are over.
    pub fn add(&mut self, cycle: u64, n: u64) -> u64 {
        let gone = self.settle(cycle);
        self.have += n;
        gone
    }

    /// Drops everything.
    pub fn clear(&mut self, cycle: u64) {
        (self.since, self.have, self.part, self.file) = (cycle, 0, 0, false);
    }

    /// Replaces everything with `n` bytes of a file.
    pub fn file(&mut self, cycle: u64, n: u64) {
        self.clear(cycle);
        (self.have, self.file) = (n, n > 0);
    }

    /// How many bytes of the program's blocks are left.
    pub fn left(&mut self, cycle: u64) -> u64 {
        self.settle(cycle);
        if self.file { 0 } else { self.have }
    }

    /// Reports whether a sample is still to be heard.
    pub fn busy(&mut self, cycle: u64) -> bool {
        self.settle(cycle);
        self.sounds()
    }

    /// Reports whether a file is still to be heard.
    pub fn playing(&mut self, cycle: u64) -> bool {
        self.settle(cycle);
        self.file && self.sounds()
    }
}
