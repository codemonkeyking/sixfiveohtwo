//! What an editor and the machine have to do with each other (ADR 0192).

use std::path::Path;
use std::time::Duration;

use six_cpu::Core;

use crate::{Debug, Go, Reason};

/// The session, as an editor uses it. It debugs one program at a time.
pub trait Machine {
    /// Builds the source at a path of the host. It does not run yet.
    fn open(&mut self, file: &Path) -> Result<(), String>;
    /// Has the shell run it with these arguments, as they are typed. With
    /// `entry` it stops at its first line.
    fn start(&mut self, arguments: &str, entry: bool) -> Result<(), String>;
    /// The program that is open.
    fn debug(&mut self) -> Option<&mut Debug>;
    fn core(&self) -> &Core;
    /// The program and the processor, if it is stopped.
    fn stopped(&self) -> Option<(&Debug, &Core)>;
    /// Has a program that is stopped go on.
    fn go(&mut self, how: Go);
    /// Stops the program soon.
    fn pause(&mut self);
    /// Forgets the program. If it runs, the shell prompts again.
    fn end(&mut self);
}

/// What became of the program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Stopped(Reason),
    /// It was interrupted, by the editor or with Ctrl+C.
    Paused,
    /// It cannot go on, for this reason.
    Crashed(String),
    /// It has ended with this status.
    Ended(u8),
}

/// The other side of the connection.
pub trait Editor {
    /// Does what the editor asks for, and waits for it at most this long.
    fn serve(&mut self, machine: &mut dyn Machine, most: Duration);
    /// Tells the editor of something.
    fn tell(&mut self, event: Event);
}
