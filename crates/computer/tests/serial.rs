//! The registers of the serial chip, with a line of the test's own (ADR 0160).
mod common;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use common::*;
use six_computer::serial::*;

#[derive(Default)]
struct Wire {
    sent: Vec<u8>,
    coming: VecDeque<u8>,
    gone: bool,
    full: bool,
}

#[derive(Clone, Default)]
struct Fake(Rc<RefCell<Wire>>);

impl Line for Fake {
    fn send(&mut self, b: u8, _: bool) {
        self.0.borrow_mut().sent.push(b);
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

#[test]
fn without_a_line_nobody_is_there() {
    let mut m = machine();
    m.store(SER_DATA, b'x');
    assert_eq!(
        (m.load(SER_STAT), m.load(SER_DATA)),
        (SER_DSR | SER_DCD | SER_TX, 0)
    );
    assert!(!m.cpu.bus.serial().is_attached());
}

#[test]
fn bytes_go_both_ways() {
    let mut m = machine();
    let fake = Fake::default();
    m.cpu.bus.serial().attach(Some(Box::new(fake.clone())));
    assert_eq!(m.load(SER_STAT), SER_TX);
    assert_eq!(m.load(SER_DATA), 0);
    fake.0.borrow_mut().coming.extend(*b"AB");
    // The status takes no byte, however often it is read.
    for _ in 0..3 {
        assert_eq!(m.load(SER_STAT), SER_TX | SER_RX);
    }
    assert_eq!((m.load(SER_DATA), m.load(SER_DATA)), (b'A', b'B'));
    assert_eq!(m.load(SER_STAT), SER_TX);
    m.store(SER_DATA, b'x');
    m.store(SER_DATA, b'y');
    assert_eq!(fake.0.borrow().sent, b"xy");
    // What came before the other side hung up can still be read.
    fake.0.borrow_mut().coming.push_back(b'C');
    (fake.0.borrow_mut().gone, fake.0.borrow_mut().full) = (true, true);
    assert_eq!(m.load(SER_STAT), SER_RX | SER_DCD);
    assert_eq!(m.cpu.bus.serial().receive(true), Some(b'C'));
    assert_eq!(m.load(SER_STAT), SER_DCD);
}

#[test]
fn the_other_registers_read_back() {
    let mut m = machine();
    for addr in SER_CMD..=SER_LAST {
        m.store(addr, 0x5a);
        let want = if addr <= SER_CTL { 0x5a } else { 0 };
        assert_eq!(m.load(addr), want, "${addr:04X}");
    }
    m.store(SER_STAT, 0);
    assert_eq!((m.load(SER_CMD), m.load(SER_CTL)), (0, 0));
}
