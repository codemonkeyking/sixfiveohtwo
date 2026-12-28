//! The interval timer (ADR 0113) counts processor cycles, so runs repeat
//! exactly. A tick falls every period cycles after the start. The timer can
//! raise an IRQ while a tick is unacknowledged and can halt the processor until
//! the next one. `TMR_VEC` is where the ROM IRQ handler jumps.

use six_cpu::Core;

use crate::bank::flag;

/// Bit 0 run, bit 1 IRQ; a store with bit 0 restarts.
pub const TMR_CTL: u16 = 0x0890;
/// Load: $80 when expired; store: acknowledge.
pub const TMR_STAT: u16 = 0x0891;
/// Period in cycles, 0 is 65536.
pub const TMR_PER: u16 = 0x0892;
pub const TMR_PER_H: u16 = 0x0893;
/// Tick count; a load captures `TMR_CNT_H`.
pub const TMR_CNT: u16 = 0x0894;
pub const TMR_CNT_H: u16 = 0x0895;
/// Store: halt until the next tick.
pub const TMR_HALT: u16 = 0x0896;
/// IRQ handler address.
pub const TMR_VEC: u16 = 0x0898;
pub const TMR_VEC_H: u16 = 0x0899;
pub const TMR_LAST: u16 = 0x089f;

const RUN: u8 = 0x01;
const IRQ: u8 = 0x02;

#[derive(Default)]
pub(crate) struct Timer {
    ctl: u8,
    /// As stored.
    period: [u8; 2],
    /// Cycle of the start, and the period in use.
    start: u64,
    every: u64,
    /// Ticks at the stop, and ticks acknowledged.
    stopped: u64,
    acked: u64,
    count_h: u8,
    vector: [u8; 2],
}

impl Timer {
    /// Goes on after the processor's count went on without the program.
    pub fn delay(&mut self, cycles: u64) {
        self.start += cycles;
    }

    fn ticks(&self, core: &Core) -> u64 {
        if self.ctl & RUN == 0 {
            return self.stopped;
        }
        // The monitor puts the operator's cycle count back, which can be before
        // the start.
        core.cycles.saturating_sub(self.start) / self.every
    }

    fn expired(&self, core: &Core) -> bool {
        self.ticks(core) > self.acked
    }

    /// Reports whether the timer holds the IRQ line.
    pub fn irq(&self, core: &Core) -> bool {
        self.ctl == RUN | IRQ && self.expired(core)
    }

    fn control(&mut self, core: &Core, value: u8) {
        if value & RUN != 0 {
            self.every = match u16::from_le_bytes(self.period) {
                0 => 1 << 16,
                period => u64::from(period),
            };
            (self.start, self.acked, self.stopped) = (core.cycles, 0, 0);
        } else {
            self.stopped = self.ticks(core);
        }
        self.ctl = value & (RUN | IRQ);
    }

    /// Skips to the next tick, and always tells the host, so a program whose
    /// frames run late is still paced and shown.
    fn halt(&self, core: &mut Core) {
        if self.ctl & RUN != 0 && !self.expired(core) {
            core.cycles = self.start + (self.ticks(core) + 1) * self.every;
        }
        core.halted = true;
    }

    pub fn load(&mut self, core: &Core, addr: u16) -> u8 {
        match addr {
            TMR_CTL => self.ctl,
            TMR_STAT => flag(self.expired(core)),
            TMR_PER => self.period[0],
            TMR_PER_H => self.period[1],
            TMR_CNT => {
                let [low, high, ..] = self.ticks(core).to_le_bytes();
                self.count_h = high;
                low
            }
            TMR_CNT_H => self.count_h,
            TMR_VEC => self.vector[0],
            TMR_VEC_H => self.vector[1],
            _ => 0,
        }
    }

    pub fn store(&mut self, core: &mut Core, addr: u16, value: u8) {
        match addr {
            TMR_CTL => self.control(core, value),
            TMR_STAT => self.acked = self.ticks(core),
            TMR_PER => self.period[0] = value,
            TMR_PER_H => self.period[1] = value,
            TMR_HALT => self.halt(core),
            TMR_VEC => self.vector[0] = value,
            TMR_VEC_H => self.vector[1] = value,
            _ => {}
        }
    }
}
