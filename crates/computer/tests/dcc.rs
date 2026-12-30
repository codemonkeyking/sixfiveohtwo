//! The registers of the DCC port, with a line of the test's own (ADR 0201).
mod common;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use common::*;
use six_computer::Computer;
use six_computer::dcc::*;
use six_computer::serial::Line;
use std::time::{Duration, Instant};

#[derive(Default)]
struct Wire {
    sent: String,
    coming: VecDeque<u8>,
    gone: bool,
    full: bool,
}

#[derive(Clone, Default)]
struct Fake(Rc<RefCell<Wire>>);

impl Line for Fake {
    fn send(&mut self, b: u8, _: bool) {
        self.0.borrow_mut().sent.push(b.into());
    }

    fn receive(&mut self, _: bool) -> Option<u8> {
        self.0.borrow_mut().coming.pop_front()
    }

    fn connected(&mut self) -> bool {
        !self.0.borrow().gone
    }

    fn has_room(&mut self) -> bool {
        !self.0.borrow().full
    }
}

impl Fake {
    fn say(&self, text: &str) {
        self.0.borrow_mut().coming.extend(text.bytes());
    }
}

fn on_track() -> (Computer, Fake) {
    let m = machine();
    let fake = Fake::default();
    m.cpu.bus.dcc().attach(Some(Box::new(fake.clone())));
    (m, fake)
}

/// The next event: its kind, number and value.
fn event(m: &mut Computer) -> Option<(u8, u16, u8)> {
    if m.load(DCC_STAT) & DCC_EVENT == 0 {
        return None;
    }
    let number = u16::from_le_bytes([m.load(DCC_NUM), m.load(DCC_NUM + 1)]);
    let event = (m.load(DCC_KIND), number, m.load(DCC_VAL));
    m.store(DCC_STAT, 0);
    Some(event)
}

fn command(m: &mut Computer, command: u8, number: u16, value: u8) -> u8 {
    let [low, high] = number.to_le_bytes();
    m.store(DCC_NUM, low);
    m.store(DCC_NUM + 1, high);
    m.store(DCC_VAL, value);
    m.store(DCC_CMD, command);
    m.load(DCC_CMD)
}

#[test]
fn without_a_line_nobody_is_there() {
    let mut m = machine();
    assert_eq!(m.load(DCC_STAT), DCC_NO_LINE | DCC_NOBODY);
    assert_eq!(command(&mut m, DCC_TURNOUT, 1, 3), DCC_REFUSED);
    assert_eq!(command(&mut m, DCC_STOP, 0, 0), DCC_REFUSED);
}

#[test]
fn a_turnout_is_told_once() {
    let (mut m, fake) = on_track();
    assert_eq!(m.load(DCC_STAT), DCC_ROOM);
    // Thrown and said again, off, closed, and another one.
    fake.say("83 FE 7D\n83 FE 7D\n83 F6 75\n83 FF 7C\nBE 8F 31\n");
    // The status takes no event, however often it is read.
    for _ in 0..3 {
        assert_eq!(m.load(DCC_STAT), DCC_ROOM | DCC_EVENT);
    }
    assert_eq!(event(&mut m), Some((DCC_TURNOUT, 12, 0)));
    assert_eq!(event(&mut m), Some((DCC_TURNOUT, 12, 1)));
    assert_eq!(event(&mut m), Some((DCC_TURNOUT, 2040, 1)));
    assert_eq!(event(&mut m), None);
    assert_eq!((m.load(DCC_COUNT), m.load(DCC_ERRORS)), (5, 0));
}

#[test]
fn what_is_for_others_is_only_counted() {
    let (mut m, fake) = on_track();
    fake.say("FF 00 FF\n03 74 77\n# a comment\n\n00 00 00\n");
    assert_eq!(event(&mut m), None);
    assert_eq!((m.load(DCC_COUNT), m.load(DCC_ERRORS)), (3, 0));
}

#[test]
fn faults_are_counted() {
    let (mut m, fake) = on_track();
    fake.say("83 FE 7C\nwhat\n83 FE\n");
    fake.say(&"F".repeat(5000));
    fake.say("\n83 FE 7D\n");
    let mut told = event(&mut m);
    while told.is_none() {
        told = event(&mut m);
    }
    assert_eq!(told, Some((DCC_TURNOUT, 12, 0)));
    assert_eq!((m.load(DCC_COUNT), m.load(DCC_ERRORS)), (1, 4));
    fake.say(&"what\n".repeat(300));
    while !fake.0.borrow().coming.is_empty() {
        m.load(DCC_STAT);
    }
    assert_eq!(m.load(DCC_ERRORS), 255);
}

#[test]
fn a_stop_is_told_once_until_something_else_comes() {
    let (mut m, fake) = on_track();
    fake.say("00 71 71\n00 71 71\nFF 00 FF\n00 71 71\n03 74 77\n00 71 71\n");
    assert_eq!(event(&mut m), Some((DCC_STOP, 0, 0)));
    assert_eq!(event(&mut m), Some((DCC_STOP, 0, 0)));
    assert_eq!(event(&mut m), None);
}

#[test]
fn commands_become_packets() {
    let (mut m, fake) = on_track();
    assert_eq!(command(&mut m, DCC_TURNOUT, 12, DCC_ON), 0);
    assert_eq!(command(&mut m, DCC_TURNOUT, 12, 0), 0);
    assert_eq!(command(&mut m, DCC_TURNOUT, 2040, DCC_ON | DCC_CLOSED), 0);
    assert_eq!(command(&mut m, DCC_STOP, 0, 0), 0);
    let sent = "83 FE 7D\n83 F6 75\nBE 8F 31\n00 71 71\n";
    assert_eq!(fake.0.borrow().sent, sent);
    // The port knows what it has sent: only another state is an event.
    fake.say("83 FE 7D\n83 FF 7C\n");
    assert_eq!(event(&mut m), Some((DCC_TURNOUT, 12, 1)));
    assert_eq!(event(&mut m), None);
}

#[test]
fn commands_that_are_refused() {
    let (mut m, fake) = on_track();
    for (what, number) in [(DCC_TURNOUT, 0), (DCC_TURNOUT, 2041), (0, 1), (9, 1)] {
        assert_eq!(command(&mut m, what, number, DCC_ON), DCC_REFUSED);
    }
    fake.0.borrow_mut().full = true;
    assert_eq!(m.load(DCC_STAT), 0);
    assert_eq!(command(&mut m, DCC_STOP, 0, 0), DCC_REFUSED);
    (fake.0.borrow_mut().gone, fake.0.borrow_mut().full) = (true, false);
    assert_eq!(m.load(DCC_STAT), DCC_NOBODY);
    assert_eq!(command(&mut m, DCC_STOP, 0, 0), DCC_REFUSED);
    assert_eq!(fake.0.borrow().sent, "");
    // One that is refused was not done.
    fake.0.borrow_mut().gone = false;
    fake.say("83 FE 7D\n");
    assert_eq!(event(&mut m), Some((DCC_TURNOUT, 12, 0)));
}

#[test]
fn a_program_begins_anew() {
    let (mut m, fake) = on_track();
    fake.say("83 FE 7D\nwhat\n81 F8 79\n");
    assert_eq!(event(&mut m), Some((DCC_TURNOUT, 12, 0)));
    assert_ne!(m.load(DCC_STAT) & DCC_EVENT, 0);
    assert_eq!(command(&mut m, DCC_FORGET, 0, 0), 0);
    assert_eq!((m.load(DCC_COUNT), m.load(DCC_ERRORS)), (0, 0));
    assert_eq!(event(&mut m), None);
    fake.say("83 FE 7D\n");
    assert_eq!(event(&mut m), Some((DCC_TURNOUT, 12, 0)));
    // The rest of the page is free, and nobody loses a store to the port.
    m.store(DCC_LAST, 1);
    assert_eq!(m.load(DCC_LAST), 0);
    assert_eq!(m.cpu.bus.lost_stores(), 0);
}

fn on_loconet() -> (Computer, Fake) {
    let m = machine();
    let fake = Fake::default();
    m.cpu.bus.dcc().attach_loconet(Box::new(fake.clone()));
    (m, fake)
}

impl Fake {
    fn brings(&self, bytes: &[u8]) {
        self.0.borrow_mut().coming.extend(bytes);
    }

    /// What was sent since the last time.
    fn got(&self) -> Vec<u8> {
        let sent = std::mem::take(&mut self.0.borrow_mut().sent);
        sent.chars().map(|c| c as u8).collect()
    }
}

const CLOSE_12: [u8; 4] = [0xb0, 0x0b, 0x30, 0x74];
const CLOSED_12: [u8; 4] = [0xb0, 0x0b, 0x20, 0x64];
const THROW_13: [u8; 4] = [0xb0, 0x0c, 0x10, 0x53];

#[test]
fn a_loconet_tells_of_turnouts_power_and_stops() {
    let (mut m, fake) = on_loconet();
    assert_eq!(m.load(DCC_STAT), DCC_ROOM | DCC_TELLS);
    // Power on, said twice, off; turnout 12 closed, its output off; a stop.
    fake.brings(&[0x83, 0x7c, 0x83, 0x7c, 0x82, 0x7d]);
    fake.brings(&[&CLOSE_12[..], &CLOSED_12, &CLOSE_12, &[0x85, 0x7a]].concat());
    assert_eq!(event(&mut m), Some((DCC_POWER, 0, 1)));
    assert_eq!(event(&mut m), Some((DCC_POWER, 0, 0)));
    assert_eq!(event(&mut m), Some((DCC_TURNOUT, 12, 1)));
    assert_eq!(event(&mut m), Some((DCC_STOP, 0, 0)));
    assert_eq!(event(&mut m), None);
    // The last turnout, a speed, and a wrong last byte.
    fake.brings(&[0xb0, 0x7f, 0x3f, 0x0f, 0xa0, 4, 31, 0x44, 0x83, 0x7d]);
    assert_eq!(event(&mut m), Some((DCC_TURNOUT, 2048, 1)));
    assert_eq!(event(&mut m), None);
    assert_eq!((m.load(DCC_COUNT), m.load(DCC_ERRORS)), (9, 1));
}

#[test]
fn a_loconet_gets_the_next_message_after_the_echo() {
    let (mut m, fake) = on_loconet();
    assert_eq!(command(&mut m, DCC_TURNOUT, 12, DCC_ON | DCC_CLOSED), 0);
    assert_eq!(command(&mut m, DCC_TURNOUT, 13, DCC_ON), 0);
    assert_eq!(fake.got(), CLOSE_12);
    // Not all is sent, and something else is no echo.
    fake.brings(&[0x83, 0x7c]);
    assert_eq!(event(&mut m), Some((DCC_POWER, 0, 1)));
    assert_eq!(m.load(DCC_STAT), DCC_TELLS);
    assert_eq!(fake.got(), []);
    fake.brings(&CLOSE_12);
    // The echo is no event.
    assert_eq!(m.load(DCC_STAT), DCC_TELLS);
    assert_eq!(fake.got(), THROW_13);
    fake.brings(&THROW_13);
    assert_eq!(m.load(DCC_STAT), DCC_ROOM | DCC_TELLS);
}

#[test]
fn a_stop_waits_for_nothing() {
    let (mut m, fake) = on_loconet();
    command(&mut m, DCC_TURNOUT, 12, DCC_ON | DCC_CLOSED);
    command(&mut m, DCC_TURNOUT, 13, DCC_ON);
    assert_eq!(command(&mut m, DCC_STOP, 0, 0), 0);
    assert_eq!(fake.got(), [&CLOSE_12[..], &[0x85, 0x7a]].concat());
    // Its echo is no event either.
    fake.brings(&[0x85, 0x7a]);
    assert_eq!(event(&mut m), None);
}

#[test]
fn a_lost_echo_holds_nothing_up_for_long() {
    let (mut m, fake) = on_loconet();
    command(&mut m, DCC_TURNOUT, 12, DCC_ON | DCC_CLOSED);
    command(&mut m, DCC_TURNOUT, 13, DCC_ON);
    let start = Instant::now();
    fake.got();
    while fake.0.borrow().sent.is_empty() {
        m.load(DCC_STAT);
        assert!(start.elapsed() < Duration::from_secs(10));
    }
    assert!(start.elapsed() >= Duration::from_millis(400));
    assert_eq!(fake.got(), THROW_13);
}

#[test]
fn a_loconet_that_is_too_busy_or_gone() {
    let (mut m, fake) = on_loconet();
    let sent = (0..100).filter(|_| command(&mut m, DCC_TURNOUT, 12, 0) == 0);
    assert_eq!(sent.count(), 65); // one on its way, and 64 that wait
    assert_eq!(command(&mut m, DCC_TURNOUT, 2049, 0), DCC_REFUSED);
    assert_eq!(command(&mut m, DCC_STOP, 0, 0), 0);
    fake.0.borrow_mut().gone = true;
    assert_eq!(m.load(DCC_STAT), DCC_NOBODY | DCC_TELLS);
    assert_eq!(command(&mut m, DCC_STOP, 0, 0), DCC_REFUSED);
    // What waited is not sent to who comes next.
    fake.0.borrow_mut().gone = false;
    fake.got();
    assert_eq!(m.load(DCC_STAT), DCC_ROOM | DCC_TELLS);
    assert_eq!(fake.got(), []);
}

#[test]
fn what_waits_goes_out_at_the_end() {
    for anew in [false, true] {
        let (mut m, fake) = on_loconet();
        command(&mut m, DCC_TURNOUT, 12, DCC_ON | DCC_CLOSED);
        command(&mut m, DCC_TURNOUT, 13, DCC_ON);
        if anew {
            command(&mut m, DCC_FORGET, 0, 0);
            assert_eq!(m.load(DCC_STAT), DCC_ROOM | DCC_TELLS);
        } else {
            m.cpu.bus.dcc().attach(None);
        }
        assert_eq!(fake.got(), [CLOSE_12, THROW_13].concat());
    }
}
