//! What the tests share.
#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use std::f64::consts::TAU;
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::rc::Rc;

use go65_sound::*;

pub const HZ: u32 = 1_023_000;
pub const MS: u32 = HZ / 1000;
/// Period of 440 Hz.
pub const A4: u16 = 2325;
pub const FULL: f64 = AMPLITUDE as f64;
pub const SQUARE: u8 = PULSE | GATE;

pub const RUN_8: u8 = SAMPLE_RUN;
pub const RUN_16: u8 = SAMPLE_RUN | SAMPLE_16;
pub const CD: u8 = SAMPLE_RUN | SAMPLE_16 | SAMPLE_STEREO;
/// Sample periods of 11,025 and 44,100 Hz.
pub const RATE_11: u16 = 0x5cc8;
pub const RATE_44: u16 = 5938;

/// Keeps samples where the test can see them.
#[derive(Clone, Default)]
pub struct Buffer {
    pub samples: Rc<RefCell<Vec<i16>>>,
    pub fails: bool,
}

impl Output for Buffer {
    fn write_samples(&mut self, samples: &[i16]) -> io::Result<()> {
        self.samples.borrow_mut().extend(samples);
        if self.fails {
            return Err(io::Error::other("full"));
        }
        Ok(())
    }
}

/// A device that a test plays.
pub struct Synth {
    pub r: Renderer,
    out: Buffer,
    pub now: u64,
}

impl Synth {
    pub fn new() -> Self {
        Self::at(HZ)
    }

    pub fn at(hz: u32) -> Self {
        let out = Buffer::default();
        Synth {
            r: Renderer::new(u64::from(hz), 0, vec![Box::new(out.clone())]),
            out,
            now: 0,
        }
    }

    pub fn set(&mut self, reg: u8, value: u8) {
        self.r.store(self.now, reg, value);
    }

    pub fn word(&mut self, reg: u8, value: u16) {
        let [lo, hi] = value.to_le_bytes();
        self.set(reg, lo);
        self.set(reg + 1, hi);
    }

    /// Starts a voice.
    pub fn play(&mut self, voice: u8, period: u16, control: u8) {
        self.word(slot(voice) + REG_PERIOD, period);
        self.set(slot(voice) + REG_CONTROL, control);
    }

    /// Returns the samples of the next cycles.
    pub fn run(&mut self, cycles: u32) -> Vec<i16> {
        self.out.samples.borrow_mut().clear();
        self.now += u64::from(cycles);
        self.r.advance(self.now);
        self.out.samples.take()
    }

    pub fn samples(&mut self, control: u8, period: u16) {
        self.word(REG_SAMPLE_PERIOD, period);
        self.set(REG_SAMPLE_CONTROL, control);
    }

    pub fn file(&mut self, file: impl Read + 'static, size: usize) {
        self.r.file(self.now, Box::new(file), size as u64);
    }

    /// Plays data for its whole length and returns the sound.
    pub fn play_file(&mut self, control: u8, period: u16, data: Vec<u8>, cycles: u32) -> Vec<i16> {
        self.samples(control, period);
        let size = data.len();
        self.file(Cursor::new(data), size);
        self.run(cycles)
    }
}

pub fn slot(voice: u8) -> u8 {
    voice * VOICE_STRIDE
}

/// How strong a frequency is in samples.
pub fn amplitude(samples: &[i16], freq: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    for (i, &v) in samples.iter().enumerate() {
        let (sin, cos) = (TAU * freq * i as f64 / f64::from(RATE)).sin_cos();
        re += f64::from(v) * cos;
        im += f64::from(v) * sin;
    }
    2.0 * f64::hypot(re, im) / samples.len() as f64
}

pub fn peak(samples: &[i16]) -> i32 {
    let levels = samples.iter().map(|&v| i32::from(v).abs());
    levels.max().unwrap_or(0)
}

pub fn rises(samples: &[i16]) -> usize {
    samples.windows(2).filter(|w| w[0] <= 0 && w[1] > 0).count()
}

/// The level of samples.
pub fn rms(samples: &[i16]) -> f64 {
    let sum: f64 = samples.iter().map(|&v| f64::from(v) * f64::from(v)).sum();
    (sum / samples.len() as f64).sqrt()
}

pub fn near(got: f64, want: f64, slack: f64) -> bool {
    (got - want).abs() <= slack
}

/// `n` samples of a sine at `freq` Hz, in the given format. A stereo tone is on
/// the left only.
pub fn tone(control: u8, freq: f64, rate: u32, n: u32, top: f64) -> Vec<u8> {
    let mut out = Vec::new();
    let mut put = |v: f64| {
        if control & SAMPLE_16 != 0 {
            out.extend(((v * 32767.0).round() as i16).to_le_bytes());
        } else {
            out.push((128.0 + (v * 127.0).round()) as u8);
        }
    };
    for i in 0..n {
        put(top * (TAU * freq * f64::from(i) / f64::from(rate)).sin());
        if control & SAMPLE_STEREO != 0 {
            put(0.0);
        }
    }
    out
}

/// A file that tells how often it was read, and whether it is closed.
pub struct Watched<R> {
    pub inner: R,
    pub reads: Rc<Cell<u32>>,
    closed: Rc<Cell<u32>>,
}

impl<R> Watched<R> {
    pub fn new(inner: R) -> (Self, Rc<Cell<u32>>) {
        let closed = Rc::new(Cell::new(0));
        let file = Watched {
            inner,
            reads: Rc::default(),
            closed: Rc::clone(&closed),
        };
        (file, closed)
    }
}

impl<R: Read> Read for Watched<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.reads.set(self.reads.get() + 1);
        self.inner.read(out)
    }
}

impl<R: Seek> Seek for Watched<R> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.inner.seek(to)
    }
}

impl<R> Drop for Watched<R> {
    fn drop(&mut self) {
        self.closed.set(self.closed.get() + 1);
    }
}

/// SHA-256 of samples as bytes, low byte first, in hex.
pub fn sha256(samples: &[i16]) -> String {
    let primes = |n: usize| {
        let prime = |c: &u32| {
            (2..*c)
                .take_while(|d| d * d <= *c)
                .all(|d| !c.is_multiple_of(d))
        };
        (2_u32..).filter(prime).take(n)
    };
    // The first 32 bits of the fractions of roots, by whole numbers.
    let root = |p: u32, power: u32| {
        let target = u128::from(p) << (32 * power);
        let (mut low, mut high) = (0_u128, 1_u128 << 37);
        while high - low > 1 {
            let mid = u128::midpoint(low, high);
            if mid.pow(power) <= target {
                low = mid
            } else {
                high = mid
            }
        }
        low as u32
    };
    let k: Vec<u32> = primes(64).map(|p| root(p, 3)).collect();
    let mut h: Vec<u32> = primes(8).map(|p| root(p, 2)).collect();
    let mut data: Vec<u8> = samples.iter().flat_map(|v| v.to_le_bytes()).collect();
    let bits = data.len() as u64 * 8;
    data.push(0x80);
    data.resize((data.len() + 8).next_multiple_of(64) - 8, 0);
    data.extend(bits.to_be_bytes());
    for block in data.as_chunks::<64>().0 {
        let mut w: Vec<u32> = block
            .as_chunks()
            .0
            .iter()
            .map(|b| u32::from_be_bytes(*b))
            .collect();
        for i in 16..64 {
            let (a, b) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
            w.push(
                w[i - 16]
                    .wrapping_add(s0)
                    .wrapping_add(w[i - 7])
                    .wrapping_add(s1),
            );
        }
        let mut v = h.clone();
        for i in 0..64 {
            let (a, e) = (v[0], v[4]);
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choice = (e & v[5]) ^ (!e & v[6]);
            let t1 = [s1, choice, k[i], w[i]]
                .iter()
                .fold(v[7], |t, x| t.wrapping_add(*x));
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & v[1]) ^ (a & v[2]) ^ (v[1] & v[2]);
            v.rotate_right(1);
            v[4] = v[4].wrapping_add(t1);
            v[0] = t1.wrapping_add(s0).wrapping_add(majority);
        }
        for (h, v) in h.iter_mut().zip(v) {
            *h = h.wrapping_add(v);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}
