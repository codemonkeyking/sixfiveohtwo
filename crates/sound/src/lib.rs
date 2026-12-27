//! Turns stores to the sound device's registers into samples (ADR 0121). Sound
//! lasts as long as the processor cycles it is on for. The
//! speaker is a crate of its own.
//!
//! Everything but the decoding of MP3 files is computed in integers, so that
//! every host gives the same samples.

mod filter;
mod mp3;
mod registers;
mod room;
mod sample;
mod timeline;
mod voice;
mod wav;

use std::array;
use std::io::{self, Read};

pub use mp3::{Mp3, Mp3Error};
pub use registers::*;
pub use timeline::Timeline;
pub use wav::Wav;

use filter::{FILTER_ONE, Filter};
use room::{ROOM_ONE, Room};
use sample::Samples;
use voice::{Source, Voice};

/// The sample rate in Hertz. Samples are mono signed 16-bit.
pub const RATE: u32 = 44100;
/// The level of one voice. Voices add, so `VOICES * AMPLITUDE` has to fit a
/// sample.
pub const AMPLITUDE: i64 = 8192;

const CHUNK: usize = 4096;

/// A sample is the average of these many steps, which softens the edges that
/// would alias and keeps the filter stable.
const OVERSAMPLE: u32 = 8;
const STEP_RATE: u64 = RATE as u64 * OVERSAMPLE as u64;

/// A wave at its top, at the envelope's top.
const VOICE_PEAK: i64 = 4095 * 255;

/// Takes rendered samples.
pub trait Output {
    fn write_samples(&mut self, samples: &[i16]) -> io::Result<()>;
}

/// Makes samples up to each cycle it is told about. Step n sits at
/// base + n*hz/STEP_RATE cycles.
pub struct Renderer {
    hz: u64,
    outputs: Vec<Box<dyn Output>>,
    /// Cycle of step 0.
    base: u64,
    /// Steps made since `base`.
    n: u64,
    /// Latest cycle seen.
    last: u64,
    /// Fraction of a cycle left over by the steps, in 1/`STEP_RATE`.
    part: u64,
    regs: [u8; REGISTERS],
    voices: [Voice; VOICES],
    samples: Samples,
    filter: Filter,
    room: Option<Room>,
    /// Of the steps of the sample being made.
    sum: i64,
    /// In `sum`.
    steps: u32,
    err: Option<io::Error>,
    buf: Vec<i16>,
}

impl Renderer {
    /// Renders for a processor running at `hz`, from the cycle `start`.
    pub fn new(hz: u64, start: u64, outputs: Vec<Box<dyn Output>>) -> Self {
        let mut r = Renderer {
            hz,
            outputs,
            base: start,
            n: 0,
            last: start,
            part: 0,
            regs: [0; REGISTERS],
            voices: array::from_fn(|_| Voice::new()),
            samples: Samples::default(),
            filter: Filter::default(),
            room: None,
            sum: 0,
            steps: 0,
            err: None,
            buf: Vec::with_capacity(CHUNK),
        };
        r.power_on();
        r
    }

    fn power_on(&mut self) {
        self.regs = power_on();
        self.filter = Filter::default();
        for i in 0..VOICES {
            self.voices[i] = Voice::new();
            self.set_voice(i);
        }
        self.set_filter();
        self.samples.reset(self.last);
        self.room = None;
    }

    /// Moves to `cycle` without making any sound for the jump.
    pub fn rebase(&mut self, cycle: u64) {
        (self.base, self.n, self.last) = (cycle, 0, cycle);
        self.samples.line.since = cycle;
    }

    /// Renders the sound up to `cycle`. A cycle that went backwards moves the
    /// base and renders nothing.
    pub fn advance(&mut self, cycle: u64) {
        if cycle < self.last {
            self.rebase(cycle);
            return;
        }
        self.last = cycle;
        if self.outputs.is_empty() {
            return;
        }
        // The last step of a second starts before the second ends, and then the
        // base is already up to a step past `cycle`.
        while self.n * self.hz < cycle.saturating_sub(self.base) * STEP_RATE {
            self.sum += self.step(self.base + self.n * self.hz / STEP_RATE);
            self.steps += 1;
            if self.steps == OVERSAMPLE {
                let sample = self.sample();
                self.buf.push(sample);
                (self.sum, self.steps) = (0, 0);
                if self.buf.len() == CHUNK {
                    self.flush();
                }
            }
            // A second is a whole number of steps and of cycles. Moving the
            // base keeps the products small.
            self.n += 1;
            if self.n == STEP_RATE {
                (self.base, self.n) = (self.base + self.hz, 0);
            }
        }
        self.flush();
    }

    /// Moves the device on by one step, which is at `cycle`, and returns its
    /// level, in units of 1/`FILTER_ONE` of a voice's.
    fn step(&mut self, cycle: u64) -> i64 {
        self.part += self.hz;
        let cycles = self.part / STEP_RATE;
        self.part %= STEP_RATE;
        for voice in &mut self.voices {
            voice.advance(cycles);
        }
        for i in 0..VOICES {
            if self.voices[i].control & SYNC != 0 {
                let source = self.source(i);
                self.voices[i].sync_to(&source);
            }
        }
        let routed = self.regs[usize::from(REG_FILTER)];
        let (mut direct, mut filtered) = (0, 0);
        for (i, voice) in self.voices.iter().enumerate() {
            let level = voice.level(&self.source(i));
            if routed >> i & 1 != 0 {
                filtered += level;
            } else if i != 2 || routed & MUTE_3 == 0 {
                direct += level;
            }
        }
        let sampled = self.samples.step(cycle);
        if routed & FILTER_SAMPLES != 0 {
            filtered += sampled;
        } else {
            direct += sampled;
        }
        direct * FILTER_ONE + self.filter.step(filtered * FILTER_ONE, routed)
    }

    /// The voice that syncs and ring modulates voice `i`.
    fn source(&self, i: usize) -> Source {
        self.voices[(i + VOICES - 1) % VOICES].source()
    }

    /// Scales the steps in `sum`, and what the room adds, by the volume.
    fn sample(&mut self) -> i16 {
        const FULL: i64 = OVERSAMPLE as i64 * FILTER_ONE * VOICE_PEAK;
        let volume = i64::from(self.regs[usize::from(REG_VOLUME)]);
        let mut v = self.sum * volume * AMPLITUDE / (FULL * 15);
        if let Some(room) = &mut self.room {
            let input = self.sum * AMPLITUDE / (FULL / ROOM_ONE);
            v += room.step(input) * volume / (ROOM_ONE * 15);
        }
        v.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16
    }

    fn flush(&mut self) {
        if self.buf.is_empty() {
            return;
        }
        for out in &mut self.outputs {
            if let Err(err) = out.write_samples(&self.buf) {
                self.err.get_or_insert(err);
            }
        }
        self.buf.clear();
    }

    /// Changes a register, counted from the device's first address, at
    /// `cycle`.
    pub fn store(&mut self, cycle: u64, reg: u8, value: u8) {
        let mask = mask(reg);
        if mask == 0 {
            return;
        }
        self.advance(cycle);
        self.regs[usize::from(reg)] = value & mask;
        match reg {
            0..REG_VOLUME => self.set_voice(usize::from(reg / VOICE_STRIDE)),
            REG_SAMPLE_CONTROL | REG_SAMPLE_PERIOD | REG_SAMPLE_PERIOD_H => {
                let control = self.regs[usize::from(REG_SAMPLE_CONTROL)];
                let period = word(&self.regs, REG_SAMPLE_PERIOD);
                self.samples.set(cycle, control, period);
            }
            REG_SAMPLE_VOLUME => self.samples.level = i64::from(value & mask),
            REG_SAMPLE_COMMAND => {
                if value == SAMPLE_CLEAR {
                    self.samples.clear(cycle);
                }
            }
            _ => {
                self.set_filter();
                Room::set(&mut self.room, self.regs[usize::from(REG_ROOM)]);
            }
        }
    }

    /// Adds a block to the sample channel at `cycle`.
    pub fn queue(&mut self, cycle: u64, block: &[u8]) {
        self.advance(cycle);
        self.samples.queue(cycle, block);
    }

    /// Plays the next `size` bytes of `file` on the sample channel from
    /// `cycle`, in place of what it held. The file is dropped when it is over.
    pub fn file(&mut self, cycle: u64, file: Box<dyn Read>, size: u64) {
        self.advance(cycle);
        self.samples.play(cycle, file, size);
    }

    /// Silences the device at `cycle` and puts its registers back.
    pub fn reset(&mut self, cycle: u64) {
        self.advance(cycle);
        self.power_on();
        self.sum = 0; // the sample being made
    }

    fn set_voice(&mut self, i: usize) {
        let regs = &self.regs[i * usize::from(VOICE_STRIDE)..];
        self.voices[i].set(self.hz, regs);
    }

    fn set_filter(&mut self) {
        let resonance = self.regs[usize::from(REG_RESONANT)];
        let cutoff = word(&self.regs, REG_CUTOFF);
        self.filter.set(self.hz, cutoff, resonance);
    }

    /// The first error an output returned.
    pub fn err(&self) -> Option<&io::Error> {
        self.err.as_ref()
    }

    /// Ends the rendering and gives the outputs back.
    pub fn into_outputs(self) -> Vec<Box<dyn Output>> {
        self.outputs
    }
}
