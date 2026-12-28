//! What an editor may do with the session (ADR 0192). It types the command of
//! a program into the shell, and the program stays in the machine at a stop.

use std::path::Path;
use std::time::Duration;

use six_cpu::Core;
use six_debug::{Debug, Event, Go, Machine};
use six_osfs::{IMAGE_STAGE, SHELL_BASE, SHELL_END};

use crate::dbx::{Debuggee, Halt, State};
use crate::keys::{KEY_BACKSPACE, KEY_END};
use crate::requests::*;
use crate::{Host, KEY_WAIT};

/// How long the session waits for the editor before it looks at the window.
pub(crate) const LOOK: Duration = Duration::from_millis(10);
/// The stack pointer while the shell waits for a line.
const PROMPT_STACK: u8 = 0xf9;
/// How many characters the line of the shell has.
const LINE_LENGTH: usize = 0xb0;
/// The longest command that is typed.
const LONGEST: usize = 200;

impl Host {
    /// Lets the editor do what it wants now, or wait for it a while.
    pub(crate) fn serve_editor(&mut self, most: Duration) {
        if let Some(mut editor) = self.editor.take() {
            editor.serve(self, most);
            self.editor = Some(editor);
        }
    }

    fn tell_editor(&mut self, event: Event) {
        if let Some(editor) = &mut self.editor {
            editor.tell(event);
        }
    }

    /// The program of the editor, if it has got to this state.
    fn edited(&self) -> Option<&Debuggee> {
        self.debuggee.as_ref().filter(|program| program.edited)
    }

    /// Stops the program if the editor has asked for it.
    pub(crate) fn pause_program(&mut self) -> bool {
        let asked = std::mem::take(&mut self.pauses);
        let runs = self
            .edited()
            .is_some_and(|program| program.state == State::Runs);
        if asked && runs {
            self.halt(Halt::Interrupted);
        }
        asked && runs
    }

    /// Has the loader read the image of a program that the editor started.
    /// Reports whether this is one.
    pub(crate) fn stage_edited(&mut self, path: &[u8]) -> bool {
        let program = self.debuggee.as_mut();
        let armed = |program: &&mut Debuggee| program.state == State::Armed;
        let Some(program) = program.filter(armed).filter(|program| program.path == path) else {
            return false;
        };
        program.state = State::Loads;
        let image = program.image.clone();
        if let Some(fs) = &self.fs {
            fs.borrow_mut().stage_image(image);
        }
        put_string(self.core(), IO_BUF, IMAGE_STAGE.as_bytes());
        true
    }

    /// Waits at a stop until the editor has the program go on or ends it.
    pub(crate) fn wait_for_editor(&mut self, why: Halt) {
        let reason = self
            .debuggee
            .as_ref()
            .and_then(|program| program.debug.reason());
        let event = match (why, reason) {
            (Halt::Asked, Some(reason)) => Event::Stopped(reason),
            (Halt::Asked | Halt::Interrupted, _) => Event::Paused,
            (Halt::Crashed(text), _) => Event::Crashed(text.to_owned()),
        };
        if let Some(program) = &mut self.debuggee {
            program.state = State::Stopped;
        }
        self.computer.reset_sound();
        self.paint();
        self.tell_editor(event);
        while self
            .edited()
            .is_some_and(|program| program.state == State::Stopped)
        {
            self.serve_editor(LOOK);
            // Ctrl+C, or the window has been closed.
            if self.interrupted() {
                self.end();
                self.tell_editor(Event::Ended(STATUS_INTERRUPTED));
            }
        }
    }

    /// The program of the editor has come to its end.
    pub(crate) fn edited_ended(&mut self, status: u8) {
        // The shell has read the command, but made nothing of it.
        let read = self.terminal.borrow().queue.is_empty();
        let ends = |program: &Debuggee| program.runs() || program.state == State::Armed && read;
        if self.edited().is_some_and(ends) {
            self.debuggee = None;
            self.tell_editor(Event::Ended(status));
        }
    }

    /// Fails unless the shell waits for a line.
    fn at_prompt(&self) -> Result<(), String> {
        if let Some(name) = &self.program {
            let name = String::from_utf8_lossy(name);
            return Err(format!("another program runs: {name}"));
        }
        let core = &self.computer.cpu.core;
        let shell = |at: u16| (SHELL_BASE..SHELL_END).contains(&word(core, at));
        let waits = core.pc == KEY_WAIT && core.s == PROMPT_STACK && shell(0x01fe) && shell(0x01fc);
        if waits {
            Ok(())
        } else {
            Err("the shell is busy".into())
        }
    }
}

impl Machine for Host {
    fn open(&mut self, file: &Path) -> Result<(), String> {
        self.at_prompt()?;
        let fs = self.fs.as_ref().ok_or("no files")?.borrow();
        let name = file.display();
        let path = fs.path_of(file);
        let path = path.ok_or_else(|| format!("{name} is not in the root"))?;
        if !path
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || b"/._-+".contains(b))
        {
            return Err(format!(
                "{name}: the shell cannot run a path with such characters"
            ));
        }
        let built = fs.build_to_debug(&self.computer.cpu.core.memory, &path);
        let built = built.map_err(|refusal| refusal.describe(&name.to_string()))?;
        drop(fs);
        let mut program = Debuggee::new(built);
        program.edited = true;
        self.debuggee = Some(program);
        Ok(())
    }

    fn start(&mut self, arguments: &str, entry: bool) -> Result<(), String> {
        self.at_prompt()?;
        let program = self.debuggee.as_mut().ok_or("no program")?;
        let line = [&program.path, &b" "[..], arguments.as_bytes()].concat();
        let line = line.trim_ascii_end().to_vec();
        if !line.iter().all(|b| matches!(b, b' '..=b'~')) || line.len() > LONGEST {
            return Err("the shell cannot read these arguments".into());
        }
        program.state = State::Armed;
        program.entry |= entry;
        self.pauses = false;
        // What somebody has begun to type goes.
        let typed = usize::from(self.computer.cpu.core.memory[LINE_LENGTH]);
        let keys = [KEY_END].into_iter().chain([KEY_BACKSPACE].repeat(typed));
        let keys = keys.chain(line).chain(*b"\r");
        self.terminal.borrow_mut().queue.extend(keys);
        Ok(())
    }

    fn debug(&mut self) -> Option<&mut Debug> {
        let program = self.debuggee.as_mut().filter(|program| program.edited);
        program.map(|program| &mut program.debug)
    }

    fn core(&self) -> &Core {
        &self.computer.cpu.core
    }

    fn stopped(&self) -> Option<(&Debug, &Core)> {
        let program = self
            .edited()
            .filter(|program| program.state == State::Stopped)?;
        Some((&program.debug, &self.computer.cpu.core))
    }

    fn go(&mut self, how: Go) {
        if let Some(program) = &mut self.debuggee {
            program.debug.go(how);
            program.state = State::Runs;
        }
        self.start_hooks();
    }

    fn pause(&mut self) {
        match &mut self.debuggee {
            Some(program) if program.edited && program.state == State::Runs => self.pauses = true,
            // It does not run yet, so it stops as soon as it does.
            Some(program) if program.edited && program.state != State::Stopped => {
                program.entry = true;
            }
            _ => {}
        }
    }

    fn end(&mut self) {
        let Some(program) = self.debuggee.take_if(|program| program.edited) else {
            return;
        };
        if !matches!(program.state, State::Idle | State::Armed) {
            self.stop_program("stopped by the editor", STATUS_INTERRUPTED);
        }
    }
}
