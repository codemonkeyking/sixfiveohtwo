use std::fmt;

use crate::table::{Row, lookup};
use crate::{Bus, Core, Flat};

const GO_LIMIT: u64 = 1_048_576;
const STACK_PAGE: u16 = 0x0100;
const STATUS_B: u8 = 0x10;
const IRQ_CYCLES: u64 = 7;

/// A processor and the bus it is wired to. They are separate fields, so the
/// bus can be given the core while an instruction runs.
#[derive(Clone, Debug)]
pub struct Cpu<B: Bus = Flat> {
    pub core: Core,
    pub bus: B,
}

impl Cpu {
    /// Returns a reset processor with plain memory.
    pub fn new() -> Self {
        Self::with_bus(Flat)
    }
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

/// Why bytes could not be executed or parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Unimplemented(u8),
    Incomplete(&'static str),
    InvalidByte(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Unimplemented(op) => write!(f, "unimplemented opcode ${op:02X}"),
            Error::Incomplete(missing) => f.write_str(missing),
            Error::InvalidByte(token) => write!(f, "invalid byte: {token}"),
        }
    }
}

impl std::error::Error for Error {}

/// Why a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Rts,
    Brk,
    Unknown,
    Break,
    Pause,
    Halt,
    Slice,
    Limit,
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Stop::Rts => "rts",
            Stop::Brk => "brk",
            Stop::Unknown => "unknown",
            Stop::Break => "break",
            Stop::Pause => "pause",
            Stop::Halt => "halt",
            Stop::Slice => "slice",
            Stop::Limit => "limit",
        })
    }
}

/// How a run ended. `opcode` is the one at the stop for a BRK, an unknown
/// opcode, a break and a pause, and 0 otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub opcode: u8,
    pub stop: Stop,
}

impl Outcome {
    fn at(stop: Stop, opcode: u8) -> Self {
        Outcome { opcode, stop }
    }
}

/// Asks before each instruction whether to stop.
pub type Check<'a, B> = &'a mut dyn FnMut(&mut Cpu<B>) -> bool;

/// When a run ends before its program does.
pub struct RunOptions<'a, B: Bus = Flat> {
    /// Instructions before `Stop::Limit`; 0 means 1,048,576.
    pub limit: u64,
    /// Instructions before `Stop::Slice`; 0 means no slice.
    pub slice: u64,
    /// Asks for a `Stop::Halt` after an instruction that set `halted`, so
    /// the host can pace the program. Without it the run goes on.
    pub halts: bool,
    pub break_when: Option<Check<'a, B>>,
    pub pause_when: Option<Check<'a, B>>,
}

impl<B: Bus> Default for RunOptions<'_, B> {
    fn default() -> Self {
        RunOptions {
            limit: 0,
            slice: 0,
            halts: false,
            break_when: None,
            pause_when: None,
        }
    }
}

fn operand_from(copies: &[u8]) -> u16 {
    match *copies {
        [_, lo] => u16::from(lo),
        [_, lo, hi] => u16::from_le_bytes([lo, hi]),
        _ => 0,
    }
}

type Decoded<'a, B> = (&'a [u8], &'static Row<B>);

fn decode<B: Bus>(mut bytes: &[u8]) -> Result<Vec<Decoded<'_, B>>, Error> {
    let mut instructions = Vec::new();
    while let Some(&op) = bytes.first() {
        let row = lookup::<B>(op).ok_or(Error::Unimplemented(op))?;
        let (copies, rest) = bytes
            .split_at_checked(usize::from(row.bytes))
            .ok_or(Error::Incomplete(row.missing))?;
        instructions.push((copies, row));
        bytes = rest;
    }
    Ok(instructions)
}

impl<B: Bus> Cpu<B> {
    /// Returns a reset processor wired to `bus`.
    pub fn with_bus(bus: B) -> Self {
        Cpu {
            core: Core::new(),
            bus,
        }
    }

    pub fn load(&mut self, addr: u16) -> u8 {
        self.bus.load(&mut self.core, addr)
    }

    pub fn store(&mut self, addr: u16, value: u8) {
        B::store(self, addr, value);
    }

    pub(crate) fn push(&mut self, value: u8) {
        self.store(STACK_PAGE + u16::from(self.core.s), value);
        self.core.s = self.core.s.wrapping_sub(1);
    }

    pub(crate) fn pull(&mut self) -> u8 {
        self.core.s = self.core.s.wrapping_add(1);
        self.load(STACK_PAGE + u16::from(self.core.s))
    }

    pub(crate) fn push_word(&mut self, value: u16) {
        let [lo, hi] = value.to_le_bytes();
        self.push(hi);
        self.push(lo);
    }

    pub(crate) fn pull_word(&mut self) -> u16 {
        let lo = self.pull();
        let hi = self.pull();
        u16::from_le_bytes([lo, hi])
    }

    /// Pushes `ret` and `status`, sets I, and loads PC from $FFFE.
    pub(crate) fn interrupt(&mut self, ret: u16, status: u8) {
        self.push_word(ret);
        self.push(status);
        self.core.i = true;
        if B::CMOS {
            self.core.d = false;
        }
        let lo = self.load(0xfffe);
        let hi = self.load(0xffff);
        self.core.pc = u16::from_le_bytes([lo, hi]);
    }

    fn operand_from_memory(&mut self, pc: u16, bytes: u8) -> u16 {
        if bytes < 2 {
            return 0;
        }
        let lo = self.load(pc.wrapping_add(1));
        if bytes == 2 {
            return u16::from(lo);
        }
        let hi = self.load(pc.wrapping_add(2));
        u16::from_le_bytes([lo, hi])
    }

    fn apply(&mut self, row: &Row<B>, operand: u16, pc: u16) {
        (row.execute)(self, operand);
        self.core.add_cycles(u64::from(row.cycles));
        if !row.flow {
            self.core.pc = pc.wrapping_add(u16::from(row.bytes));
        }
    }

    /// Decodes and then runs a byte stream, which it writes to memory at the
    /// program counter. On a decode error the processor is unchanged.
    pub fn execute_bytes(&mut self, bytes: &[u8]) -> Result<(), Error> {
        for (copies, row) in decode::<B>(bytes)? {
            let pc = self.core.pc;
            let mut at = pc;
            for &value in copies {
                self.core.memory[usize::from(at)] = value;
                at = at.wrapping_add(1);
            }
            self.apply(row, operand_from(copies), pc);
        }
        Ok(())
    }

    /// Pushes a return to the program counter and runs from `addr` until then.
    pub fn call_from_memory(&mut self, addr: u16, options: RunOptions<'_, B>) -> Outcome {
        let resume = self.core.pc;
        self.push_word(resume.wrapping_sub(1));
        self.core.pc = addr;
        self.run_from_memory(resume, options)
    }

    /// Runs from the program counter until a return to `resume` or another
    /// `Stop`. An IRQ is taken between instructions and counts as one.
    pub fn run_from_memory(&mut self, resume: u16, mut options: RunOptions<'_, B>) -> Outcome {
        let limit = if options.limit == 0 {
            GO_LIMIT
        } else {
            options.limit
        };
        let mut steps = 0;
        while steps < limit {
            if steps > 0 && self.core.pc == resume {
                return Outcome::at(Stop::Rts, 0);
            }
            // Before the checks, so they see each address once.
            if !self.core.i && self.bus.irq(&mut self.core) {
                let status = self.core.pack_status() & !STATUS_B;
                self.interrupt(self.core.pc, status);
                self.core.add_cycles(IRQ_CYCLES);
                steps += 1;
                continue;
            }
            let pc = self.core.pc;
            if let Some(check) = options.break_when.as_mut()
                && check(self)
            {
                return Outcome::at(Stop::Break, self.load(pc));
            }
            if let Some(check) = options.pause_when.as_mut()
                && check(self)
            {
                return Outcome::at(Stop::Pause, self.load(pc));
            }
            let op = self.load(pc);
            let Some(row) = lookup::<B>(op) else {
                return Outcome::at(Stop::Unknown, op);
            };
            let operand = self.operand_from_memory(pc, row.bytes);
            self.apply(row, operand, pc);
            if op == 0x00 && !self.core.hardware_brk {
                return Outcome::at(Stop::Brk, op);
            }
            steps += 1;
            if self.core.halted {
                self.core.halted = false;
                if options.halts && self.core.pc != resume {
                    return Outcome::at(Stop::Halt, 0);
                }
            }
            if options.slice != 0 && steps >= options.slice {
                if self.core.pc == resume {
                    return Outcome::at(Stop::Rts, 0);
                }
                return Outcome::at(Stop::Slice, 0);
            }
        }
        Outcome::at(Stop::Limit, 0)
    }
}
