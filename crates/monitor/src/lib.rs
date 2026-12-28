//! The session: feeds keys to the resident monitor and the shell, shows what
//! they print, and serves their requests. Command parsing is in the ROM
//! (ADR 0138).

mod dbx;
mod debug;
mod editor;
mod files;
mod keys;
mod requests;
mod screen;
mod terminal;

use std::cell::RefCell;
use std::io::{Read, sink};
use std::rc::Rc;

use six_computer::{Computer, Devices, HOST_LIMIT, HostedOptions, KEY_WAIT, REQ_BYTE, fill_key};
use six_cpu::{Core, Cpu, Outcome, RunOptions, Stop};
use six_keyboard::Try;
use six_osfs::Fs;

use dbx::{Debuggee, Halt, REQ_DBX, REQ_DBX_LAST};
use debug::Debugger;
use editor::LOOK;
pub use keys::*;
use requests::*;
pub use screen::{AnsiScreen, Screen};
use six_debug::Editor;
use std::time::Duration;
pub use terminal::Output;
use terminal::{Shared, Terminal};

pub const MON: u16 = 0xf000;
/// The OS shell's cold entry (rom/shell.asm).
pub const SHELL: u16 = 0xd91e;
/// Prints the reason in IOBUF and prompts again.
const SHELL_ABORT: u16 = 0xd921;
/// Prompts again; the monitor's X and Q land here when a root is mounted.
const SHELL_WARM: u16 = 0xd924;
/// Clears the text page and homes the cursor.
const COLD_CLEAR: u16 = 0xd009;

const GO_LIMIT: u64 = 1_048_576;
/// Bounds one run between host checks, so a listing of any length never reaches
/// the limit.
const SLICE: u64 = 1 << 20;
/// How often, in instructions, a session with a cycle limit checks it.
const LIMIT_SLICE: u64 = 10_000;
/// How often one that is watched stops.
const WATCH_SLICE: u64 = 1_000;

/// Lets the launcher pace a shell program and stop it.
pub trait RunHooks {
    /// The program starts, or goes on after a wait for a key.
    fn start(&mut self, cycles: u64);
    /// A frame ends.
    fn sync(&mut self, cycles: u64);
    /// Asked after each slice and frame; true stops the program.
    fn interrupted(&mut self) -> bool;
    /// The program has ended.
    fn done(&mut self);
}

/// Is told or shown something as it happens.
pub type Listener<T> = Box<dyn FnMut(&T)>;

/// Sees the processor before an instruction, and which program runs.
pub type Follow = dyn FnMut(&Core, Option<usize>);

/// Sees the computer, and the cycles since the start.
pub type Watch = dyn FnMut(&Computer, u64);

/// Follows programs of the shell.
pub struct Trace {
    /// Their names, without directory and extension.
    pub programs: Vec<String>,
    /// Sees the processor before each instruction, and which of the programs
    /// runs, if one does.
    pub see: Box<Follow>,
}

/// How a session is set up. Without a root there are no files.
#[derive(Default)]
pub struct Options {
    /// The mounted root.
    pub fs: Option<Fs>,
    /// Where to start instead of the monitor, such as `SHELL`.
    pub start: Option<u16>,
    /// Keys that are typed before any other, such as a line for the shell.
    pub typed: Vec<u8>,
    /// Ends the session at the first stop at or after this many cycles, unless
    /// 0. Until then the end of piped input does not stop a program.
    pub cycle_limit: u64,
    pub keyboard: Option<Box<dyn Keyboard>>,
    /// Shows the page while a program has the full screen, and in a window
    /// always.
    pub screen: Option<Box<dyn Screen>>,
    pub hooks: Option<Box<dyn RunHooks>>,
    /// Is told the name of each program the shell loads or runs, without its
    /// directory and extension.
    pub title: Option<Listener<str>>,
    /// Is told the cycle count at each slice of a run, so sound keeps coming
    /// from a program that never stops. It does not pace.
    pub advance_sound: Option<Box<dyn FnMut(u64)>>,
    /// Sees the computer each time a screen is ready to be seen: at a program's
    /// BRK, a timer halt, and a wait for a key.
    pub frame: Option<Listener<Computer>>,
    /// Sees the computer, and the cycles since the start, at each stop. There is
    /// one at least every `WATCH_SLICE` instructions.
    pub watch: Option<Box<Watch>>,
    pub trace: Option<Trace>,
    /// Debugs programs of the shell.
    pub editor: Option<Box<dyn Editor>>,
}

/// The processor without its memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registers {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub s: u8,
    pub pc: u16,
    pub n: bool,
    pub v: bool,
    pub d: bool,
    pub i: bool,
    pub z: bool,
    pub c: bool,
    pub cycles: u64,
}

impl Registers {
    pub fn of(core: &Core) -> Self {
        Registers {
            a: core.a,
            x: core.x,
            y: core.y,
            s: core.s,
            pc: core.pc,
            n: core.n,
            v: core.v,
            d: core.d,
            i: core.i,
            z: core.z,
            c: core.c,
            cycles: core.cycles,
        }
    }

    fn restore(self, core: &mut Core) {
        (core.a, core.x, core.y, core.s) = (self.a, self.x, self.y, self.s);
        (core.pc, core.cycles) = (self.pc, self.cycles);
        (core.n, core.v, core.d) = (self.n, self.v, self.d);
        (core.i, core.z, core.c) = (self.i, self.z, self.c);
    }

    /// Writes what the monitor's R shows.
    fn show(self, core: &mut Core) {
        let [low, high] = self.pc.to_le_bytes();
        let [c0, c1, c2, ..] = self.cycles.to_le_bytes();
        let shown = [self.a, self.n.into(), self.z.into(), low, high, c0, c1, c2];
        core.memory[0x2f..0x37].copy_from_slice(&shown);
    }
}

/// Counts the cycles of a session. The monitor puts the processor's count back
/// after a GO; the cycles the GO used still count.
#[derive(Default)]
struct Meter {
    limit: u64,
    elapsed: u64,
    last: u64,
}

impl Meter {
    /// Adds the cycles since the last call, and reports whether the limit is
    /// reached.
    fn count(&mut self, now: u64) -> bool {
        self.elapsed += now.saturating_sub(self.last);
        self.last = now;
        self.limit != 0 && self.elapsed >= self.limit
    }
}

/// A session with a computer.
pub struct Host {
    pub computer: Computer,
    terminal: Shared<Terminal>,
    fs: Option<Shared<Fs>>,
    /// The registers of the monitor's user.
    shadow: Registers,
    /// The shell program that runs, as it was typed.
    program: Option<Vec<u8>>,
    screen: Option<Box<dyn Screen>>,
    /// The screen is a window, which shows every wait for a key.
    window: bool,
    hooks: Option<Box<dyn RunHooks>>,
    title: Option<Listener<str>>,
    advance_sound: Option<Box<dyn FnMut(u64)>>,
    frame: Option<Listener<Computer>>,
    watch: Option<Box<Watch>>,
    trace: Option<Trace>,
    /// Which of the programs to trace it is that runs.
    traced: Option<usize>,
    meter: Meter,
    debugger: Debugger,
    /// The machine as the shell started the last program from it.
    launch: Option<Core>,
    /// The program that dbx or an editor watches.
    debuggee: Option<Debuggee>,
    editor: Option<Box<dyn Editor>>,
    /// The editor has asked for a stop.
    pauses: bool,
    closed: bool,
}

/// Runs a session on a terminal until it or its input ends.
pub fn start(
    computer: Computer,
    input: impl Read + Send + 'static,
    out: Output,
    mut options: Options,
) -> Host {
    let limited = options.cycle_limit != 0;
    let keyboard = options.keyboard.take();
    options.keyboard = keyboard.or_else(|| Some(Box::new(Terminals::new(input, limited))));
    let screen = options.screen.take();
    options.screen = screen.or_else(|| Some(Box::new(AnsiScreen { out: out.clone() })));
    let mut host = Host::new(computer, out, options);
    host.run(true);
    host
}

/// Runs a session on a text window, whose screen is painted before every wait
/// for a key. The page is cleared to light gray on black first, so that the
/// monitor's text can be seen.
pub fn start_window(mut computer: Computer, options: Options) -> Host {
    clear_page(&mut computer);
    let mut host = Host::new(computer, Rc::new(RefCell::new(sink())), options);
    host.window = true;
    host.run(true);
    host
}

/// Clears the text page with the ROM. Registers are kept.
pub fn clear_page(computer: &mut Computer) {
    let registers = Registers::of(&computer.cpu.core);
    let options = RunOptions {
        limit: HOST_LIMIT,
        ..RunOptions::default()
    };
    computer.cpu.call_from_memory(COLD_CLEAR, options);
    registers.restore(&mut computer.cpu.core);
}

impl Host {
    /// Sets up a session. Its keys come from `type_line` and `keys`.
    pub fn new(mut computer: Computer, out: Output, options: Options) -> Self {
        let core = &mut computer.cpu.core;
        let shadow = Registers::of(core);
        shadow.show(core);
        core.pc = options.start.unwrap_or(MON);
        let meter = Meter {
            limit: options.cycle_limit,
            elapsed: 0,
            last: core.cycles,
        };
        let terminal = Rc::new(RefCell::new(Terminal {
            out,
            queue: translate_keys(&options.typed).into(),
            keyboard: options.keyboard,
            waits: false,
            full: false,
            slice: match (&options.watch, meter.limit) {
                (Some(_), _) => WATCH_SLICE,
                (None, 0) => SLICE,
                _ => LIMIT_SLICE,
            },
        }));
        let fs = options.fs.map(|fs| Rc::new(RefCell::new(fs)));
        if let Some(fs) = &fs {
            files::connect(&mut computer.cpu.bus, fs, &terminal);
        }
        Host {
            computer,
            terminal,
            fs,
            shadow,
            program: None,
            screen: options.screen,
            window: false,
            hooks: options.hooks,
            title: options.title,
            advance_sound: options.advance_sound,
            frame: options.frame,
            watch: options.watch,
            trace: options.trace,
            traced: None,
            meter,
            debugger: Debugger::default(),
            launch: None,
            debuggee: None,
            editor: options.editor,
            pauses: false,
            closed: false,
        }
    }

    /// Types a line and Return, and runs until the next wait for a key.
    pub fn type_line(&mut self, line: &str) {
        let end = if line.ends_with(['\n', '\r']) {
            ""
        } else {
            "\r"
        };
        let keys = line.bytes().chain(end.bytes()).map(normalize_key);
        self.terminal.borrow_mut().queue.extend(keys);
        self.run(false);
    }

    /// Types the bytes of a terminal, with its sequences for arrows, and runs
    /// until the next wait for a key.
    pub fn keys(&mut self, raw: &[u8]) {
        let keys = translate_keys(raw);
        self.terminal.borrow_mut().queue.extend(keys);
        self.run(false);
    }

    /// Reports whether a full-screen program (vi) has the screen.
    pub fn full_screen(&self) -> bool {
        self.terminal.borrow().full
    }

    /// The registers as the monitor's user has them.
    pub fn registers(&self) -> Registers {
        self.shadow
    }

    /// Reports whether the session has ended by itself, not with its input.
    pub fn closed(&self) -> bool {
        self.closed
    }

    fn core(&mut self) -> &mut Core {
        &mut self.computer.cpu.core
    }

    fn run_hosted(&mut self) -> Outcome {
        let terminal = &self.terminal;
        let slice = terminal.borrow().slice;
        let (follower, traced) = (&mut self.trace, self.traced);
        let mut trace = |cpu: &mut Cpu<Devices>| {
            if let Some(follower) = follower {
                (follower.see)(&cpu.core, traced);
            }
            terminal::mirror(terminal, cpu);
        };
        let mut debuggee = self.debuggee.as_mut().filter(|program| program.runs());
        let watched = debuggee.is_some();
        let mut see = |cpu: &mut Cpu<Devices>| {
            let program = debuggee.as_mut();
            program.is_some_and(|program| program.see(&mut cpu.core))
        };
        let mut read_key = || terminal.borrow_mut().queue.pop_front();
        let mut options = HostedOptions {
            limit: HOST_LIMIT,
            slice,
            halts: true,
            trace: Some(&mut trace),
            stop: if watched { Some(&mut see) } else { None },
            read_key: Some(&mut read_key),
        };
        self.computer.run_hosted(0xffff, &mut options)
    }

    /// Runs until the session ends or needs a key that is not there. With
    /// `wait` it waits for the keyboard.
    fn run(&mut self, wait: bool) {
        self.terminal.borrow_mut().waits = wait;
        while !self.closed {
            let result = self.run_hosted();
            let cycles = self.core().cycles;
            let ends = self.meter.count(cycles);
            if let Some(watch) = &mut self.watch {
                watch(&self.computer, self.meter.elapsed);
            }
            if ends {
                self.closed = true;
                return;
            }
            let go_on = match result.stop {
                Stop::Slice => {
                    if let Some(advance) = &mut self.advance_sound {
                        advance(cycles);
                    }
                    self.break_program();
                    true
                }
                Stop::Halt => {
                    // It takes no key; only an interrupt stops the program.
                    self.show_frame();
                    self.break_program();
                    true
                }
                Stop::Pause if self.core().pc == KEY_WAIT => self.wait_for_key(),
                Stop::Pause => self.serve(),
                Stop::Break => {
                    self.halt(Halt::Asked);
                    true
                }
                _ if self.program.is_some() => self.step_program(result, wait),
                _ => {
                    self.closed = true;
                    false
                }
            };
            if !go_on {
                return;
            }
        }
    }

    fn paint(&mut self) {
        if let Some(screen) = &mut self.screen
            && (self.window || self.terminal.borrow().full)
        {
            screen.paint(&self.computer);
        }
    }

    fn report_frame(&mut self) {
        if let Some(frame) = &mut self.frame {
            frame(&self.computer);
        }
    }

    /// Paces the clock and paints the screen at a BRK or a halt.
    fn show_frame(&mut self) {
        let cycles = self.core().cycles;
        if let Some(hooks) = &mut self.hooks {
            hooks.sync(cycles);
        }
        self.paint();
        self.report_frame();
    }

    fn wait_for_key(&mut self) -> bool {
        self.paint();
        self.report_frame();
        let key = if self.editor.is_some() {
            match self.wait_for_both() {
                Try::Key(key) => Some(key),
                Try::Closed => None,
                // The editor has changed what comes next.
                Try::Empty => return true,
            }
        } else {
            self.terminal.borrow_mut().wait_key()
        };
        if !fill_key(self.core(), key) {
            return false;
        }
        if self.program.is_some() {
            self.start_hooks();
        }
        true
    }

    /// Waits for a key while an editor may ask for something.
    fn wait_for_both(&mut self) -> Try {
        loop {
            self.serve_editor(Duration::ZERO);
            if self.core().pc != KEY_WAIT || self.pause_program() {
                return Try::Empty;
            }
            match self.terminal.borrow_mut().wait_key_for(LOOK) {
                Try::Empty => {}
                found => return found,
            }
        }
    }

    fn start_hooks(&mut self) {
        let cycles = self.core().cycles;
        if let Some(hooks) = &mut self.hooks {
            hooks.start(cycles);
        }
    }

    fn interrupted(&mut self) -> bool {
        self.hooks.as_mut().is_some_and(|hooks| hooks.interrupted())
    }

    fn break_program(&mut self) {
        self.serve_editor(Duration::ZERO);
        self.pause_program();
        if self.program.is_some() && self.interrupted() {
            self.stop_program("interrupted", STATUS_INTERRUPTED);
        }
    }

    /// Handles a stop while a shell program runs. BRK ends a frame: show the
    /// page, pace the clock, latch a key that is there, and go on after the
    /// BRK. Ctrl+C or any other stop returns to the shell's prompt. The result
    /// is false when no key is there and the session must not wait.
    fn step_program(&mut self, result: Outcome, wait: bool) -> bool {
        if result.stop != Stop::Brk {
            let reason = format!("stopped at ${:04X} ({})", self.core().pc, result.stop);
            self.stop_program(&reason, STATUS_CRASHED);
            return true;
        }
        self.show_frame();
        self.serve_editor(Duration::ZERO);
        if self.program.is_none() {
            return true;
        }
        self.pause_program();
        let key = self.terminal.borrow_mut().poll_key();
        if key == Try::Closed || self.interrupted() {
            self.stop_program("interrupted", STATUS_INTERRUPTED);
            return true;
        }
        match key {
            Try::Key(key) => fill_key(self.core(), Some(key)),
            _ => wait,
        }
    }

    /// Abandons the program and resumes the shell where it prints
    /// "name: reason", keeps the status for $? and prompts again.
    fn stop_program(&mut self, reason: &str, status: u8) {
        let halts = |program: &Debuggee| program.runs() && !(program.edited && program.loads());
        if self.debuggee.as_ref().is_some_and(halts) {
            let interrupted = status == STATUS_INTERRUPTED;
            self.halt(if interrupted {
                Halt::Interrupted
            } else {
                Halt::Crashed(reason)
            });
            return;
        }
        self.edited_ended(status);
        let name = self.program.clone().unwrap_or_default();
        let text = [&name, &b": "[..], reason.as_bytes()].concat();
        put_string(self.core(), IO_BUF, &text);
        self.core().memory[EXIT_STATUS] = status;
        self.end_program();
        self.reset_devices();
        self.core().pc = SHELL_ABORT;
    }

    /// Stops the timer, so that no interrupt reaches memory that a program or a
    /// GO left (ADR 0113), the sound they left on, and what the joystick and
    /// the mouse kept for them. The ROM is back (ADR 0158).
    fn reset_devices(&mut self) {
        self.computer.cpu.bus.reset_timer();
        self.computer.cpu.bus.reset_pad();
        self.computer.cpu.bus.reset_high_ram();
        self.computer.reset_sound();
    }

    /// Forgets the running program, if any, and tells the hooks.
    fn end_program(&mut self) {
        self.traced = None;
        self.debuggee.take_if(|program| !program.edited); // dbx has ended
        if self.program.take().is_some()
            && let Some(hooks) = &mut self.hooks
        {
            hooks.done();
        }
    }

    /// Serves the request at YIELD. The result is false when the session ends.
    fn serve(&mut self) -> bool {
        let request = self.core().memory[REQ_BYTE];
        match request {
            // The monitor's X or Q, after the shell's mon: back to the shell.
            REQ_EXIT if self.fs.is_some() => {
                self.debugger.forget();
                self.core().pc = SHELL_WARM;
            }
            REQ_EXIT | REQ_SHELL_EXIT => {
                self.closed = true;
                return false;
            }
            REQ_CLOSE | REQ_STAGE_DONE if self.debuggee.as_ref().is_some_and(Debuggee::swaps) => {
                self.debuggee_ended(request);
                return true;
            }
            REQ_DBX..=REQ_DBX_LAST => {
                self.serve_dbx(request);
                return true;
            }
            REQ_SCREEN_ON => self.set_full(true),
            REQ_SCREEN_OFF => self.set_full(false),
            _ if self.serve_debugger(request) => {}
            _ => {
                if matches!(request, REQ_CLOSE | REQ_STAGE_DONE) {
                    let status = self.core().memory[EXIT_STATUS];
                    self.edited_ended(status);
                }
                self.core().memory[ERRNO] = self.serve_shell(request);
            }
        }
        self.core().memory[REQ_BYTE] = 0;
        true
    }

    fn set_full(&mut self, on: bool) {
        let was = std::mem::replace(&mut self.terminal.borrow_mut().full, on);
        if let Some(screen) = &mut self.screen
            && was != on
        {
            if on { screen.enter() } else { screen.leave() }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_meter_counts_only_forward() {
        let mut meter = Meter {
            limit: 150,
            elapsed: 0,
            last: 1000,
        };
        let cycles = [1000, 1100, 1050, 1099, 1100];
        assert_eq!(
            cycles.map(|now| meter.count(now)),
            [false, false, false, false, true]
        );
        assert!(!Meter::default().count(1 << 40));
    }
}
