//! Code for the 6502 or 65C02, in memory without devices.

use std::collections::BTreeSet;
use std::path::Path;

use six_assemble::{Options, assemble_with, listing};
use six_cpu::{Bus, Core, Cpu, MEMORY_SIZE, RunOptions, Stop};
use six_examples::repository;

/// Programs begin here, and leave their result at `RESULT`, as mcc's do.
pub const ORIGIN: u16 = 0x0a00;
const RESULT: usize = 0x00c4;
/// mcc's soft stack.
const SOFT_STACK: usize = 0x00c0;
const SOFT_STACK_TOP: u16 = 0xd000;

const INSTRUCTIONS: u64 = 100_000_000;

/// What a program costs: the cycles of a run after the first, and the bytes of
/// its work and of the helpers that it calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cost {
    pub cycles: u64,
    pub bytes: usize,
}

/// A program in memory.
pub struct Image {
    memory: Box<[u8; MEMORY_SIZE]>,
    /// Behind its last byte. Its variables follow.
    end: u16,
    run: u16,
    /// Where its instructions are. Between them there can be data, as the
    /// arguments that a call has behind it.
    instructions: BTreeSet<u16>,
    cmos: bool,
}

/// Memory that knows what was read.
struct Watched<const CMOS: bool>(Vec<bool>);

impl<const CMOS: bool> Bus for Watched<CMOS> {
    const CMOS: bool = CMOS;

    fn load(&mut self, core: &mut Core, addr: u16) -> u8 {
        self.0[usize::from(addr)] = true;
        core.memory[usize::from(addr)]
    }
}

impl Image {
    /// Assembles a source that has the label `run`, and `end` behind its last
    /// byte. Paths that begin with "/" are in examples/.
    pub fn new(source: &str, run: &str, end: &str, cmos: bool) -> Result<Self, String> {
        let root = repository().join("examples");
        let options = Options {
            root: Some(&root),
            cmos,
            ..Options::default()
        };
        let mut c = Cpu::new();
        let text = |err: six_assemble::Error| err.to_string();
        assemble_with(&mut c, source.as_bytes(), &options).map_err(text)?;
        let found = listing(source.as_bytes(), Path::new(""), &options).map_err(text)?;
        let at = |name: &str| {
            found
                .labels
                .get(name)
                .copied()
                .ok_or(format!("no label {name}"))
        };
        Ok(Image {
            memory: c.core.memory,
            end: at(end)?,
            run: at(run)?,
            instructions: found.spots.iter().map(|spot| spot.addr).collect(),
            cmos,
        })
    }

    /// The bytes from the origin to the end.
    pub fn bytes(&self) -> &[u8] {
        &self.memory[usize::from(ORIGIN)..usize::from(self.end)]
    }

    /// Runs the program three times and gives its result and what it costs.
    pub fn measure(&self) -> Result<(u16, Cost), String> {
        if self.cmos {
            self.measure_on(Watched::<true>(vec![false; MEMORY_SIZE]))
        } else {
            self.measure_on(Watched::<false>(vec![false; MEMORY_SIZE]))
        }
    }

    fn measure_on<const CMOS: bool>(&self, bus: Watched<CMOS>) -> Result<(u16, Cost), String> {
        let mut c = Cpu::with_bus(bus);
        c.core.memory = self.memory.clone();
        let top = SOFT_STACK_TOP.to_le_bytes();
        c.core.memory[SOFT_STACK..SOFT_STACK + 2].copy_from_slice(&top);
        let mut runs = Vec::new();
        for _ in 0..3 {
            let start = c.core.cycles;
            c.core.a = 0; // the bytes of the arguments
            let limit = RunOptions {
                limit: INSTRUCTIONS,
                ..Default::default()
            };
            let got = c.call_from_memory(self.run, limit);
            if got.stop != Stop::Rts {
                let state = c.core.format_state();
                return Err(format!("{} at ${:02X}: {state}", got.stop, got.opcode));
            }
            let result = [c.core.memory[RESULT], c.core.memory[RESULT + 1]];
            runs.push((u16::from_le_bytes(result), c.core.cycles - start));
        }
        if runs.iter().any(|run| run.0 != runs[0].0) {
            return Err(format!("results that differ: {runs:?}"));
        }
        let cost = Cost {
            cycles: (runs[1].1 + runs[2].1) / 2,
            bytes: self.used(&c.bus.0),
        };
        Ok((runs[0].0, cost))
    }

    /// Counts the bytes that `run` can reach, and those that it has read: its
    /// data, and code behind a jump through a pointer.
    fn used(&self, read: &[bool]) -> usize {
        let mut used = BTreeSet::new();
        let mut open = vec![self.run];
        while let Some(at) = open.pop() {
            if !(ORIGIN..self.end).contains(&at) || used.contains(&at) {
                continue;
            }
            let byte = |n: u16| self.memory[usize::from(at + n)];
            let op = byte(0);
            let end = at + length(op);
            // A call goes on behind the data that follows it.
            let after = self.instructions.range(end..).next();
            let next = after.copied().filter(|_| op == 0x20).unwrap_or(end);
            used.extend(at..next);
            let word = u16::from_le_bytes([byte(1), byte(2)]);
            let near = |offset: u8| end.wrapping_add_signed(i16::from(offset.cast_signed()));
            match op {
                0x4c => open.push(word),
                0x20 => open.extend([word, next]),
                0x80 if self.cmos => open.push(near(byte(1))),
                0x00 | 0x40 | 0x60 | 0x6c | 0x7c => {}
                _ if op & 0x1f == 0x10 => open.extend([near(byte(1)), next]),
                _ if op & 0x0f == 0x0f => open.extend([near(byte(2)), next]),
                _ => open.push(next),
            }
        }
        let read = (ORIGIN..self.end).filter(|&at| read[usize::from(at)]);
        used.extend(read);
        used.len()
    }
}

/// The bytes of an instruction of either processor.
fn length(op: u8) -> u16 {
    match (op, op & 0x1f) {
        (0x20, _) => 3,
        (0x00 | 0x40 | 0x60, _) => 1,
        (_, 0x08 | 0x18 | 0x0a | 0x1a | 0x03 | 0x13 | 0x0b | 0x1b) => 1,
        (_, 0x19 | 0x0c..=0x0f | 0x1c..=0x1f) => 3,
        _ => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cost(body: &str) -> (u16, Cost) {
        let source = format!("* = $0A00\nrun:\n{body}\nend:\n");
        let image = Image::new(&source, "run", "end", false).unwrap();
        image.measure().unwrap()
    }

    #[test]
    fn bytes_are_what_a_program_needs() {
        // Six for the first three lines, and one for the data.
        let (result, got) = cost(" LDA data\n STA $C4\n RTS\n NOP\ndata:\n .byte 7, 8");
        assert_eq!((result, got.bytes, got.cycles), (7, 7, 4 + 3 + 6));
        // A branch that is not taken counts.
        let branch = cost(" LDA #1\n BEQ far\n RTS\n NOP\nfar:\n RTS");
        assert_eq!(branch.1.bytes, 6);
    }

    #[test]
    fn data_behind_a_call_is_not_code() {
        // The routine leaves out the byte behind the call, which looks like a
        // JMP.
        let skip = "skip:\n PLA\n CLC\n ADC #1\n TAX\n PLA\n ADC #0\n PHA\n TXA\n PHA\n RTS";
        let body = format!(" JSR skip\n .byte $4C\n LDA #1\n STA $C4\n RTS\n{skip}");
        let (result, got) = cost(&body);
        assert_eq!((result, got.bytes), (1, 3 + 1 + 2 + 2 + 1 + 12));
    }

    #[test]
    fn a_program_that_fails_has_no_cost() {
        let image = |body: &str| {
            let source = format!("* = $0A00\nrun:\n {body}\nend:\n");
            Image::new(&source, "run", "end", false)
        };
        let err = image("BRK").unwrap().measure().unwrap_err();
        assert!(err.starts_with("brk at $00"), "{err}");
        let err = image("INC $C4\n RTS").unwrap().measure().unwrap_err();
        assert!(err.starts_with("results that differ"), "{err}");
        assert_eq!(image("STZ $10").err().unwrap(), "unknown mnemonic: STZ");
        let lost = Image::new("run:\n RTS\n", "run", "end", false).err();
        assert_eq!(lost.unwrap(), "no label end");
    }
}
