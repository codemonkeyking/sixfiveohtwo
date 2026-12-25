//! Hears notes in the stores to the sound device, and builds `.wav` files, for
//! tests. It is the Rust version of the Go package `internal/soundtest`.

use std::f64::consts::TAU;

use go65_sound::*;

/// A voice's gate being on, with a waveform and a pitch. It ends when the gate
/// does, though its release sounds on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    /// Cycle.
    pub start: u64,
    /// Cycle, 0 while the note is held.
    pub end: u64,
    /// When it started.
    pub period: u16,
}

/// Collects each voice's notes.
pub struct Ear {
    pub notes: [Vec<Note>; VOICES],
    pub on: [bool; VOICES],
    regs: [u8; REGISTERS],
}

impl Ear {
    pub fn new() -> Self {
        Ear {
            notes: Default::default(),
            on: [false; VOICES],
            regs: [0; REGISTERS],
        }
    }

    /// Hears a register change.
    pub fn store(&mut self, cycle: u64, reg: u8, value: u8) {
        self.regs[usize::from(reg)] = value;
        let voice = usize::from(reg / VOICE_STRIDE);
        if voice >= VOICES {
            return;
        }
        let slot = &self.regs[voice * usize::from(VOICE_STRIDE)..];
        let at = |reg: u8| slot[usize::from(reg)];
        let period = u16::from_le_bytes([at(REG_PERIOD), at(REG_PERIOD_H)]);
        let control = at(REG_CONTROL);
        let on = control & GATE != 0 && control & WAVES != 0;
        if self.on[voice] && !on {
            self.end(cycle, voice);
        } else if !self.on[voice] && on && period >= 2 && reg % VOICE_STRIDE == REG_CONTROL {
            self.on[voice] = true;
            self.notes[voice].push(Note {
                start: cycle,
                end: 0,
                period,
            });
        }
    }

    fn end(&mut self, cycle: u64, voice: usize) {
        self.on[voice] = false;
        if let Some(note) = self.notes[voice].last_mut() {
            note.end = cycle;
        }
    }

    /// Hears the device go silent.
    pub fn reset(&mut self, cycle: u64) {
        for voice in 0..VOICES {
            if self.on[voice] {
                self.end(cycle, voice);
            }
        }
        self.regs = power_on();
    }
}

impl Default for Ear {
    fn default() -> Self {
        Self::new()
    }
}

/// Describes a `.wav` file. The default is a plain PCM file without sound.
#[derive(Clone, Debug)]
pub struct WavFile {
    pub rate: u32,
    pub bits: u16,
    pub channels: u16,
    /// 1 is PCM.
    pub format: u16,
    /// Goes ahead of the data chunk.
    pub before: Vec<u8>,
    /// Goes behind it.
    pub after: Vec<u8>,
    /// Added to the size of the data in the header.
    pub claim: i32,
    pub data: Vec<u8>,
}

impl Default for WavFile {
    fn default() -> Self {
        WavFile {
            rate: 44100,
            bits: 16,
            channels: 1,
            format: 1,
            before: Vec::new(),
            after: Vec::new(),
            claim: 0,
            data: Vec::new(),
        }
    }
}

/// A chunk of a `.wav` file, padded to an even length. It claims `claim` bytes
/// more than it has.
fn claiming(id: &str, data: &[u8], claim: i32) -> Vec<u8> {
    let mut out = id.as_bytes().to_vec();
    out.extend((data.len() as u32).wrapping_add_signed(claim).to_le_bytes());
    out.extend(data);
    out.resize(out.len().next_multiple_of(2), 0);
    out
}

/// A chunk of a `.wav` file, padded to an even length.
pub fn chunk(id: &str, data: &[u8]) -> Vec<u8> {
    claiming(id, data, 0)
}

impl WavFile {
    /// The whole file.
    pub fn bytes(&self) -> Vec<u8> {
        let frame = self.channels * self.bits / 8;
        let mut format = Vec::new();
        format.extend(self.format.to_le_bytes());
        format.extend(self.channels.to_le_bytes());
        format.extend(self.rate.to_le_bytes());
        format.extend((self.rate * u32::from(frame)).to_le_bytes());
        format.extend(frame.to_le_bytes());
        format.extend(self.bits.to_le_bytes());
        let body = [
            b"WAVE".to_vec(),
            chunk("fmt ", &format),
            self.before.clone(),
            claiming("data", &self.data, self.claim),
            self.after.clone(),
        ];
        chunk("RIFF", &body.concat())
    }

    /// Fills the data with a sine of `freq` Hz for a number of samples, on
    /// every channel, at a level from 0 to 1.
    pub fn tone(mut self, freq: f64, level: f64, samples: u32) -> Self {
        self.data.clear();
        for i in 0..samples {
            let v = level * (TAU * freq * f64::from(i) / f64::from(self.rate)).sin();
            for _ in 0..self.channels {
                if self.bits == 16 {
                    let sample = (v * 32767.0).round() as i16;
                    self.data.extend(sample.to_le_bytes());
                } else {
                    self.data.push((128.0 + (v * 127.0).round()) as u8);
                }
            }
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ear_hears_notes() {
        let mut e = Ear::default();
        let period = |e: &mut Ear, cycle, slot, p: u16| {
            let [lo, hi] = p.to_le_bytes();
            e.store(cycle, slot + REG_PERIOD, lo);
            e.store(cycle, slot + REG_PERIOD_H, hi);
        };
        e.store(0, REG_CONTROL, PULSE | GATE); // no period yet
        assert!(!e.on[0]);
        e.store(1, REG_CONTROL, 0);
        period(&mut e, 5, 0, 2325);
        e.store(10, REG_CONTROL, PULSE | GATE);
        e.store(20, REG_CONTROL, PULSE | GATE); // no edge
        period(&mut e, 25, 0x20, 500);
        e.store(30, 0x20, NOISE | GATE);
        e.store(40, REG_CONTROL, PULSE);
        e.store(46, REG_CONTROL, PULSE | GATE); // the note again
        assert_eq!(e.on, [true, false, true]);
        e.store(50, REG_CONTROL, GATE); // no waveform
        e.store(55, REG_VOLUME, 3);
        e.reset(60);
        let note = |start, end, period| Note { start, end, period };
        assert_eq!(e.notes[0], [note(10, 40, 2325), note(46, 50, 2325)]);
        assert_eq!(e.notes[1], []);
        assert_eq!(e.notes[2], [note(30, 60, 500)]);
        // The registers were reset too, so a gate alone is no note.
        e.store(70, REG_CONTROL, PULSE | GATE);
        assert_eq!(e.on, [false; 3]);
    }

    #[test]
    fn a_wav_file_has_its_chunks() {
        let file = WavFile {
            before: chunk("LIST", b"abc"),
            claim: 5,
            ..WavFile::default()
        };
        let b = file.tone(11025.0, 1.0, 4).bytes();
        assert_eq!(b.len(), 8 + 4 + 24 + 12 + 16);
        assert_eq!((&b[..4], &b[8..16]), (&b"RIFF"[..], &b"WAVEfmt "[..]));
        assert_eq!(b[4..8], 56_u32.to_le_bytes());
        assert_eq!(b[36..48], *b"LIST\x03\0\0\0abc\0");
        assert_eq!(b[48..56], *b"data\x0d\0\0\0");
        assert_eq!(b[56..], [0, 0, 0xff, 0x7f, 0, 0, 0x01, 0x80]);
        let eight = WavFile {
            bits: 8,
            channels: 2,
            ..WavFile::default()
        };
        let eight = eight.tone(11025.0, 1.0, 2);
        assert_eq!(eight.data, [128, 128, 255, 255]);
    }
}
