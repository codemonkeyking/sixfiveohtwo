//! Branches that grow: `JEQ label` is a `BEQ` when that reaches, and else a `BNE`
//! over a `JMP` (ADR 0172). For the 65C02, `JRA label` is a `BRA` when that is as
//! fast as a `JMP`, and else that (ADR 0206).

use crate::Error;
use crate::encode::{Labels, name_in, parse_value, reach};

/// A branch in the zero page or the stack page is always long. Growing could
/// else take a label out of the zero page, and so change other lines.
const LOWEST: u16 = 0x0200;

/// The opcode of `BRA`.
const ALWAYS: u8 = 0x80;

struct Branch {
    op: u8,
    pc: u16,
    target: Vec<u8>,
}

/// All of a source start short, and those that do not reach grow, until all do.
/// `asm` finds the same ones in one pass.
#[derive(Default)]
pub struct Branches {
    /// The form of each, which only ever goes from short to long.
    long: Vec<bool>,
    /// Those of this pass.
    seen: Vec<Branch>,
    /// How many of them have been settled.
    settled: usize,
    changed: bool,
    /// The next one of the second pass.
    next: usize,
}

/// The offset of a short branch, if it can be one. `BRA` takes a cycle more than `JMP`
/// when it leaves the page.
fn short(op: u8, pc: u16, target: i64) -> Option<u8> {
    let near = op != ALWAYS || i64::from(pc.wrapping_add(2) >> 8) == target >> 8;
    reach(pc, target).filter(|_| near)
}

impl Branches {
    /// Notes a branch of the first pass and gives its length.
    pub fn size(&mut self, op: u8, pc: u16, target: &[u8], labels: &Labels) -> Result<u16, Error> {
        let n = self.seen.len();
        if n == self.long.len() {
            // Only a plain name can still get its value.
            let known = parse_value(target, labels)?.is_some() || name_in(target) == Some(target);
            self.long.push(pc < LOWEST || !known);
        }
        self.seen.push(Branch {
            op,
            pc,
            target: target.to_vec(),
        });
        Ok(match (self.long[n], op) {
            (false, _) => 2,
            (true, ALWAYS) => 3,
            (true, _) => 5,
        })
    }

    /// The addresses up to here must not change any more, so what has no target
    /// yet becomes long. `asm` needs this for its one pass, and has no `JRA`.
    pub fn settle(&mut self, labels: &Labels) {
        for n in self.settled..self.seen.len() {
            let unknown = !matches!(parse_value(&self.seen[n].target, labels), Ok(Some(_)));
            if unknown && self.seen[n].op != ALWAYS && !self.long[n] {
                self.long[n] = true;
                self.changed = true;
            }
        }
        self.settled = self.seen.len();
    }

    /// Makes those long that do not reach, and reports whether the pass has to
    /// run again. Pages move while branches grow, so they count only after that.
    pub fn grow(&mut self, labels: &Labels) -> Result<bool, Error> {
        let mut crosses = Vec::new();
        for (n, branch) in self.seen.iter().enumerate() {
            let target = parse_value(&branch.target, labels)?;
            if self.long[n] {
                continue;
            }
            match target {
                Some(at) if short(branch.op, branch.pc, at).is_some() => {}
                Some(at) if reach(branch.pc, at).is_some() => crosses.push(n),
                _ => {
                    self.long[n] = true;
                    self.changed = true;
                }
            }
        }
        if !self.changed {
            self.changed = !crosses.is_empty();
            for n in crosses {
                self.long[n] = true;
            }
        }
        self.seen.clear();
        self.settled = 0;
        Ok(std::mem::take(&mut self.changed))
    }

    /// The bytes of the next branch of the second pass.
    pub fn encode(&mut self, op: u8, pc: u16, target: i64) -> Vec<u8> {
        self.next += 1;
        let [lo, hi, ..] = target.to_le_bytes();
        match short(op, pc, target) {
            Some(offset) if !self.long[self.next - 1] => vec![op, offset],
            _ if op == ALWAYS => vec![0x4c, lo, hi],
            _ => vec![op ^ 0x20, 3, 0x4c, lo, hi],
        }
    }
}
