//! Runs a program for `/bin/dbx` (ADR 0191). Both have the whole main memory:
//! while one runs, that of the other is put aside.

use six_computer::Suspended;
use six_cpu::Core;
use six_debug::{Debug, Go, Program, Stop};
use six_osfs::{Handles, IMAGE_STAGE, Traced};
use std::path::{Path, PathBuf};

use crate::Host;
use crate::requests::*;
use six_computer::REQ_BYTE;

pub(crate) const REQ_DBX: u8 = REQ_BUILD;
pub(crate) const REQ_DBX_LAST: u8 = REQ_LINE_OF;

/// Builds the source whose path is in IOBUF.
const REQ_BUILD: u8 = 40;
/// Stops at line COUNT, of the file in IOBUF if there is a name.
const REQ_STOP_AT: u8 = 41;
/// Stops in the function in IOBUF.
const REQ_STOP_IN: u8 = 42;
/// Tells of the stop number COUNT, from 0.
const REQ_STOPS: u8 = 43;
/// Takes away the stop with the id COUNT.
const REQ_DELETE: u8 = 44;
/// Starts the program with the arguments in IOBUF.
const REQ_RUN: u8 = 45;
/// Goes on, as OMODE says.
const REQ_GO_ON: u8 = 46;
/// Tells of the call number COUNT, from 0 for the innermost.
const REQ_CALL: u8 = 47;
/// Gives the value of the expression in IOBUF.
const REQ_PRINT: u8 = 48;
/// Gives line COUNT of the file at hand.
const REQ_LINE_OF: u8 = 49;

// What a request leaves in ERRNO.
const DONE: u8 = 0;
/// IOBUF says why not.
const FAILED: u8 = 1;
/// There is no more of what was asked for.
const NO_MORE: u8 = 2;

// What a run leaves in OMODE.
const STOPPED: u8 = 0;
const ENDED: u8 = 1;

/// The cursor and the color, which both share, as their texts follow each other.
const CURSOR: std::ops::Range<usize> = 0x24..0x27;
/// The command line, and the pointer to what follows the command.
const LINE: u16 = 0x0600;
const ARGUMENTS: usize = 0xae;

const NOT_RUNNING: &str = "the program is not running";

/// Why a program stops.
pub(crate) enum Halt<'a> {
    /// The debugger wanted it.
    Asked,
    Interrupted,
    Crashed(&'a str),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    /// It has not started, or is over.
    Idle,
    /// The editor has typed its command.
    Armed,
    /// The shell loads it.
    Loads,
    Runs,
    Stopped,
}

/// The machine of the one that does not run.
struct Aside {
    core: Core,
    devices: Option<Suspended>,
    handles: Handles,
    hold: bool,
    full: bool,
    /// The cycles when it was put aside.
    since: u64,
    program: Option<Vec<u8>>,
}

/// A program that is debugged.
pub(crate) struct Debuggee {
    pub debug: Debug,
    pub path: Vec<u8>,
    pub image: Vec<u8>,
    origin: u16,
    arguments: Vec<u8>,
    pub state: State,
    /// It belongs to an editor, and stops where it is.
    pub edited: bool,
    /// It stops at its first line.
    pub entry: bool,
    /// dbx while the program runs, and the program while it is stopped.
    aside: Option<Aside>,
    /// The file that is listed.
    file: usize,
    /// The host directories of the source and of the root.
    dir: PathBuf,
    root: PathBuf,
}

impl Debuggee {
    pub fn new(built: Traced) -> Self {
        let program = Program::new(built.listing, &built.library);
        Debuggee {
            file: program.file(&built.file).unwrap_or_default(),
            dir: built.file.parent().map(Path::to_owned).unwrap_or_default(),
            root: built.root,
            debug: Debug::new(program),
            path: built.path,
            image: built.image,
            origin: built.origin,
            arguments: Vec::new(),
            state: State::Idle,
            edited: false,
            entry: false,
            aside: None,
        }
    }

    pub fn runs(&self) -> bool {
        matches!(self.state, State::Loads | State::Runs)
    }

    pub fn loads(&self) -> bool {
        self.state == State::Loads
    }

    /// It runs in place of dbx, which comes back when it ends.
    pub fn swaps(&self) -> bool {
        self.runs() && !self.edited
    }

    /// Sees the processor before an instruction. True stops the program.
    pub fn see(&mut self, core: &mut Core) -> bool {
        if self.state == State::Loads {
            if core.pc != self.origin {
                return false;
            }
            self.state = State::Runs;
            self.debug.start(self.origin);
            if self.entry {
                self.debug.go(Go::Entry);
            }
            if self.edited {
                return self.debug.see(core);
            }
            // The shell left its own command there.
            let line = [&self.path, &b" "[..], &self.arguments].concat();
            put_string(core, LINE, &line);
            let after = (self.path.len() + 1).min(255) as u16;
            core.memory[ARGUMENTS..ARGUMENTS + 2].copy_from_slice(&(LINE + after).to_le_bytes());
        }
        self.debug.see(core)
    }

    /// The name of a file as `dbx` shows it: from the directory of the program,
    /// or else from the root.
    fn name(&self, file: usize) -> String {
        let path = self.debug.path(file);
        let below = |dir: &Path| path.strip_prefix(dir).ok();
        let name = below(&self.dir).map(Path::to_owned);
        let name = name.or_else(|| Some(Path::new("/").join(below(&self.root)?)));
        name.unwrap_or_else(|| path.to_owned())
            .display()
            .to_string()
    }

    fn describe(&self, stop: &Stop) -> String {
        let place = format!("{:?}:{}", self.name(stop.file), stop.line);
        match &stop.function {
            Some(name) => format!("[{}] stop in {name}, at {place}", stop.id),
            None => format!("[{}] stop at {place}", stop.id),
        }
    }

    /// Reads a line of the file at hand.
    fn line(&self, n: usize) -> Option<Vec<u8>> {
        let body = std::fs::read(self.debug.path(self.file)).ok()?;
        let mut lines = body
            .strip_suffix(b"\n")
            .unwrap_or(&body)
            .split(|&b| b == b'\n');
        let mut line = lines.nth(n.checked_sub(1)?)?.to_vec();
        line.iter_mut()
            .filter(|b| **b == b'\t')
            .for_each(|b| *b = b' ');
        line.truncate(200);
        Some(line)
    }

    /// The program's memory.
    fn memory(&self) -> Option<&Core> {
        let stopped = self.state == State::Stopped;
        self.aside
            .as_ref()
            .filter(|_| stopped)
            .map(|aside| &aside.core)
    }
}

impl Host {
    pub(crate) fn serve_dbx(&mut self, request: u8) {
        if !matches!(request, REQ_RUN | REQ_GO_ON) {
            let (errno, text) = match self.answer(request) {
                Ok(Some(text)) => (DONE, text),
                Ok(None) => (NO_MORE, String::new()),
                Err(text) => (FAILED, text),
            };
            self.reply(errno, &text);
            return;
        }
        if let Err(text) = self.set_going(request) {
            self.reply(FAILED, &text);
        }
    }

    /// Ends a request of dbx.
    fn reply(&mut self, errno: u8, text: &str) {
        let core = self.core();
        put_string(core, IO_BUF, text.as_bytes());
        core.memory[ERRNO] = errno;
        core.memory[REQ_BYTE] = 0;
    }

    /// Does what a request wants that does not run the program. There is no text
    /// when there is no more of something.
    fn answer(&mut self, request: u8) -> Result<Option<String>, String> {
        let core = &self.computer.cpu.core;
        let count = usize::from(word(core, COUNT));
        let from = usize::from(IO_BUF);
        let text = core.memory[from..from + 255]
            .iter()
            .take_while(|&&b| b != 0);
        let text: Vec<u8> = text.copied().collect();
        let name = String::from_utf8_lossy(&text).into_owned();
        if request == REQ_BUILD {
            let fs = self.fs.as_ref().ok_or("no files")?;
            let built = fs.borrow().build_to_debug(&core.memory, &text);
            let built = built.map_err(|refusal| refusal.describe(&name))?;
            if self.debuggee.as_ref().is_some_and(|program| program.edited) {
                return Err("an editor debugs a program".into());
            }
            self.debuggee = Some(Debuggee::new(built));
            return Ok(Some(String::new()));
        }
        let program = self.debuggee.as_mut().ok_or(NOT_RUNNING)?;
        match request {
            REQ_STOP_AT => {
                let file = match name.as_str() {
                    "" => program.file,
                    name => {
                        let file = program.debug.program.file_named(name);
                        file.ok_or_else(|| format!("no file {name} in this program"))?
                    }
                };
                let stop = program.debug.stop_at(file, count)?;
                let moved = if stop.line == count {
                    ""
                } else {
                    " (the next line with code)"
                };
                Ok(Some(program.describe(&stop) + moved))
            }
            REQ_STOP_IN => {
                let stop = program.debug.stop_in(&name)?;
                Ok(Some(program.describe(&stop)))
            }
            REQ_STOPS => {
                let stop = program.debug.stops().get(count);
                Ok(stop.map(|stop| program.describe(stop)))
            }
            REQ_DELETE if program.debug.delete(count) => Ok(Some(String::new())),
            REQ_DELETE => Err(format!("no stop {count}")),
            REQ_CALL => {
                let core = program.memory().ok_or(NOT_RUNNING)?;
                let text = program.debug.describe_call(core, count);
                let calls = program.debug.calls(core);
                let Some(call) = calls.get(count) else {
                    return Ok(None);
                };
                let file = program.name(call.file);
                Ok(Some(format!("{text}, line {} in {file:?}", call.line)))
            }
            REQ_PRINT => {
                let core = program.memory().ok_or(NOT_RUNNING)?;
                let value = program.debug.print(core, 0, &name)?;
                Ok(Some(format!("{name} = {value}")))
            }
            REQ_LINE_OF => {
                let line = program.line(count);
                Ok(line.map(|line| String::from_utf8_lossy(&line).into_owned()))
            }
            _ => Err(format!("no request {request}")),
        }
    }

    /// Starts the program, or has it go on.
    fn set_going(&mut self, request: u8) -> Result<(), String> {
        let from = usize::from(IO_BUF);
        let core = &self.computer.cpu.core;
        let text = core.memory[from..from + 200]
            .iter()
            .take_while(|&&b| b != 0);
        let arguments = text.copied().collect();
        let how = core.memory[MODE];
        let program = self.debuggee.as_mut().ok_or(NOT_RUNNING)?;
        if request == REQ_GO_ON {
            let aside = program.aside.take_if(|_| program.state == State::Stopped);
            let aside = aside.ok_or(NOT_RUNNING)?;
            program.debug.go(match how {
                0 => Go::On,
                1 => Go::Step,
                _ => Go::Next,
            });
            program.state = State::Runs;
            let dbx = self.change(aside);
            self.put_aside(dbx);
            return Ok(());
        }
        // The shell loads it, as if it had just been asked to.
        let mut core = self.launch.clone().ok_or("no shell")?;
        core.memory[ERRNO] = EIMAGE;
        core.memory[ENTRY..ENTRY + 2].fill(0);
        core.memory[REQ_BYTE] = 0;
        put_string(&mut core, IO_BUF, IMAGE_STAGE.as_bytes());
        program.arguments = arguments;
        program.state = State::Loads;
        program.debug.go(Go::On);
        let path = program.path.clone();
        if let Some(fs) = &self.fs {
            fs.borrow_mut().stage_image(program.image.clone());
        }
        let dbx = self.change(Aside {
            core,
            devices: None,
            handles: Handles::default(),
            hold: false,
            full: false,
            since: 0,
            program: Some(path),
        });
        self.put_aside(dbx);
        Ok(())
    }

    fn put_aside(&mut self, aside: Aside) {
        if let Some(program) = &mut self.debuggee {
            program.aside = Some(aside);
        }
    }

    /// Changes the machine for another one. The cycles go on, and so does the
    /// text on the screen.
    fn change(&mut self, next: Aside) -> Aside {
        let full = self.full_screen();
        self.set_full(next.full);
        let cpu = &mut self.computer.cpu;
        let since = cpu.core.cycles;
        let cursor: Vec<u8> = cpu.core.memory[CURSOR].to_vec();
        let before = Aside {
            core: std::mem::replace(&mut cpu.core, next.core),
            hold: cpu.bus.hold(),
            devices: Some(cpu.bus.suspend()),
            handles: Handles::default(),
            full,
            since,
            program: std::mem::replace(&mut self.program, next.program),
        };
        cpu.core.cycles = since;
        cpu.core.memory[CURSOR].copy_from_slice(&cursor);
        cpu.bus.set_hold(next.hold);
        if let Some(devices) = next.devices {
            cpu.bus.resume_after(devices, since - next.since);
        }
        let handles = self
            .fs
            .as_ref()
            .map(|fs| fs.borrow_mut().exchange(next.handles));
        if let Some(name) = self.program.clone() {
            self.set_title(&name);
        }
        self.start_hooks();
        Aside {
            handles: handles.unwrap_or_default(),
            ..before
        }
    }

    /// Brings dbx back, which gets the machine of the program.
    fn back_to_dbx(&mut self) -> Option<Aside> {
        let dbx = self.debuggee.as_mut()?.aside.take()?;
        Some(self.change(dbx))
    }

    /// Stops the program where it is.
    pub(crate) fn halt(&mut self, why: Halt) {
        if self.debuggee.as_ref().is_some_and(|program| program.edited) {
            self.wait_for_editor(why);
            return;
        }
        let core = &self.computer.cpu.core;
        let Some(program) = &mut self.debuggee else {
            return;
        };
        let loads = program.state == State::Loads;
        let calls = program.debug.calls(core);
        let place = calls.first().map(|call| {
            program.file = call.file;
            let file = program.name(call.file);
            format!("in {} at line {} in {file:?}", call.name, call.line)
        });
        let line = calls.first().map_or(0, |call| call.line);
        let place = place.unwrap_or_else(|| format!("at ${:04X}", core.pc));
        let text = match why {
            Halt::Asked => format!("stopped {place}"),
            Halt::Interrupted => format!("interrupted {place}"),
            Halt::Crashed(reason) => format!("{reason} {place}"),
        };
        program.state = if loads { State::Idle } else { State::Stopped };
        self.computer.reset_sound();
        let stopped = self.back_to_dbx();
        if let Some(program) = &mut self.debuggee
            && !loads
        {
            program.aside = stopped;
        }
        self.tell(STOPPED, line, &text);
    }

    /// The program has returned to the shell, or could not be loaded.
    pub(crate) fn debuggee_ended(&mut self, request: u8) {
        let core = &self.computer.cpu.core;
        let status = core.memory[EXIT_STATUS];
        let text = if request == REQ_CLOSE {
            let from = usize::from(IO_BUF);
            let text = core.memory[from..from + 255]
                .iter()
                .take_while(|&&b| b != 0);
            let text: Vec<u8> = text.copied().collect();
            String::from_utf8_lossy(&text).into_owned()
        } else {
            format!("execution completed, exit status is {status}")
        };
        self.reset_devices();
        if let Some(program) = &mut self.debuggee {
            program.state = State::Idle;
        }
        self.back_to_dbx();
        self.tell(ENDED, 0, &text);
    }

    /// Answers the run or step that dbx asked for.
    fn tell(&mut self, how: u8, line: usize, text: &str) {
        self.reply(DONE, text);
        let core = self.core();
        core.memory[MODE] = how;
        let at = usize::from(COUNT);
        core.memory[at..at + 2].copy_from_slice(&(line as u16).to_le_bytes());
    }
}
