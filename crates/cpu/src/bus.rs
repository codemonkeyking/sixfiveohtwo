use crate::Core;

/// What the processor sees behind its addresses. The defaults are plain
/// memory and an IRQ line that nothing holds.
///
/// Each method gets the core, so a device can read or change the cycle
/// total, `halted` and main memory in the middle of an instruction. At that
/// point the program counter is still at the instruction (unless it jumps)
/// and the instruction's base cycles are not yet counted.
pub trait Bus: Sized + 'static {
    fn load(&mut self, core: &mut Core, addr: u16) -> u8 {
        core.memory[usize::from(addr)]
    }

    fn store(&mut self, core: &mut Core, addr: u16, value: u8) {
        core.memory[usize::from(addr)] = value;
    }

    /// Reports whether a device holds the IRQ line. A run asks before each
    /// instruction while I is clear (ADR 0113).
    fn irq(&mut self, _core: &mut Core) -> bool {
        false
    }
}

/// Plain memory without devices.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flat;

impl Bus for Flat {}
