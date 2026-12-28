//! What a session shares with the devices: where text goes and keys come from.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::Write;
use std::rc::Rc;
use std::time::Duration;

use six_computer::stdio::STD_OUT;
use six_computer::{Devices, HOST_LIMIT, HostedOptions, call_routine};
use six_cpu::{Core, Cpu};
use six_keyboard::Try;
use six_osfs::Console;

use crate::Registers;
use crate::keys::{CTRL_C, Keyboard, normalize_key};
use crate::requests::word;

const COUT: u16 = 0xfded;
const CHROUT: u16 = 0xffd2;
const RND: u16 = 0xffe4;
/// Prints the string at `TEXT_PTR` (ADR 0116).
const PRINT: u16 = 0xe400;
/// Prints `TEXT_LEN` bytes at `TEXT_PTR`.
const PRINT_N: u16 = 0xe403;
const TEXT_PTR: u16 = 0x0e;
const TEXT_LEN: u16 = 0x14;

pub(crate) type Shared<T> = Rc<RefCell<T>>;

/// Where a session's text goes.
pub type Output = Rc<RefCell<dyn Write>>;

pub(crate) struct Terminal {
    pub out: Output,
    /// Typed keys, which come before those of the keyboard.
    pub queue: VecDeque<u8>,
    pub keyboard: Option<Box<dyn Keyboard>>,
    /// The session may wait for the keyboard.
    pub waits: bool,
    /// A full-screen program has the screen.
    pub full: bool,
    /// The instructions of one run.
    pub slice: u64,
}

impl Terminal {
    /// Takes a queued key, or waits for the keyboard if the session does.
    pub fn wait_key(&mut self) -> Option<u8> {
        if let Some(key) = self.queue.pop_front() {
            return Some(key);
        }
        let keyboard = self.keyboard.as_mut().filter(|_| self.waits)?;
        keyboard.wait().map(normalize_key)
    }

    /// The same, but waits only so long. It is closed when there is nothing to
    /// wait for.
    pub fn wait_key_for(&mut self, most: Duration) -> Try {
        if let Some(key) = self.queue.pop_front() {
            return Try::Key(key);
        }
        let Some(keyboard) = self.keyboard.as_mut().filter(|_| self.waits) else {
            return Try::Closed;
        };
        match keyboard.wait_for(most) {
            Try::Key(key) => Try::Key(normalize_key(key)),
            other => other,
        }
    }

    /// Takes a key that is there. Ctrl+C is the end.
    pub fn poll_key(&mut self) -> Try {
        let key = match (self.queue.pop_front(), &mut self.keyboard) {
            (Some(key), _) => Try::Key(key),
            (None, Some(keyboard)) => keyboard.poll(),
            (None, None) => Try::Empty,
        };
        match key {
            Try::Key(key) if normalize_key(key) == CTRL_C => Try::Closed,
            Try::Key(key) => Try::Key(normalize_key(key)),
            other => other,
        }
    }
}

/// Copies the text of a kernal print entry that is about to run to the
/// session's output, unless a program has the screen or a file has the text.
#[inline]
pub(crate) fn mirror(terminal: &Shared<Terminal>, cpu: &mut Cpu<Devices>) {
    if matches!(cpu.core.pc, COUT | CHROUT | PRINT | PRINT_N) {
        copy_text(terminal, cpu);
    }
}

fn copy_text(terminal: &Shared<Terminal>, cpu: &mut Cpu<Devices>) {
    let Cpu { core, bus } = cpu;
    let terminal = terminal.borrow();
    if terminal.full || bus.std_status() & STD_OUT != 0 {
        return;
    }
    let mut text = printed(core);
    for b in &mut text {
        if *b == b'\r' {
            *b = b'\n';
        }
    }
    // Nobody can be told that the output is gone.
    let _ = terminal.out.borrow_mut().write_all(&text);
}

fn printed(core: &Core) -> Vec<u8> {
    let from = word(core, TEXT_PTR);
    let bytes = (0..=0xffff).map(|i| core.memory[usize::from(from.wrapping_add(i))]);
    match core.pc {
        PRINT => bytes.take_while(|&b| b != 0).collect(),
        PRINT_N => bytes.take(word(core, TEXT_LEN).into()).collect(),
        _ => vec![core.a],
    }
}

/// The console of the devices in `/dev`: it runs the ROM in the middle of the
/// store that asked for the write or the read.
pub(crate) struct Rom<'a> {
    pub cpu: &'a mut Cpu<Devices>,
    pub terminal: &'a Shared<Terminal>,
}

impl Rom<'_> {
    /// Calls a routine with A, gives the A it returns, and puts the registers
    /// back. Its cycles count. No IRQ handler of the program runs meanwhile.
    fn call(&mut self, addr: u16, a: u8) -> u8 {
        let core = &mut self.cpu.core;
        let before = Registers::of(core);
        core.a = a;
        core.i = true;
        let mut trace = |cpu: &mut _| mirror(self.terminal, cpu);
        let mut options = HostedOptions {
            limit: HOST_LIMIT,
            slice: self.terminal.borrow().slice,
            trace: Some(&mut trace),
            ..HostedOptions::default()
        };
        let high = self.cpu.bus.set_high_ram(false);
        call_routine(self.cpu, addr, &mut options);
        self.cpu.bus.set_high_ram(high);
        let core = &mut self.cpu.core;
        let (a, cycles) = (core.a, core.cycles);
        Registers { cycles, ..before }.restore(core);
        a
    }
}

impl Console for Rom<'_> {
    /// Runs COUT with the hold bit on, so that it bypasses redirection.
    fn screen(&mut self, b: u8) {
        let hold = self.cpu.bus.hold();
        self.cpu.bus.set_hold(true);
        self.call(COUT, b);
        self.cpu.bus.set_hold(hold);
    }

    fn key(&mut self, wait: bool) -> Option<u8> {
        let mut terminal = self.terminal.borrow_mut();
        match terminal.poll_key() {
            Try::Key(key) => Some(key),
            Try::Empty if wait => terminal.wait_key().filter(|&key| key != CTRL_C),
            _ => None,
        }
    }

    fn random(&mut self) -> Option<u8> {
        let a = self.cpu.core.a;
        Some(self.call(RND, a))
    }
}
