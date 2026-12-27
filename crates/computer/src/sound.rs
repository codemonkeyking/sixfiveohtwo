//! The sound device (ADR 0121) is three voices with an envelope each, a filter
//! and a volume. A voice's registers fill a 16-byte slot, and the shared ones
//! follow. The sample channel (ADR 0122) plays recorded sound. This side keeps
//! the registers and reports stores; `six_sound` makes the samples.

use std::io::Read;

use six_clock::DEFAULT_HZ;
use six_cpu::Core;
use six_sound::*;

use crate::Devices;
use crate::bank::{HighRam, main_byte};
use crate::filedev::FileDev;

/// Voice 1's control register: gate, sync, ring modulation, test and the
/// waveform. The others follow as `six_sound` numbers them.
pub const SND_CTL: u16 = 0x0900;
pub const SND_LAST: u16 = SND_CTL + REGISTERS as u16 - 1;

/// Run, 16-bit, stereo; bit 7 reads 1 while samples are left.
pub const SMP_CTL: u16 = snd(REG_SAMPLE_CONTROL);
/// Of a sample, in 1/256 cycles.
pub const SMP_PER: u16 = snd(REG_SAMPLE_PERIOD);
/// Block in main memory.
pub const SMP_PTR: u16 = snd(REG_SAMPLE_BLOCK);
pub const SMP_LEN: u16 = snd(REG_SAMPLE_LENGTH);
/// Store: run a command; load: $00, or $FF when refused.
pub const SMP_CMD: u16 = snd(REG_SAMPLE_COMMAND);
/// Block bytes queued; a load captures the high byte.
pub const SMP_LEFT: u16 = snd(REG_SAMPLE_LEFT);
/// Open file to take over.
pub const SMP_HAND: u16 = snd(REG_SAMPLE_HANDLE);
/// Bytes of it to play, 4 bytes.
pub const SMP_SIZE: u16 = snd(REG_SAMPLE_SIZE);

/// The address of a sound register.
pub const fn snd(reg: u8) -> u16 {
    SND_CTL + reg as u16
}

/// Hears each store to a sound register at its cycle, with the register counted
/// from `SND_CTL`, each reset to the power-on values, and what the sample
/// channel is given. It drops a file once it is over.
pub trait SoundSink {
    fn store(&mut self, cycle: u64, reg: u8, value: u8);
    fn reset(&mut self, cycle: u64);
    fn queue(&mut self, cycle: u64, block: &[u8]);
    fn file(&mut self, cycle: u64, file: Box<dyn Read>, size: u64);
}

impl SoundSink for Renderer {
    fn store(&mut self, cycle: u64, reg: u8, value: u8) {
        Renderer::store(self, cycle, reg, value);
    }

    fn reset(&mut self, cycle: u64) {
        Renderer::reset(self, cycle);
    }

    fn queue(&mut self, cycle: u64, block: &[u8]) {
        Renderer::queue(self, cycle, block);
    }

    fn file(&mut self, cycle: u64, file: Box<dyn Read>, size: u64) {
        Renderer::file(self, cycle, file, size);
    }
}

pub(crate) struct SoundDevice {
    regs: [u8; REGISTERS],
    pub sink: Option<Box<dyn SoundSink>>,
    samples: Timeline,
    /// As `SMP_LEFT` was last loaded.
    left_h: u8,
}

impl SoundDevice {
    pub fn new() -> Self {
        SoundDevice {
            regs: power_on(),
            sink: None,
            samples: Timeline::default(),
            left_h: 0,
        }
    }

    /// Silences the voices and puts the registers back to their power-on
    /// values.
    pub fn reset(&mut self, core: &Core) {
        self.regs = power_on();
        self.samples.clear(core.cycles);
        self.samples.set(core.cycles, 0, 0);
        if let Some(sink) = &mut self.sink {
            sink.reset(core.cycles);
        }
    }

    pub fn load(&mut self, core: &Core, addr: u16) -> u8 {
        let reg = (addr - SND_CTL) as u8;
        let value = self.regs[usize::from(reg)];
        match reg {
            REG_SAMPLE_CONTROL if self.samples.busy(core.cycles) => value | SAMPLE_BUSY,
            REG_SAMPLE_LEFT => {
                let [low, high, ..] = self.samples.left(core.cycles).to_le_bytes();
                self.left_h = high;
                low
            }
            REG_SAMPLE_LEFT_H => self.left_h,
            _ => value,
        }
    }

    /// Changes a register that is no command.
    fn set(&mut self, core: &Core, reg: u8, value: u8) {
        let value = value & mask(reg);
        self.regs[usize::from(reg)] = value;
        if let REG_SAMPLE_CONTROL | REG_SAMPLE_PERIOD | REG_SAMPLE_PERIOD_H = reg {
            let control = self.regs[usize::from(REG_SAMPLE_CONTROL)];
            let period = self.word(REG_SAMPLE_PERIOD);
            self.samples.set(core.cycles, control, period);
        }
        if let Some(sink) = &mut self.sink {
            sink.store(core.cycles, reg, value);
        }
    }

    fn word(&self, reg: u8) -> u16 {
        let at = usize::from(reg);
        u16::from_le_bytes([self.regs[at], self.regs[at + 1]])
    }

    /// Copies the block at `SMP_PTR` into the device's queue, if there is room
    /// and no file plays.
    fn queue(&mut self, core: &Core, high: Option<&HighRam>) -> Option<()> {
        let (now, n) = (core.cycles, self.word(REG_SAMPLE_LENGTH));
        let queued = self.samples.left(now) + u64::from(n);
        if self.samples.playing(now) || queued > SAMPLE_QUEUE as u64 {
            return None;
        }
        self.samples.add(now, u64::from(n));
        let from = self.word(REG_SAMPLE_BLOCK);
        if let Some(sink) = &mut self.sink {
            let byte = |i: u16| main_byte(core, high, from.wrapping_add(i));
            let block: Vec<u8> = (0..n).map(byte).collect();
            sink.queue(now, &block);
        }
        Some(())
    }

    fn clear(&mut self, core: &Core) {
        self.samples.clear(core.cycles);
        if let Some(sink) = &mut self.sink {
            sink.store(core.cycles, REG_SAMPLE_COMMAND, SAMPLE_CLEAR);
        }
    }

    /// Plays a file that needs no more help from the program. With nobody to
    /// hear it, it closes at once.
    fn start(&mut self, core: &Core, file: Box<dyn Read>, size: u64) {
        self.samples.file(core.cycles, size);
        if let Some(sink) = &mut self.sink {
            sink.file(core.cycles, file, size);
        }
    }

    /// Takes the open file `SMP_HAND` from the file device.
    fn play_file(&mut self, core: &Core, files: Option<&mut Box<dyn FileDev>>) -> Option<()> {
        let handle = self.regs[usize::from(REG_SAMPLE_HANDLE)];
        let (file, left) = files?.take(handle).ok()?;
        let [low, high] = [REG_SAMPLE_SIZE, REG_SAMPLE_SIZE + 2].map(|reg| self.word(reg));
        let asked = u64::from(low) | u64::from(high) << 16;
        self.start(core, Box::new(file), left.min(asked));
        Some(())
    }

    /// Takes the open file `SMP_HAND` and plays it from its first frame, with
    /// the format and the period it needs (ADR 0126). A file it refuses is
    /// closed.
    fn play_mp3(&mut self, core: &Core, files: Option<&mut Box<dyn FileDev>>) -> Option<()> {
        let handle = self.regs[usize::from(REG_SAMPLE_HANDLE)];
        let (file, _) = files?.take(handle).ok()?;
        let mp3 = Mp3::open(file).ok()?;
        let period = DEFAULT_HZ as u64 * PERIOD_ONE / u64::from(mp3.rate());
        let [low, high, ..] = period.to_le_bytes();
        self.set(core, REG_SAMPLE_PERIOD, low);
        self.set(core, REG_SAMPLE_PERIOD_H, high);
        let format = SAMPLE_RUN | SAMPLE_16 | SAMPLE_STEREO;
        self.set(core, REG_SAMPLE_CONTROL, format);
        let size = mp3.size();
        self.start(core, Box::new(mp3), size);
        Some(())
    }
}

impl Devices {
    pub(crate) fn sound_store(&mut self, core: &Core, addr: u16, value: u8) {
        let reg = (addr - SND_CTL) as u8;
        if mask(reg) == 0 {
            return;
        }
        if reg != REG_SAMPLE_COMMAND {
            self.sound.set(core, reg, value);
            return;
        }
        let files = self.files.host.as_mut();
        let done = match value {
            SAMPLE_PUT => {
                let high = self.mapper.high_rd.then_some(&*self.high);
                self.sound.queue(core, high)
            }
            SAMPLE_CLEAR => {
                self.sound.clear(core);
                Some(())
            }
            SAMPLE_FILE => self.sound.play_file(core, files),
            SAMPLE_MP3 => self.sound.play_mp3(core, files),
            _ => None,
        };
        self.sound.regs[usize::from(reg)] = if done.is_some() { 0 } else { 0xff };
    }
}
