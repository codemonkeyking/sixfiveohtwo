use std::io::Read;

use crate::registers::{SAMPLE_16, SAMPLE_STEREO};
use crate::{AMPLITUDE, Timeline, VOICE_PEAK};

/// How much of a file is read at a time.
const READ_AHEAD: usize = 16384;

/// The sample channel (ADR 0122). A step's level lies on a straight line from
/// the sample that sounds to the next one.
#[derive(Default)]
pub(crate) struct Samples {
    pub line: Timeline,
    /// From the sample that sounds on, after the first `over` bytes.
    data: Vec<u8>,
    over: usize,
    /// Closes when it is dropped.
    file: Option<Box<dyn Read>>,
    control: u8,
    /// Volume, 0 to 15.
    pub level: i64,
    /// The sample that sounds and the one after it, while they are up to date.
    around: Option<(i64, i64)>,
}

impl Samples {
    pub fn reset(&mut self, cycle: u64) {
        *self = Samples {
            level: 0x0f,
            ..Samples::default()
        };
        self.line.clear(cycle);
        self.set(cycle, 0, 0);
    }

    /// Forgets the data and closes the file.
    fn drop_all(&mut self) {
        self.file = None;
        self.data.clear();
        self.over = 0;
        self.around = None;
    }

    pub fn set(&mut self, cycle: u64, control: u8, period: u16) {
        let gone = self.line.set(cycle, control, period);
        self.take(gone);
        (self.control, self.around) = (control, None);
    }

    pub fn queue(&mut self, cycle: u64, block: &[u8]) {
        let gone = self.line.add(cycle, block.len() as u64);
        self.take(gone);
        self.data.extend(block);
        self.around = None;
    }

    pub fn play(&mut self, cycle: u64, file: Box<dyn Read>, size: u64) {
        self.drop_all();
        self.line.file(cycle, size);
        self.file = (size > 0).then_some(file);
    }

    pub fn clear(&mut self, cycle: u64) {
        self.drop_all();
        self.line.clear(cycle);
    }

    fn held(&self) -> usize {
        self.data.len() - self.over
    }

    /// Drops the first `n` bytes, which are over.
    fn take(&mut self, mut n: u64) {
        if n == 0 {
            return;
        }
        self.around = None;
        if self.line.have == 0 {
            self.drop_all();
            return;
        }
        while n > 0 && self.fill(1) {
            let k = n.min(self.held() as u64);
            self.over += k as usize;
            n -= k;
        }
    }

    /// Reads the file until there are `n` bytes, and reports whether there
    /// are. A file that ends or fails early leaves silence.
    fn fill(&mut self, n: usize) -> bool {
        while self.held() < n
            && let Some(file) = &mut self.file
        {
            self.data.drain(..self.over);
            self.over = 0;
            let before = self.data.len();
            // What came before an error is kept.
            let read = file.take(READ_AHEAD as u64).read_to_end(&mut self.data);
            if read.is_err() || self.data.len() - before < READ_AHEAD {
                self.file = None;
            }
        }
        self.held() >= n
    }

    /// The level at `cycle`, in the units of a voice's.
    pub fn step(&mut self, cycle: u64) -> i64 {
        let gone = self.line.settle(cycle);
        self.take(gone);
        if self.line.period == 0 || !self.line.sounds() {
            return 0;
        }
        let (current, next) = match self.around {
            Some(around) => around,
            None => {
                let current = self.at(0);
                let more = self.line.have >= 2 * self.line.size;
                let next = if more { self.at(1) } else { current };
                *self.around.insert((current, next))
            }
        };
        let (part, period) = (self.line.part as i64, self.line.period as i64);
        let v = current + (next - current) * part / period;
        v * self.level * VOICE_PEAK / (AMPLITUDE * 15)
    }

    /// The nth sample from now, as signed 16 bits.
    fn at(&mut self, n: usize) -> i64 {
        let size = self.line.size as usize;
        if !self.fill((n + 1) * size) {
            return 0;
        }
        let bytes = &self.data[self.over + n * size..][..size];
        let level = |channel: usize| {
            if self.control & SAMPLE_16 != 0 {
                let at = channel * 2;
                i64::from(i16::from_le_bytes([bytes[at], bytes[at + 1]]))
            } else {
                (i64::from(bytes[channel]) - 128) * 256
            }
        };
        if self.control & SAMPLE_STEREO != 0 {
            return (level(0) + level(1)) / 2;
        }
        level(0)
    }
}
