//! What a debugger knows about a program that runs: the line at hand, who called
//! whom, and where to stop (ADR 0191). It sees the processor before each
//! instruction and changes nothing.

mod machine;
mod program;
mod values;
mod vars;

use std::path::Path;

use six_cpu::Core;

pub use machine::{Editor, Event, Machine};
pub use program::Program;
use program::{Label, word};
pub use values::Value;

const JSR: u8 = 0x20;
/// The frame pointer of the C library.
const FRAME: u16 = 0xc2;

/// How a program goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Go {
    /// Until a stop.
    On,
    /// To the next line, also in a function that this one calls.
    Step,
    /// To the next line of this function, or of its caller.
    Next,
    /// Until this function has returned.
    Out,
    /// To the first line.
    Entry,
}

/// A place where the program stops each time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    pub id: usize,
    pub file: usize,
    pub line: usize,
    /// It was asked for by this name.
    pub function: Option<String>,
    /// The instructions.
    spots: Vec<usize>,
}

/// Why a program stopped by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The stop with this id.
    Stop(usize),
    Step,
    Entry,
}

/// The register variables of mcc: how many, and where the first is.
const REGISTERS: usize = 8;
const ZERO_PAGE: u16 = 0x60;

/// A function that is active, and the line at which it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub name: String,
    pub file: usize,
    pub line: usize,
    /// The frame pointer, once there is a frame.
    pub frame: Option<u16>,
    /// The instruction of that line.
    pub(crate) spot: usize,
    pub(crate) function: Option<usize>,
    /// Where its register variables are: in zero page, or in the frame of a
    /// function that it called (ADR 0203).
    pub(crate) registers: [u16; REGISTERS],
}

#[derive(Clone, Copy)]
enum Routine {
    /// Of a C program.
    Function(usize),
    /// The address that a JSR has.
    Address(u16),
}

struct Frame {
    routine: Routine,
    /// Where its caller was.
    from: Option<usize>,
    pointer: Option<u16>,
    /// The stack pointer at its start.
    stack: u8,
    /// It has come to its end.
    leaves: bool,
}

/// A step that is on its way.
struct Step {
    how: Go,
    depth: usize,
    line: Option<(usize, usize)>,
    /// The starts of lines that it passed.
    seen: Vec<usize>,
}

/// A program and what its run has come to.
pub struct Debug {
    pub program: Program,
    stops: Vec<Stop>,
    last_id: usize,
    frames: Vec<Frame>,
    /// The last instruction that belongs to a line.
    last: Option<usize>,
    step: Option<Step>,
    /// Addresses at which it stopped and that come next. There are several when
    /// an interrupt came in between.
    passes: Vec<u16>,
    reason: Option<Reason>,
}

impl Debug {
    pub fn new(program: Program) -> Self {
        Debug {
            program,
            stops: Vec::new(),
            last_id: 0,
            frames: Vec::new(),
            last: None,
            step: None,
            passes: Vec::new(),
            reason: None,
        }
    }

    /// The program is about to start at an address. The stops remain.
    pub fn start(&mut self, origin: u16) {
        self.frames.clear();
        if !self.program.is_c {
            self.frames.push(Frame {
                routine: Routine::Address(origin),
                from: None,
                pointer: None,
                stack: 0xff,
                leaves: false,
            });
        }
        (self.last, self.step, self.reason) = (None, None, None);
        self.passes.clear();
    }

    pub fn stops(&self) -> &[Stop] {
        &self.stops
    }

    /// Stops at a line, or at the next one that has code.
    pub fn stop_at(&mut self, file: usize, line: usize) -> Result<Stop, String> {
        let found = self.program.points(file, line);
        let (line, spots) = found.ok_or_else(|| format!("no code at line {line} or below"))?;
        Ok(self.add(file, line, None, spots))
    }

    /// Stops at the first line of a function, when it has its frame.
    pub fn stop_in(&mut self, name: &str) -> Result<Stop, String> {
        let spot = self.program.first_of(name);
        let spot = spot.ok_or_else(|| format!("no function {name}"))?;
        let (file, line) = self.program.line(spot);
        Ok(self.add(file, line, Some(name.to_owned()), vec![spot]))
    }

    fn add(
        &mut self,
        file: usize,
        line: usize,
        function: Option<String>,
        spots: Vec<usize>,
    ) -> Stop {
        self.last_id += 1;
        let stop = Stop {
            id: self.last_id,
            file,
            line,
            function,
            spots,
        };
        self.stops.push(stop.clone());
        stop
    }

    /// Takes a stop away, and tells whether there was one.
    pub fn delete(&mut self, id: usize) -> bool {
        let before = self.stops.len();
        self.stops.retain(|stop| stop.id != id);
        self.stops.len() != before
    }

    /// Takes all stops of a file away.
    pub fn clear(&mut self, file: usize) {
        self.stops.retain(|stop| stop.file != file);
    }

    /// Says how the program goes on from here.
    pub fn go(&mut self, how: Go) {
        self.reason = None;
        self.step = (how != Go::On).then(|| Step {
            how,
            depth: self.frames.len(),
            line: self.last.map(|spot| self.program.line(spot)),
            seen: self.last.into_iter().collect(),
        });
    }

    /// Why the last call of `see` said to stop.
    pub fn reason(&self) -> Option<Reason> {
        self.reason
    }

    /// Sees the processor before an instruction. True stops the program there;
    /// when it goes on, it sees the same instruction again.
    pub fn see(&mut self, core: &Core) -> bool {
        let spot = self.program.at(core);
        self.settle(core, spot);
        if self.passes.last() == Some(&core.pc) {
            self.passes.pop();
        } else if let Some(n) = spot
            && let Some(reason) = self.stops_at(n)
        {
            self.last = spot;
            self.passes.push(core.pc);
            self.reason = Some(reason);
            return true;
        }
        self.follow(core, spot);
        false
    }

    fn stops_at(&mut self, n: usize) -> Option<Reason> {
        let point = self.program.is_point(n);
        if point && let Some(stop) = self.stops.iter().find(|stop| stop.spots.contains(&n)) {
            return Some(Reason::Stop(stop.id));
        }
        let step = self.step.as_mut()?;
        let depth = self.frames.len();
        let ends = match step.how {
            Go::On => false,
            Go::Out => depth < step.depth,
            Go::Entry => point,
            Go::Next if depth > step.depth => false,
            Go::Step | Go::Next => {
                point
                    && (depth != step.depth
                        || step.line != Some(self.program.line(n))
                        || step.seen.contains(&n))
            }
        };
        if point {
            step.seen.push(n);
        }
        let entry = step.how == Go::Entry;
        ends.then_some(if entry { Reason::Entry } else { Reason::Step })
    }

    /// Ends calls that have returned, and finds the frame of a new one.
    fn settle(&mut self, core: &Core, spot: Option<usize>) {
        if !self.program.is_c {
            while self.frames.len() > 1 && self.frames.last().is_some_and(|f| core.s > f.stack) {
                self.frames.pop();
            }
            return;
        }
        let Some(top) = self.frames.last_mut() else {
            return;
        };
        let pointer = word(core, FRAME);
        if top.leaves && top.pointer.is_none_or(|frame| frame != pointer) {
            self.frames.pop();
        } else if top.pointer.is_none()
            && let Some(n) = spot
            && self.program.is_point(n)
        {
            top.pointer = Some(pointer);
        }
    }

    /// Notes what the instruction does to the calls.
    fn follow(&mut self, core: &Core, spot: Option<usize>) {
        let mut enters = None;
        if self.program.is_c {
            match self.program.label(core) {
                Some(Label::Entry(function)) => enters = Some(Routine::Function(function)),
                Some(Label::Exit(function)) => {
                    if let Some(top) = self.frames.last_mut()
                        && matches!(top.routine, Routine::Function(own) if own == function)
                    {
                        top.leaves = true;
                    }
                }
                None => {}
            }
        } else if spot.is_some() && core.memory[usize::from(core.pc)] == JSR {
            enters = Some(Routine::Address(word(core, core.pc.wrapping_add(1))));
        }
        let calls = matches!(enters, Some(Routine::Address(_)));
        if calls {
            self.last = spot;
        }
        if let Some(routine) = enters {
            self.frames.push(Frame {
                routine,
                from: self.last,
                pointer: None,
                stack: core.s.wrapping_sub(2),
                leaves: false,
            });
        }
        self.last = spot.or(self.last);
    }

    /// The calls that are active, the innermost first.
    pub fn calls(&self, core: &Core) -> Vec<Call> {
        let mut at = self.program.at(core).or(self.last);
        let mut calls = Vec::new();
        let mut registers = std::array::from_fn(|n| ZERO_PAGE + 2 * n as u16);
        for frame in self.frames.iter().rev() {
            if let Some(spot) = at {
                let (file, line) = self.program.line(spot);
                let (name, function) = match frame.routine {
                    Routine::Function(n) => (self.program.function(n).to_owned(), Some(n)),
                    Routine::Address(addr) => (self.program.label_at(addr), None),
                };
                calls.push(Call {
                    name,
                    file,
                    line,
                    frame: frame.pointer,
                    spot,
                    function,
                    registers,
                });
            }
            if let (Routine::Function(n), Some(pointer)) = (frame.routine, frame.pointer) {
                // It saved the first ones, as the last of its locals.
                let (count, size) = self.program.saved_registers(self.program.function(n));
                for (n, at) in (0..count).zip(&mut registers) {
                    *at = pointer.wrapping_add(size - 2 * count + 2 * n);
                }
            }
            at = frame.from;
        }
        calls
    }

    /// The path of a file of the program.
    pub fn path(&self, file: usize) -> &Path {
        &self.program.files()[file]
    }
}
