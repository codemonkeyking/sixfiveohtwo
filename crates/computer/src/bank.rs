//! The I/O page $0800-$09FF holds the soft switches at their IIe low bytes,
//! BANKSEL, the memory manager, and the devices. $D000-$FFFF is ROM: processor
//! stores there are ignored (ADR 0105).
//!
//! Three aux banks hold video memory (ADR 0067): bank 1 is the text bank
//! (glyphs, colors, palette), bank 2 hires page 1, bank 3 hires page 2. BANKSEL
//! bits 1-0 pick the bank the $2000-$9FFF window reaches while RAMRD or RAMWRT
//! is on, and bit 2 its high 32KiB half. PAGE2 picks the hires page that is
//! shown.

use six_text::{Bank, PALETTE_BASE, PALETTE_BYTES, TEXT_BASE};
use six_video::{PAGE_BYTES, WINDOW_BASE, WINDOW_LAST};

use crate::Devices;
use crate::filedev::{FILE_BASE, FILE_LAST};
use crate::mm::{MM_BASE, MM_LAST, MM_PAL, MM_ROWS};
use crate::pad::{JOY_STK, PAD_LAST};
use crate::rtc::{RTC_LAST, RTC_SNAP};
use crate::sound::{SND_CTL, SND_LAST};
use crate::stdio::{STD_PUT, STD_STAT};
use crate::timer::{TMR_CTL, TMR_LAST};

pub const IO_BASE: u16 = 0x0800;
pub const IO_LAST: u16 = 0x09ff;
pub const ROM_BASE: u16 = 0xd000;
pub const RAM_RD_OFF: u16 = 0x0802;
pub const RAM_RD_ON: u16 = 0x0803;
pub const RAM_WRT_OFF: u16 = 0x0804;
pub const RAM_WRT_ON: u16 = 0x0805;
pub const PAGE_1: u16 = 0x0854;
pub const PAGE_2: u16 = 0x0855;
pub const RAM_RD_STAT: u16 = 0x0813;
pub const RAM_WRT_STAT: u16 = 0x0814;
pub const PAGE_2_STAT: u16 = 0x081c;
pub const BANK_SEL: u16 = 0x0870;

// The numbers of the aux banks.
pub const TEXT_BANK: u8 = 1;
pub const HIRES_1: u8 = 2;
pub const HIRES_2: u8 = 3;
/// BANKSEL after create: hires page 1, low half.
pub const BANK_SEL_RESET: u8 = 0x02;

/// The zero-page address of the display mode.
const VIDEO_MODE: u16 = 0x28;

pub(crate) fn flag(on: bool) -> u8 {
    if on { 0x80 } else { 0 }
}

/// The switches and the aux banks.
pub(crate) struct Mapper {
    pub ram_rd: bool,
    pub ram_wrt: bool,
    pub page_2: bool,
    pub bank_sel: u8,
}

impl Mapper {
    pub fn new() -> Self {
        Mapper {
            ram_rd: false,
            ram_wrt: false,
            page_2: false,
            bank_sel: BANK_SEL_RESET,
        }
    }

    /// Maps a $2000-$9FFF address to the BANKSEL bank and offset.
    fn window(&self, addr: u16) -> Option<(u8, usize)> {
        let bank = self.bank_sel & 3;
        if !(WINDOW_BASE..=WINDOW_LAST).contains(&addr) || bank == 0 {
            return None;
        }
        let high = if self.bank_sel & 4 != 0 {
            PAGE_BYTES
        } else {
            0
        };
        Some((bank, usize::from(addr - WINDOW_BASE) + high))
    }
}

impl Devices {
    /// Aux bank `n` (1-3), or `None` for any other `n`.
    pub fn bank(&self, n: u8) -> Option<&Bank> {
        self.banks.get(usize::from(n).wrapping_sub(1)).map(|b| &**b)
    }

    pub fn bank_mut(&mut self, n: u8) -> Option<&mut Bank> {
        let bank = self.banks.get_mut(usize::from(n).wrapping_sub(1));
        bank.map(|b| &mut **b)
    }

    pub fn text(&self) -> &Bank {
        &self.banks[0]
    }

    pub fn text_mut(&mut self) -> &mut Bank {
        &mut self.banks[0]
    }

    /// The hires bank PAGE2 shows: 2 when off, 3 when on.
    pub fn shown_bank(&self) -> u8 {
        if self.mapper.page_2 { HIRES_2 } else { HIRES_1 }
    }

    /// The hires bank PAGE2 shows.
    pub fn shown(&self) -> &Bank {
        &self.banks[usize::from(self.shown_bank()) - 1]
    }

    /// The hires bank PAGE2 does not show. The display blends the shown bank
    /// over it by palette alpha (ADR 0070).
    pub fn other(&self) -> &Bank {
        &self.banks[usize::from(HIRES_1 + HIRES_2 - self.shown_bank()) - 1]
    }

    /// The current BANKSEL value.
    pub fn bank_select(&self) -> u8 {
        self.mapper.bank_sel
    }

    /// The value of a switch's status or BANKSEL.
    pub(crate) fn switch_load(&self, addr: u16) -> Option<u8> {
        Some(match addr {
            RAM_RD_STAT => flag(self.mapper.ram_rd),
            RAM_WRT_STAT => flag(self.mapper.ram_wrt),
            PAGE_2_STAT => flag(self.mapper.page_2),
            BANK_SEL => self.mapper.bank_sel,
            _ => return None,
        })
    }

    /// Throws a switch, and reports whether the address is one.
    pub(crate) fn switch_store(&mut self, addr: u16, value: u8) -> bool {
        match addr {
            RAM_RD_OFF | RAM_RD_ON => self.mapper.ram_rd = addr == RAM_RD_ON,
            RAM_WRT_OFF | RAM_WRT_ON => self.mapper.ram_wrt = addr == RAM_WRT_ON,
            PAGE_1 | PAGE_2 => self.mapper.page_2 = addr == PAGE_2,
            BANK_SEL => self.mapper.bank_sel = value,
            _ => return false,
        }
        true
    }

    pub(crate) fn window_load(&self, addr: u16) -> Option<u8> {
        let (bank, at) = self.mapper.window(addr).filter(|_| self.mapper.ram_rd)?;
        Some(self.banks[usize::from(bank) - 1][at])
    }

    pub(crate) fn window_store(&mut self, addr: u16, value: u8) -> bool {
        let window = self.mapper.window(addr).filter(|_| self.mapper.ram_wrt);
        if let Some((bank, at)) = window {
            self.banks[usize::from(bank) - 1][at] = value;
        }
        window.is_some()
    }

    /// Reports whether the processor store just made at `addr` changed the
    /// picture: the mode byte, PAGE2, or a window store into the text page, the
    /// palette, or either hires page.
    pub(crate) fn video_store(&self, addr: u16) -> bool {
        if matches!(addr, VIDEO_MODE | PAGE_1 | PAGE_2) {
            return true;
        }
        let window = self.mapper.window(addr).filter(|_| self.mapper.ram_wrt);
        window.is_some_and(|(bank, at)| touches_video(bank, at, 1))
    }
}

/// Reports whether `n` bytes from `at` in a bank change the picture. Either
/// hires bank counts: the one that is not shown can show through the shown one
/// by palette alpha.
pub(crate) fn touches_video(bank: u8, at: usize, n: usize) -> bool {
    if bank != TEXT_BANK {
        return bank == HIRES_1 || bank == HIRES_2;
    }
    let end = at + n;
    end > TEXT_BASE && at < PALETTE_BASE + PALETTE_BYTES || end > 0x10000
}

/// Reports whether `addr` is a soft-switch or BANKSEL store address.
pub fn is_switch(addr: u16) -> bool {
    matches!(addr, RAM_RD_OFF..=RAM_WRT_ON | PAGE_1 | PAGE_2 | BANK_SEL)
}

/// Reports whether `addr` is a memory-manager, timer, sound, standard-I/O,
/// file, clock, or joystick and mouse register.
pub fn is_device(addr: u16) -> bool {
    matches!(
        addr,
        MM_BASE..=MM_LAST
            | MM_ROWS..=MM_PAL
            | TMR_CTL..=TMR_LAST
            | SND_CTL..=SND_LAST
            | STD_STAT
            | STD_PUT
            | RTC_SNAP..=RTC_LAST
            | FILE_BASE..=FILE_LAST
            | JOY_STK..=PAD_LAST
    )
}

/// Reports whether `addr` is in the I/O page ($0800-$09FF) or ROM
/// ($D000-$FFFF), where loaders refuse to write and bulk copies drop bytes.
pub fn protected(addr: u16) -> bool {
    matches!(addr, IO_BASE..=IO_LAST | ROM_BASE..)
}

/// The first address in the I/O page or ROM that writing `n` bytes from `start`
/// would touch, wrapping at 16 bits.
pub fn first_firmware(start: u16, n: usize) -> Option<u16> {
    let mut addrs = (0..n).map(|i| start.wrapping_add(i as u16));
    addrs.find(|&addr| protected(addr))
}

/// The first I/O-page or ROM address whose byte differs between two memories.
pub fn first_firmware_change(before: &Bank, after: &Bank) -> Option<u16> {
    (IO_BASE..=0xffff).find(|&addr| {
        let at = usize::from(addr);
        protected(addr) && before[at] != after[at]
    })
}
