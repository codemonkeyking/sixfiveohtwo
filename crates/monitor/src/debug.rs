//! What the monitor's G, S, N and BP ask for: runs a program, stops it at an
//! address or after an instruction, keeps what it needs to go on, and gives
//! addresses their names (ADR 0187).

use std::collections::BTreeSet;
use std::ops::Range;

use six_assemble::Names;
use six_computer::{Suspended, YIELD, fill_key, host_pause};
use six_cpu::{Core, Cpu, RunOptions, Stop};

use crate::requests::{put_string, word};
use crate::{GO_LIMIT, Host, Registers};

/// G with an address.
pub(crate) const REQ_GO: u8 = 1;
/// G without one.
pub(crate) const REQ_CONTINUE: u8 = 32;
pub(crate) const REQ_STEP: u8 = 33;
/// A step that runs a call to its return.
pub(crate) const REQ_NEXT: u8 = 34;
/// Sets or takes away a breakpoint, and lists them.
pub(crate) const REQ_POINTS: u8 = 35;
/// The address of the name in the line.
pub(crate) const REQ_VALUE: u8 = 36;
/// The name of an address.
pub(crate) const REQ_NAME: u8 = 37;

// The monitor's cells.
const ADDRESS: u16 = 0x29;
const HOW: usize = 0x2d;
const OPCODE: usize = 0x2e;
const LINE_END: usize = 0x3b;
const LINE_AT: usize = 0x3c;
const VALUE: usize = 0x3d;
const DIGITS: usize = 0x39;
const NAMED: u16 = 0x9a;
const LINE: usize = 0x0200;

// How a run ended, as the monitor reads it.
const RETURNED: u8 = 0;
const BRK: u8 = 1;
const UNKNOWN: u8 = 2;
const BROKEN: u8 = 3;
const STEPPED: u8 = 4;
const NOTHING: u8 = 5;

const MAX_POINTS: usize = 8;
const JSR: u8 = 0x20;

/// What the monitor writes and a program may have in use: its zero page, the
/// stack and the line. The cursor and the color are not here, so that the text
/// of both follows each other.
const SHARED: [Range<usize>; 4] = [0x1f..0x24, 0x27..0x5a, 0x90..0xa0, 0x0100..0x0300];

/// A program that can go on.
struct Stopped {
    cells: Vec<u8>,
    devices: Suspended,
    /// The registers before its start; it is over when it returns there.
    before: Registers,
}

/// The debugger of the monitor.
#[derive(Default)]
pub(crate) struct Debugger {
    points: BTreeSet<u16>,
    names: Names,
    stopped: Option<Stopped>,
}

impl Debugger {
    /// Another program is loaded.
    pub fn load(&mut self, names: Names) {
        *self = Debugger {
            names,
            ..Debugger::default()
        };
    }

    /// The program that waits will not go on.
    pub fn forget(&mut self) {
        self.stopped = None;
    }

    fn name(&self, addr: u16) -> Option<&str> {
        let labels = self.names.labels.iter();
        let mut all = labels.chain(&self.names.constants);
        all.find(|(_, at)| *at == addr)
            .map(|(name, _)| name.as_str())
    }

    fn value(&self, name: &str) -> Option<u16> {
        let labels = self.names.labels.iter();
        let mut all = labels.chain(&self.names.constants);
        all.find(|(other, _)| other == name).map(|&(_, at)| at)
    }

    /// The name of an address, or that of the label before it and how far it is.
    fn place(&self, addr: u16) -> Option<String> {
        if let Some(name) = self.name(addr) {
            return Some(name.into());
        }
        let inside = usize::from(addr) < self.names.end;
        let labels = self.names.labels.iter().filter(|_| inside);
        let (name, at) = labels.take_while(|(_, at)| *at < addr).last()?;
        Some(format!("{name}+{}", addr - at))
    }

    /// A line for each breakpoint.
    fn list(&self) -> String {
        let line = |&at: &u16| match self.place(at) {
            // Eight lines fit in the 255 bytes of the line buffer.
            Some(place) => format!("${at:04X} {place:.24}\r"),
            None => format!("${at:04X}\r"),
        };
        self.points.iter().map(line).collect()
    }
}

/// The registers that R leaves out.
fn registers(r: &Registers) -> String {
    let [v, d, i, c] = [r.v, r.d, r.i, r.c].map(u8::from);
    let (x, y, s) = (r.x, r.y, r.s);
    format!("X=${x:02X} Y=${y:02X} S=${s:02X} V={v} D={d} I={i} C={c}\r")
}

fn cells(core: &Core) -> Vec<u8> {
    let ranges = SHARED.into_iter();
    ranges.flat_map(|at| core.memory[at].to_vec()).collect()
}

fn restore_cells(core: &mut Core, mut from: &[u8]) {
    for at in SHARED {
        let (cells, rest) = from.split_at(at.len());
        core.memory[at].copy_from_slice(cells);
        from = rest;
    }
}

impl Host {
    /// Serves a request of the debugger, or tells that it is none.
    pub(crate) fn serve_debugger(&mut self, request: u8) -> bool {
        match request {
            REQ_GO | REQ_CONTINUE | REQ_STEP | REQ_NEXT => self.go(request),
            REQ_POINTS => self.points(),
            REQ_VALUE => self.value(),
            REQ_NAME => {
                let addr = word(self.core(), NAMED);
                let name = self.debugger.name(addr).unwrap_or_default().to_owned();
                put_string(self.core(), LINE as u16, name.as_bytes());
            }
            _ => return false,
        }
        true
    }

    fn points(&mut self) {
        let core = self.core();
        let (addr, given) = (word(core, ADDRESS), core.memory[HOW] != 0);
        let points = &mut self.debugger.points;
        let full = given && !points.remove(&addr) && {
            let full = points.len() == MAX_POINTS;
            if !full {
                points.insert(addr);
            }
            full
        };
        let text = if full {
            format!("{MAX_POINTS} breakpoints at most\r")
        } else {
            self.debugger.list()
        };
        put_string(self.core(), LINE as u16, text.as_bytes());
    }

    /// Reads @name in the line, as the monitor reads the digits of an address.
    fn value(&mut self) {
        let core = &mut self.computer.cpu.core;
        let [from, end] = [LINE_AT, LINE_END].map(|at| LINE + usize::from(core.memory[at]));
        let rest = core.memory[from..end.max(from)].iter().skip(1);
        let word = rest.take_while(|b| b.is_ascii_alphanumeric() || **b == b'_');
        let name: String = word.map(|&b| char::from(b)).collect();
        core.memory[DIGITS] = 0;
        if let Some(value) = self.debugger.value(&name) {
            core.memory[VALUE..VALUE + 2].copy_from_slice(&value.to_le_bytes());
            core.memory[LINE_AT] += 1 + name.len() as u8;
            core.memory[DIGITS] = 1;
        }
    }

    /// Runs the program for G, S or N, and back to the monitor after its YIELD
    /// with its stack as it was.
    fn go(&mut self, request: u8) {
        debug_assert_eq!(self.core().pc, YIELD);
        let core = self.core();
        let addr = word(core, ADDRESS);
        let starts = request == REQ_GO || (request != REQ_CONTINUE && core.memory[HOW] != 0);
        let monitor = core.s;
        let mut stack = [0; 0x100];
        stack.copy_from_slice(&core.memory[0x0100..0x0200]);
        let ret = [1, 2].map(|n| stack[usize::from(monitor.wrapping_add(n))]);
        let stopped = self.debugger.stopped.take();
        if stopped.is_none() && !starts {
            let core = self.core();
            core.memory[HOW] = NOTHING;
            return;
        }

        let before = stopped.as_ref().map_or(self.shadow, |stopped| Registers {
            cycles: self.shadow.cycles,
            ..stopped.before
        });
        if let Some(stopped) = stopped.filter(|_| !starts) {
            let Cpu { core, bus } = &mut self.computer.cpu;
            restore_cells(core, &stopped.cells);
            bus.resume(stopped.devices);
            self.shadow.restore(core);
        } else {
            before.restore(self.core());
            self.push_return(before.pc);
            self.core().pc = addr;
        }

        let (stop, opcode) = self.run_program(request, before, starts);
        let core = self.core();
        let shadow = Registers::of(core);
        let runs = matches!(stop, BRK | BROKEN | STEPPED);
        let kept = runs.then(|| cells(core));
        core.memory[0x0100..0x0200].copy_from_slice(&stack);
        core.s = monitor.wrapping_add(2);
        core.pc = u16::from_le_bytes(ret).wrapping_add(1);
        core.memory[HOW] = stop;
        core.memory[OPCODE] = opcode;
        shadow.show(core);
        let cycles = core.cycles;
        self.shadow = shadow;
        self.meter.count(cycles);
        if let Some(cells) = kept {
            let place = self.debugger.place(shadow.pc);
            let place = place.map_or(String::new(), |place| format!("{place}:\r"));
            let text = registers(&shadow) + &place;
            put_string(self.core(), LINE as u16, text.as_bytes());
            let devices = self.computer.cpu.bus.suspend();
            self.debugger.stopped = Some(Stopped {
                cells,
                devices,
                before,
            });
        }
        self.reset_devices();
    }

    /// Pushes what RTS needs to return to `addr`.
    fn push_return(&mut self, addr: u16) {
        let core = self.core();
        for byte in addr.wrapping_sub(1).to_be_bytes() {
            core.memory[0x0100 + usize::from(core.s)] = byte;
            core.s = core.s.wrapping_sub(1);
        }
    }

    /// Runs until the program returns to where the registers were `before`, or has
    /// to stop.
    fn run_program(&mut self, request: u8, before: Registers, starts: bool) -> (u8, u8) {
        let core = self.core();
        let (pc, s) = (core.pc, core.s);
        let calls = request == REQ_NEXT && core.memory[usize::from(pc)] == JSR;
        let after = calls.then(|| pc.wrapping_add(3));
        let steps = matches!(request, REQ_STEP | REQ_NEXT) && !calls;
        // It goes on from a breakpoint, but one at its start stops it.
        let mut passes = !starts || request != REQ_GO;
        let mut limit = if steps { 1 } else { GO_LIMIT };
        loop {
            let points = &self.debugger.points;
            let mut check = |cpu: &mut Cpu<_>| {
                let core = &cpu.core;
                let passed = std::mem::take(&mut passes);
                !passed && (points.contains(&core.pc) || (after == Some(core.pc) && core.s == s))
            };
            let mut wait = |cpu: &mut Cpu<_>| !steps && host_pause(&cpu.core);
            let options = RunOptions {
                limit,
                break_when: Some(&mut check),
                pause_when: Some(&mut wait),
                ..RunOptions::default()
            };
            let result = self.computer.cpu.run_from_memory(before.pc, options);
            match result.stop {
                Stop::Pause => {
                    self.paint();
                    let key = self.terminal.borrow_mut().wait_key();
                    if !fill_key(self.core(), key) {
                        return (BROKEN, 0);
                    }
                    // Each key gives it as long again.
                    limit = GO_LIMIT;
                    passes = true;
                }
                Stop::Rts => return (RETURNED, 0),
                Stop::Brk => return (BRK, 0),
                Stop::Unknown => return (UNKNOWN, result.opcode),
                _ => {
                    let core = self.core();
                    if (core.pc, core.s) == (before.pc, before.s) {
                        return (RETURNED, 0); // the step was its RTS
                    }
                    let done = steps || (after == Some(core.pc) && core.s == s);
                    return (if done { STEPPED } else { BROKEN }, result.opcode);
                }
            }
        }
    }
}
