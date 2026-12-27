//! The memory manager (ADR 0067) is a DMA-style device in the I/O page, modeled
//! on the C64 RAM Expansion Unit. The 6502 stores a main address, a bank and
//! offset, a length, and a command; the host carries the command out before the
//! next instruction and adds no cycles.

use six_cpu::Core;
use six_text::Bank;

use crate::Devices;
use crate::bank::{IO_LAST, ROM_BASE, protected, touches_video};

pub const MM_BASE: u16 = 0x0880;
/// Main address, low then high, as the other words.
pub const MM_MAIN: u16 = 0x0880;
/// Bank offset.
pub const MM_OFF: u16 = 0x0882;
/// Bank 1-3.
pub const MM_BANK: u16 = 0x0884;
pub const MM_LEN: u16 = 0x0885;
/// Command; reads $00 after a run, $FF after a refusal.
pub const MM_CMD: u16 = 0x0887;
/// Fill value.
pub const MM_FILL: u16 = 0x0888;
/// In-bank move destination.
pub const MM_DST: u16 = 0x0889;
/// Destination bank 1-3 for copy.
pub const MM_DBANK: u16 = 0x088b;
pub const MM_LAST: u16 = 0x088b;

/// Main to bank.
pub const MM_STASH: u8 = 0x00;
/// Bank to main.
pub const MM_FETCH: u8 = 0x01;
/// Fill bank.
pub const MM_FILL_BANK: u8 = 0x02;
/// Move within the bank.
pub const MM_MOVE: u8 = 0x03;
/// Bank `MM_BANK` at `MM_OFF` to bank `MM_DBANK` at `MM_DST`.
pub const MM_COPY: u8 = 0x04;

// Block commands and their registers (ADR 0116). A rectangle is MM_ROWS rows of
// MM_LEN bytes; bank 0 as its source is main memory.
/// Main `MM_MAIN` to main `MM_DST`.
pub const MM_MAIN_MOVE: u8 = 0x05;
/// Fill main at `MM_MAIN`.
pub const MM_MAIN_FILL: u8 = 0x06;
/// `MM_BANK` at `MM_OFF` to `MM_DBANK` at `MM_DST`, by rows.
pub const MM_RECT: u8 = 0x07;
/// The same, leaving out bytes equal to `MM_KEY`.
pub const MM_RECT_KEY: u8 = 0x08;

/// Row count.
pub const MM_ROWS: u16 = 0x0860;
/// Source stride.
pub const MM_SSTR: u16 = 0x0861;
/// Destination stride.
pub const MM_DSTR: u16 = 0x0863;
/// The byte `MM_RECT_KEY` leaves out.
pub const MM_KEY: u16 = 0x0865;

/// The packed copy (ADR 0119) reads two 4-bit pixels a byte, the high nibble
/// first, and writes `MM_PAL`'s palette row with each nonzero one.
pub const MM_RECT_PACK: u8 = 0x09;
/// Bits 7-4 palette row, and the two bits below.
pub const MM_PAL: u16 = 0x0866;
/// Start each row at the low nibble.
pub const MM_PAL_LOW: u8 = 0x01;
/// Read right to left.
pub const MM_PAL_LEFT: u8 = 0x02;

pub const MM_OK: u8 = 0x00;
pub const MM_REFUSED: u8 = 0xff;

#[derive(Default)]
pub(crate) struct MemoryManager {
    regs: [u8; (MM_LAST - MM_BASE + 1) as usize],
    rect: [u8; (MM_PAL - MM_ROWS + 1) as usize],
    status: u8,
}

impl MemoryManager {
    pub fn load(&self, addr: u16) -> u8 {
        match addr {
            MM_CMD => self.status,
            MM_ROWS..=MM_PAL => self.rect[usize::from(addr - MM_ROWS)],
            _ => self.regs[usize::from(addr - MM_BASE)],
        }
    }

    fn word(&self, addr: u16) -> usize {
        usize::from(u16::from_le_bytes([self.load(addr), self.load(addr + 1)]))
    }
}

/// An offset in a bank or main memory, which wraps.
fn wrap(at: usize) -> usize {
    at & 0xffff
}

fn read(from: &Bank, at: usize, n: usize) -> Vec<u8> {
    if let Some(plain) = from.get(at..at + n) {
        return plain.to_vec();
    }
    (0..n).map(|i| from[wrap(at + i)]).collect()
}

fn write(to: &mut Bank, at: usize, data: &[u8]) {
    if let Some(plain) = to.get_mut(at..at + data.len()) {
        plain.copy_from_slice(data);
        return;
    }
    for (i, &b) in data.iter().enumerate() {
        to[wrap(at + i)] = b;
    }
}

impl Devices {
    pub(crate) fn mm_store(&mut self, core: &mut Core, addr: u16, value: u8) {
        if let MM_ROWS..=MM_PAL = addr {
            self.mm.rect[usize::from(addr - MM_ROWS)] = value;
            return;
        }
        self.mm.regs[usize::from(addr - MM_BASE)] = value;
        if addr == MM_CMD {
            let done = self.mm_run(core, value);
            self.mm.status = if done.is_some() { MM_OK } else { MM_REFUSED };
        }
    }

    /// Carries out a command, or refuses it.
    fn mm_run(&mut self, core: &mut Core, cmd: u8) -> Option<()> {
        let mm = &self.mm;
        let [main, at, dst, n] = [MM_MAIN, MM_OFF, MM_DST, MM_LEN].map(|reg| mm.word(reg));
        let (bank, other, fill) = (mm.load(MM_BANK), mm.load(MM_DBANK), mm.load(MM_FILL));
        // The bank that is written, and where.
        let (target, to) = match cmd {
            // These two do not use the bank registers.
            MM_MAIN_MOVE => {
                let data = self.read_main(core, main, n);
                self.store_main(core, dst, &data);
                return Some(());
            }
            MM_MAIN_FILL => {
                self.store_main(core, main, &vec![fill; n]);
                return Some(());
            }
            MM_RECT | MM_RECT_KEY | MM_RECT_PACK => return self.mm_rect(core, cmd),
            MM_FETCH => {
                let data = read(self.bank(bank)?, at, n);
                self.store_main(core, main, &data);
                return Some(());
            }
            MM_STASH => {
                let data = self.read_main(core, main, n);
                write(self.bank_mut(bank)?, at, &data);
                (bank, at)
            }
            MM_FILL_BANK => {
                write(self.bank_mut(bank)?, at, &vec![fill; n]);
                (bank, at)
            }
            MM_MOVE | MM_COPY => {
                let target = if cmd == MM_COPY { other } else { bank };
                // Read whole first, so an overlap keeps its source.
                let data = read(self.bank(bank)?, at, n);
                write(self.bank_mut(target)?, dst, &data);
                (target, dst)
            }
            _ => return None,
        };
        if n > 0 && touches_video(target, to, n) {
            self.picture_changed();
        }
        Some(())
    }

    fn read_main(&self, core: &Core, at: usize, n: usize) -> Vec<u8> {
        if !self.high_ram() || at + n <= ROM_BASE.into() {
            return read(&core.memory, at, n);
        }
        let byte = |i| self.main_load(core, wrap(at + i) as u16);
        (0..n).map(byte).collect()
    }

    /// Writes main memory for the memory manager.
    fn store_main(&mut self, core: &mut Core, at: usize, data: &[u8]) {
        // Overlays are copied thousands of times (ADR 0091), and nothing between
        // the I/O page and the ROM needs a look at each byte.
        if at > IO_LAST.into() && at + data.len() <= ROM_BASE.into() && !self.mapper.ram_wrt {
            core.memory[at..at + data.len()].copy_from_slice(data);
            return;
        }
        for (i, &b) in data.iter().enumerate() {
            let addr = wrap(at + i) as u16;
            self.main_store(core, addr, b);
            if !protected(addr) && self.video_store(addr) {
                self.picture_changed();
            }
        }
    }

    /// Copies a rectangle, through a buffer so an overlap keeps its source.
    fn mm_rect(&mut self, core: &Core, cmd: u8) -> Option<()> {
        let mm = &self.mm;
        let [at, dst, width] = [MM_OFF, MM_DST, MM_LEN].map(|reg| mm.word(reg));
        let [from_step, to_step] = [MM_SSTR, MM_DSTR].map(|reg| mm.word(reg));
        let rows = usize::from(mm.load(MM_ROWS));
        let pal = mm.load(MM_PAL);
        let (source, target) = (mm.load(MM_BANK), mm.load(MM_DBANK));
        let key = match cmd {
            MM_RECT_KEY => Some(mm.load(MM_KEY)),
            // An expanded pixel is 0 only when its nibble is.
            MM_RECT_PACK => Some(0),
            _ => None,
        };
        let main;
        let from = match source {
            0 if self.high_ram() => {
                let all = self.read_main(core, 0, core.memory.len());
                main = <Box<Bank>>::try_from(all).ok()?;
                &*main
            }
            0 => &*core.memory,
            bank => self.bank(bank)?,
        };
        let mut data = Vec::with_capacity(rows * width);
        for y in 0..rows {
            let row = at + y * from_step;
            data.extend((0..width).map(|x| match cmd {
                MM_RECT_PACK => packed_pixel(from, row, x, pal),
                _ => from[wrap(row + x)],
            }));
        }
        let to = self.bank_mut(target)?;
        let mut video = false;
        for y in 0..rows {
            let row = wrap(dst + y * to_step);
            for (x, &b) in data[y * width..][..width].iter().enumerate() {
                if key != Some(b) {
                    to[wrap(row + x)] = b;
                }
            }
            video |= width > 0 && touches_video(target, row, width);
        }
        if video {
            self.picture_changed();
        }
        Some(())
    }
}

/// Expands pixel `x` of the packed row at `at`, or returns 0 for a see-through
/// one.
fn packed_pixel(from: &Bank, at: usize, x: usize, pal: u8) -> u8 {
    let first = 2 * at + usize::from(pal & MM_PAL_LOW);
    let nibble = if pal & MM_PAL_LEFT != 0 {
        // Two banks' worth of nibbles more, so that it stays above zero.
        first + 0x4_0000 - x
    } else {
        first + x
    };
    let b = from[wrap(nibble >> 1)];
    let pixel = if nibble & 1 == 0 { b >> 4 } else { b & 0x0f };
    if pixel == 0 { 0 } else { pal & 0xf0 | pixel }
}
