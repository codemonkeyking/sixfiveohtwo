//! The serial chip (ADR 0160) has the registers and status bits of a 6551. The
//! host attaches a line to it; without one nobody is there. It has no baud rate
//! and raises no IRQ.

use std::cell::RefCell;
use std::rc::Rc;

/// Store: send a byte; load: take the next one, or $00.
pub const SER_DATA: u16 = 0x08f0;
/// Load: the bits below; store: clear the next two registers.
pub const SER_STAT: u16 = 0x08f1;
/// These read back, and do nothing.
pub const SER_CMD: u16 = 0x08f2;
pub const SER_CTL: u16 = 0x08f3;
pub const SER_LAST: u16 = 0x08ff;

/// A byte has come in.
pub const SER_RX: u8 = 0x08;
/// There is room to send.
pub const SER_TX: u8 = 0x10;
/// Nobody is connected: no carrier.
pub const SER_DCD: u8 = 0x20;
/// No line is attached.
pub const SER_DSR: u8 = 0x40;

/// The host's end of the line.
pub trait Line {
    /// Sends a byte, or drops it when there is no room and `wait` is false.
    fn send(&mut self, b: u8, wait: bool);
    /// The next byte. With `wait` it blocks for one, until the other side hangs
    /// up or the program is to stop.
    fn receive(&mut self, wait: bool) -> Option<u8>;
    fn connected(&mut self) -> bool;
    fn has_room(&mut self) -> bool;
}

#[derive(Default)]
struct State {
    line: Option<Box<dyn Line>>,
    /// A byte that the status has seen and nobody has taken.
    next: Option<u8>,
    command: u8,
    control: u8,
}

/// The line, for the chip and for the files of /dev. Clones share it.
#[derive(Clone, Default)]
pub struct Serial(Rc<RefCell<State>>);

impl Serial {
    /// Attaches a line, or none. An old one ends.
    pub fn attach(&self, line: Option<Box<dyn Line>>) {
        let mut state = self.0.borrow_mut();
        (state.line, state.next) = (line, None);
    }

    pub fn is_attached(&self) -> bool {
        self.0.borrow().line.is_some()
    }

    /// Sends a byte, and with `wait` waits for room.
    pub fn send(&self, b: u8, wait: bool) {
        if let Some(line) = &mut self.0.borrow_mut().line {
            line.send(b, wait);
        }
    }

    pub fn receive(&self, wait: bool) -> Option<u8> {
        let State { line, next, .. } = &mut *self.0.borrow_mut();
        next.take().or_else(|| line.as_mut()?.receive(wait))
    }

    fn status(&self) -> u8 {
        let State { line, next, .. } = &mut *self.0.borrow_mut();
        let Some(line) = line else {
            return SER_DSR | SER_DCD | SER_TX;
        };
        if next.is_none() {
            *next = line.receive(false);
        }
        let bit = |on: bool, bit: u8| if on { bit } else { 0 };
        bit(next.is_some(), SER_RX) | bit(line.has_room(), SER_TX) | bit(!line.connected(), SER_DCD)
    }

    pub(crate) fn load(&self, addr: u16) -> u8 {
        match addr {
            SER_DATA => self.receive(false).unwrap_or(0),
            SER_STAT => self.status(),
            SER_CMD => self.0.borrow().command,
            SER_CTL => self.0.borrow().control,
            _ => 0,
        }
    }

    pub(crate) fn store(&self, addr: u16, value: u8) {
        if addr == SER_DATA {
            return self.send(value, false);
        }
        let mut state = self.0.borrow_mut();
        match addr {
            SER_STAT => (state.command, state.control) = (0, 0),
            SER_CMD => state.command = value,
            SER_CTL => state.control = value,
            _ => {}
        }
    }
}
