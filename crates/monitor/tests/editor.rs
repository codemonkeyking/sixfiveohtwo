//! What an editor may ask of the session (ADR 0192), without a connection.
mod common;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use common::*;
use six_debug::{Editor, Event, Go, Machine, Reason};
use six_monitor::Options;

/// Starts a program and pauses it before it can run, and has it go on at a stop.
struct Hasty {
    file: PathBuf,
    started: bool,
    events: Rc<RefCell<Vec<Event>>>,
}

impl Editor for Hasty {
    fn serve(&mut self, machine: &mut dyn Machine, _most: Duration) {
        if !self.started && machine.open(&self.file).is_ok() {
            machine.start("", false).unwrap();
            machine.pause();
            self.started = true;
        } else if machine.stopped().is_some() {
            // It is stopped already, so this asks for nothing.
            machine.pause();
            machine.go(Go::On);
        }
    }

    fn tell(&mut self, event: Event) {
        self.events.borrow_mut().push(event);
    }
}

#[test]
fn a_pause_before_the_program_runs_stops_it_at_its_first_line() {
    let root = root_with(&[("s.asm", "* = $0A00\nmain:\n  LDX #2\n  RTS\n")]);
    let events = Rc::default();
    let editor = Hasty {
        file: root.join("s.asm"),
        started: false,
        events: Rc::clone(&events),
    };
    let options = Options {
        fs: Some(mount(root.path())),
        start: Some(six_monitor::SHELL),
        editor: Some(Box::new(editor)),
        ..Options::default()
    };
    let mut session = boot(root, options);
    session.enter("");
    assert_eq!(
        *events.borrow(),
        [Event::Stopped(Reason::Entry), Event::Ended(0)],
        "{}",
        session.output()
    );
}
