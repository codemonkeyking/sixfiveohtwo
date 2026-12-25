//! The device's registers (ADR 0121), counted from its first address. Each
//! voice has a slot of `VOICE_STRIDE` bytes, and the shared registers follow.

pub const VOICES: usize = 3;
pub const VOICE_STRIDE: u8 = 0x10;

/// In a voice's slot, as the next five.
pub const REG_CONTROL: u8 = 0x00;
/// Pulse width in 1/256 of a wave.
pub const REG_DUTY: u8 = 0x01;
/// Of a wave, in cycles, low byte first.
pub const REG_PERIOD: u8 = 0x02;
pub const REG_PERIOD_H: u8 = 0x03;
/// Attack in the high four bits, decay in the low.
pub const REG_ATTACK: u8 = 0x04;
/// Sustain in the high four bits, release in the low.
pub const REG_SUSTAIN: u8 = 0x05;
pub const REG_VOLUME: u8 = 0x30;
pub const REG_FILTER: u8 = 0x31;
/// Period of the cutoff frequency, low byte first.
pub const REG_CUTOFF: u8 = 0x32;
pub const REG_CUTOFF_H: u8 = 0x33;
pub const REG_RESONANT: u8 = 0x34;
/// How long it rings in the high four bits, how loud in the low.
pub const REG_ROOM: u8 = 0x35;

// The sample channel (ADR 0122).
pub const REG_SAMPLE_CONTROL: u8 = 0x40;
pub const REG_SAMPLE_VOLUME: u8 = 0x41;
/// Of a sample, in 1/`PERIOD_ONE` cycles, low byte first.
pub const REG_SAMPLE_PERIOD: u8 = 0x42;
pub const REG_SAMPLE_PERIOD_H: u8 = 0x43;
/// Address of a block in main memory.
pub const REG_SAMPLE_BLOCK: u8 = 0x44;
/// Of the block.
pub const REG_SAMPLE_LENGTH: u8 = 0x46;
pub const REG_SAMPLE_COMMAND: u8 = 0x48;
/// Bytes of the blocks still queued.
pub const REG_SAMPLE_LEFT: u8 = 0x49;
pub const REG_SAMPLE_LEFT_H: u8 = 0x4a;
pub const REG_SAMPLE_HANDLE: u8 = 0x4b;
/// Of the file, four bytes.
pub const REG_SAMPLE_SIZE: u8 = 0x4c;
pub const REGISTERS: usize = 0x50;

// Sample control bits.
pub const SAMPLE_RUN: u8 = 0x01;
pub const SAMPLE_16: u8 = 0x02;
pub const SAMPLE_STEREO: u8 = 0x04;
/// Reads 1 while samples are left.
pub const SAMPLE_BUSY: u8 = 0x80;

// Sample commands.
/// Queue a block.
pub const SAMPLE_PUT: u8 = 1;
/// Drop everything.
pub const SAMPLE_CLEAR: u8 = 2;
/// Play an open file.
pub const SAMPLE_FILE: u8 = 3;
/// Play an open MP3 file (ADR 0126).
pub const SAMPLE_MP3: u8 = 4;

/// How many bytes of blocks the device holds.
pub const SAMPLE_QUEUE: usize = 8192;
/// A cycle in the units of a sample period.
pub const PERIOD_ONE: u64 = 256;

// Control bits.
pub const GATE: u8 = 0x01;
pub const SYNC: u8 = 0x02;
pub const RING: u8 = 0x04;
pub const TEST: u8 = 0x08;
pub const TRIANGLE: u8 = 0x10;
pub const SAWTOOTH: u8 = 0x20;
pub const PULSE: u8 = 0x40;
pub const NOISE: u8 = 0x80;
pub const WAVES: u8 = TRIANGLE | SAWTOOTH | PULSE | NOISE;

// Filter bits. The low three send voices 1 to 3 through the filter.
/// Sends the sample channel.
pub const FILTER_SAMPLES: u8 = 0x08;
pub const LOW_PASS: u8 = 0x10;
pub const BAND_PASS: u8 = 0x20;
pub const HIGH_PASS: u8 = 0x40;
pub const MUTE_3: u8 = 0x80;

/// The bits a register keeps: none for an unused address.
pub fn mask(reg: u8) -> u8 {
    match reg {
        0..0x30 if reg % VOICE_STRIDE <= REG_SUSTAIN => 0xff,
        REG_VOLUME | REG_RESONANT | REG_SAMPLE_VOLUME => 0x0f,
        REG_FILTER | REG_CUTOFF | REG_CUTOFF_H | REG_ROOM => 0xff,
        REG_SAMPLE_CONTROL => SAMPLE_RUN | SAMPLE_16 | SAMPLE_STEREO,
        REG_SAMPLE_LEFT | REG_SAMPLE_LEFT_H => 0,
        REG_SAMPLE_PERIOD..0x50 => 0xff,
        _ => 0,
    }
}

/// What the registers hold at reset. A period and a control store are enough
/// to hear a square wave.
pub fn power_on() -> [u8; REGISTERS] {
    let mut regs = [0; REGISTERS];
    for voice in regs.chunks_mut(usize::from(VOICE_STRIDE)).take(VOICES) {
        voice[usize::from(REG_DUTY)] = 0x80;
        voice[usize::from(REG_SUSTAIN)] = 0xf0;
    }
    regs[usize::from(REG_VOLUME)] = 0x0f;
    regs[usize::from(REG_SAMPLE_VOLUME)] = 0x0f;
    regs
}

/// Two registers, low byte first.
pub(crate) fn word(regs: &[u8], reg: u8) -> u16 {
    let at = usize::from(reg);
    u16::from_le_bytes([regs[at], regs[at + 1]])
}
