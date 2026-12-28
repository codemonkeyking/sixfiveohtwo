//! Cycles for each routine of a program (ADR 0176).

use six_assemble::Routines;
use six_cpu::{Core, MEMORY_SIZE};

/// The rows before those of the routines: code of the ROM, and any other that
/// is not in the program, such as its overlays.
const OTHERS: [&str; 2] = ["(ROM)", "(elsewhere)"];
const ROM: usize = 0;
const ELSEWHERE: usize = 1;

#[derive(Clone, Default)]
struct Row {
    name: String,
    /// Cycles of its own code.
    own: u64,
    /// Cycles from a call to the return, once for a routine that calls itself.
    all: u64,
    calls: u64,
    /// How many calls have not returned.
    open: u32,
}

/// A call that has not returned.
struct Call {
    row: usize,
    /// The stack pointer at the routine's start. Above it the call is over.
    s: u8,
    since: u64,
}

pub struct Profile {
    origin: u16,
    rows: Vec<Row>,
    /// The row of each address.
    row_at: Vec<u16>,
    starts: Vec<bool>,
    calls: Vec<Call>,
    /// The row of the last instruction, and the cycles before it.
    row: usize,
    last: u64,
}

impl Profile {
    /// With `c`, the names of functions lose the mark that `mcc`
    /// gives them.
    pub fn new(routines: &Routines, c: bool) -> Self {
        let mut rows: Vec<_> = OTHERS.map(str::to_owned).to_vec();
        let mut row_at = vec![ELSEWHERE as u16; MEMORY_SIZE];
        row_at[six_rom::BASE..].fill(ROM as u16);
        let mut starts = vec![false; MEMORY_SIZE];
        for routine in &routines.list {
            let at = usize::from(routine.addr);
            if at < routines.end {
                row_at[at..routines.end].fill(rows.len() as u16);
                starts[at] = true;
            }
            let name = routine.name.strip_prefix("F_").filter(|_| c);
            rows.push(name.unwrap_or(&routine.name).to_owned());
        }
        let row = |name| Row {
            name,
            ..Row::default()
        };
        Profile {
            origin: routines.origin,
            rows: rows.into_iter().map(row).collect(),
            row_at,
            starts,
            calls: Vec::new(),
            row: ELSEWHERE,
            last: 0,
        }
    }

    /// Sees the processor before an instruction. The program starts at its
    /// origin and ends when that returns, or when it no longer `runs`.
    pub fn see(&mut self, core: &Core, runs: bool) {
        let pc = usize::from(core.pc);
        if self.calls.is_empty() {
            if !runs || core.pc != self.origin {
                return;
            }
            self.last = core.cycles;
        } else {
            self.count(core.cycles);
            while self.calls.last().is_some_and(|call| core.s > call.s) {
                self.leave();
            }
            if !runs {
                self.leave_all();
            }
            if self.calls.is_empty() {
                return;
            }
        }
        self.row = self.row_at[pc].into();
        if self.starts[pc] {
            self.enter(core.s);
        }
    }

    fn count(&mut self, cycles: u64) {
        self.rows[self.row].own += cycles.saturating_sub(self.last);
        self.last = cycles;
    }

    /// Starts a call, also when a routine jumps to the next or runs into it.
    fn enter(&mut self, s: u8) {
        let row = self.row;
        // A jump of a routine to its own start is a loop.
        let top = self.calls.last();
        if top.is_some_and(|call| (call.row, call.s) == (row, s)) {
            return;
        }
        self.rows[row].calls += 1;
        self.rows[row].open += 1;
        self.calls.push(Call {
            row,
            s,
            since: self.last,
        });
    }

    fn leave(&mut self) {
        if let Some(call) = self.calls.pop() {
            let row = &mut self.rows[call.row];
            row.open -= 1;
            if row.open == 0 {
                row.all += self.last.saturating_sub(call.since);
            }
        }
    }

    fn leave_all(&mut self) {
        while !self.calls.is_empty() {
            self.leave();
        }
    }

    /// The table, with the row that took most first. The run ended after so
    /// many cycles.
    pub fn report(&mut self, cycles: u64) -> String {
        if !self.calls.is_empty() {
            self.count(cycles);
            self.leave_all();
        }
        let total: u64 = self.rows.iter().map(|row| row.own).sum();
        let mut rows: Vec<_> = self.rows.iter().filter(|row| row.own > 0).collect();
        rows.sort_by_key(|row| std::cmp::Reverse(row.own));
        let mut text = String::from("\n      cycles      %   with calls     calls\n");
        for row in rows {
            let tenths = (row.own * 1000 + total / 2) / total;
            let share = format!("{}.{}%", tenths / 10, tenths % 10);
            text += &format!("{:12} {share:>6}", row.own);
            if row.calls > 0 {
                text += &format!(" {:12} {:9}", row.all, row.calls);
            } else {
                text += &" ".repeat(23);
            }
            text += &format!(" {}\n", row.name);
        }
        text + &format!("{total:12} total\n")
    }
}
