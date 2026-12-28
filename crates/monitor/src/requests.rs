//! The requests of the shell (ADR 0065). It stores one of these at $93 and
//! calls YIELD; arguments and results sit in zero page $A0-$AF and data in
//! IOBUF.

use six_cpu::Core;
use six_osfs::{Bank, Errno, Fs, Program, Refusal, is_shell};

use crate::Host;

/// The monitor's X and Q.
pub(crate) const REQ_EXIT: u8 = 4;
pub(crate) const REQ_SCREEN_ON: u8 = 9;
pub(crate) const REQ_SCREEN_OFF: u8 = 10;
/// Closes every file, before a prompt.
pub(crate) const REQ_CLOSE: u8 = 16;
/// Finds the program of a command.
const REQ_EXEC: u8 = 21;
/// Turns the full screen on or off.
const REQ_SCREEN: u8 = 22;
/// Ends the session from the shell's exit built-in.
pub(crate) const REQ_SHELL_EXIT: u8 = 23;
/// Finds a file by its path for mon, without running it.
const REQ_LOAD: u8 = 24;
/// Opens the < > and pipe files of the stage the shell is about to run, from
/// the flags in OMODE (ADR 0068, 0101).
const REQ_LINE: u8 = 27;
/// Ends one stage. The shell runs the queue itself (ADR 0106).
pub(crate) const REQ_STAGE_DONE: u8 = 28;
// The numbers of system calls that the file port serves now (ADR 0099).
const FIRST_CALL: u8 = 13;
const REQ_REMOVE: u8 = 26;
const LAST_CALL: u8 = 30;

// The zero page and the buffer of a request.
const PATH: u16 = 0xa0;
pub(crate) const MODE: usize = 0xa3;
pub(crate) const COUNT: u16 = 0xa4;
pub(crate) const ERRNO: usize = 0xa6;
/// The exit status of a program.
pub(crate) const EXIT_STATUS: usize = 0xad;
/// The statuses of a program that Ctrl+C or a crash stopped, as in sh.
pub(crate) const STATUS_INTERRUPTED: u8 = 130;
pub(crate) const STATUS_CRASHED: u8 = 132;
const DIR_FLAG: usize = 0xa7;
pub(crate) const ENTRY: usize = 0xab;
pub(crate) const IO_BUF: u16 = 0x0400;

/// Tells the shell that the host found an image: its path is the text, and the
/// shell's loader reads it (ADR 0108). It is not a Linux error.
pub(crate) const EIMAGE: u8 = 201;
/// Tells the shell that a source must be built by run (ADR 0100). It is not a
/// Linux error.
const EBUILD: u8 = 200;

// Flags in OMODE for `REQ_LINE`.
/// Input comes from the previous stage's pipe file.
const STAGE_PIPE_IN: u8 = 1;
/// Output goes to a new pipe file.
const STAGE_PIPE_OUT: u8 = 2;
/// Input comes from the file at PATH.
const STAGE_IN: u8 = 4;
/// Output goes to the file at COUNT, a pointer.
const STAGE_OUT: u8 = 8;
/// Its output goes to the end of the file.
const STAGE_APPEND: u8 = 16;

pub(crate) fn word(core: &Core, addr: u16) -> u16 {
    let at = |addr: u16| core.memory[usize::from(addr)];
    u16::from_le_bytes([at(addr), at(addr.wrapping_add(1))])
}

/// Reads the string that the pointer at `pointer` has, up to its NUL and at
/// most 255 bytes.
pub(crate) fn string(core: &Core, pointer: u16) -> Vec<u8> {
    let from = word(core, pointer);
    let bytes = (0..255).map(|i| core.memory[usize::from(from.wrapping_add(i))]);
    bytes.take_while(|&b| b != 0).collect()
}

/// Writes a string and a NUL, cut to 255 bytes.
pub(crate) fn put_string(core: &mut Core, addr: u16, text: &[u8]) {
    let text = &text[..text.len().min(255)];
    let at = usize::from(addr);
    core.memory[at..at + text.len()].copy_from_slice(text);
    core.memory[at + text.len()] = 0;
}

/// The name of a program without its directory and extension.
fn title(path: &[u8]) -> String {
    let base = path.rsplit(|&b| b == b'/').next().unwrap_or(path);
    let dot = base.iter().rposition(|&b| b == b'.');
    String::from_utf8_lossy(&base[..dot.unwrap_or(base.len())]).into_owned()
}

fn number(result: Result<(), Errno>) -> u8 {
    result.map_or_else(u8::from, |()| 0)
}

/// Opens what the flags ask for. An error has the path.
fn redirect(core: &Core, fs: &mut Fs) -> Result<(), (Errno, Vec<u8>)> {
    let mode = core.memory[MODE];
    let pipe = |errno| (errno, b"pipe".to_vec());
    if mode & STAGE_PIPE_IN != 0 {
        fs.pipe_in().map_err(pipe)?;
    } else if mode & STAGE_IN != 0 {
        let path = string(core, PATH);
        fs.redirect_in(&path).map_err(|errno| (errno, path))?;
    }
    if mode & STAGE_PIPE_OUT != 0 {
        fs.pipe_out().map_err(pipe)?;
    } else if mode & STAGE_OUT != 0 {
        let path = string(core, COUNT);
        let append = mode & STAGE_APPEND != 0;
        fs.redirect_out(&path, append)
            .map_err(|errno| (errno, path))?;
    }
    Ok(())
}

impl Host {
    /// Performs one request of the shell and gives its error number.
    pub(crate) fn serve_shell(&mut self, request: u8) -> u8 {
        match request {
            REQ_SCREEN => {
                let on = self.core().memory[MODE] != 0;
                self.set_full(on);
                0
            }
            REQ_LINE => number(self.open_stage()),
            REQ_STAGE_DONE => {
                self.end_stage();
                0
            }
            FIRST_CALL..REQ_SCREEN | REQ_LOAD | REQ_REMOVE..=LAST_CALL if self.fs.is_some() => {
                match request {
                    REQ_CLOSE => {
                        self.end_program();
                        self.close_files();
                        0
                    }
                    REQ_LOAD => self.load(),
                    REQ_EXEC => self.exec(),
                    _ => 0,
                }
            }
            _ => Errno::ENOSYS.into(),
        }
    }

    /// Closes every file, redirect and pipe, so a message reaches the screen.
    fn close_files(&mut self) {
        if let Some(fs) = &self.fs {
            fs.borrow_mut().close_all();
        }
        self.computer.cpu.bus.set_hold(false);
    }

    /// Opens the redirects and pipe ends of the stage the shell is about to run
    /// (the shell parses the line, ADR 0101). The path of one that fails is left
    /// in IOBUF.
    fn open_stage(&mut self) -> Result<(), Errno> {
        let core = &mut self.computer.cpu.core;
        let Some(fs) = &self.fs else {
            put_string(core, IO_BUF, b"");
            return Err(Errno::EINVAL);
        };
        let result = redirect(core, &mut fs.borrow_mut());
        result.map_err(|(errno, path)| {
            self.close_files();
            put_string(self.core(), IO_BUF, &path);
            errno
        })
    }

    /// Ends the program and, when the shell is in a pipeline (OMODE is not 0),
    /// closes the stage's redirects. The shell reads the exit status and runs
    /// its own queue (ADR 0106).
    fn end_stage(&mut self) {
        let core = self.core();
        let pipeline = core.memory[MODE] != 0;
        core.memory[usize::from(COUNT)..][..2].fill(0);
        core.memory[DIR_FLAG] = 0;
        self.end_program();
        self.reset_devices();
        if let Some(fs) = &self.fs
            && pipeline
        {
            fs.borrow_mut().stage_done();
            self.computer.cpu.bus.set_hold(false);
        }
    }

    /// Asks the root for the program that PATH names, and leaves the path of
    /// its image or source in IOBUF, or the text of an error that its number
    /// does not explain.
    fn find(
        &mut self,
        path: &[u8],
        find: fn(&mut Fs, &Bank, &[u8]) -> Result<Program, Refusal>,
    ) -> u8 {
        let core = &mut self.computer.cpu.core;
        let fs = self.fs.as_ref();
        let found = fs.map(|fs| find(&mut fs.borrow_mut(), &core.memory, path));
        let (errno, text) = match found {
            Some(Ok(Program::Image(path))) => (EIMAGE, path),
            Some(Ok(Program::Build(path))) => (EBUILD, path),
            Some(Err(refusal)) => (refusal.errno.into(), refusal.text.into_bytes()),
            None => (Errno::ENOSYS.into(), Vec::new()),
        };
        put_string(core, IO_BUF, &text);
        errno
    }

    pub(crate) fn set_title(&mut self, path: &[u8]) {
        if let Some(set) = &mut self.title {
            set(&title(path));
        }
    }

    fn load(&mut self) -> u8 {
        let path = string(self.core(), PATH);
        let errno = self.find(&path, Fs::load);
        if errno == EIMAGE && !is_shell(&path) {
            self.set_title(&path);
        }
        if errno == EIMAGE {
            let names = self.fs.as_ref().and_then(|fs| fs.borrow().names(&path));
            self.debugger.load(names.unwrap_or_default());
        }
        errno
    }

    fn exec(&mut self) -> u8 {
        self.launch = Some(self.core().clone());
        let path = string(self.core(), PATH);
        let staged = self.stage_edited(&path);
        let errno = if staged {
            EIMAGE
        } else {
            self.find(&path, Fs::exec)
        };
        if errno != EIMAGE {
            self.close_files();
            return errno;
        }
        self.core().memory[ENTRY..ENTRY + 2].fill(0); // the loader sets it
        self.set_title(&path);
        let trace = self.trace.as_ref();
        self.traced = trace.and_then(|trace| {
            let mut programs = trace.programs.iter();
            programs.position(|name| *name == title(&path))
        });
        self.program = Some(path);
        self.start_hooks();
        errno
    }
}
