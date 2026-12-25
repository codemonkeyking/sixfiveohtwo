/// Bytes a 16-bit address can reach.
pub const MEMORY_SIZE: usize = 0x10000;

/// Registers, flags, cycles and main memory: all that a device may touch
/// while an instruction runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Core {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub s: u8,
    pub pc: u16,
    pub c: bool,
    pub z: bool,
    pub i: bool,
    pub d: bool,
    pub v: bool,
    pub n: bool,
    pub cycles: u64,
    /// Makes BRK take the interrupt sequence of an NMOS 6502: push PC+2 and
    /// the status with B set, set I, and jump through $FFFE. Off (the
    /// default), BRK is a one-byte stop (ADR 0009).
    pub hardware_brk: bool,
    /// Set by a device store that stopped the processor for a while; a run
    /// clears it (see `RunOptions::halts`).
    pub halted: bool,
    pub memory: Box<[u8; MEMORY_SIZE]>,
}

impl Core {
    /// Returns the state after a reset.
    pub fn new() -> Self {
        Core {
            a: 0,
            x: 0,
            y: 0,
            s: 0xff,
            pc: 0,
            c: false,
            z: false,
            i: false,
            d: false,
            v: false,
            n: false,
            cycles: 0,
            hardware_brk: false,
            halted: false,
            memory: Box::new([0; MEMORY_SIZE]),
        }
    }

    pub(crate) fn add_cycles(&mut self, n: u64) {
        self.cycles = self.cycles.wrapping_add(n);
    }
}

impl Default for Core {
    fn default() -> Self {
        Self::new()
    }
}
