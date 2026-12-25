//! What the tests share.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use go65_assemble::assemble;
use go65_computer::bank::*;
use go65_computer::mm::*;
use go65_computer::{Computer, HostedOptions};
use go65_cpu::{Outcome, RunOptions, Stop};
use go65_text::Bank;

pub fn machine() -> Computer {
    Computer::new().unwrap()
}

pub fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A machine with one of the examples loaded.
pub fn example(name: &str) -> Computer {
    let mut m = machine();
    let path = repository().join("examples").join(name);
    go65_load::file(&mut m.cpu, &path).unwrap();
    m
}

/// Assembles a program after include/kernal.asm and runs it at $0A00 until its
/// BRK.
pub fn run_timed(program: &str) -> Computer {
    let names = std::fs::read_to_string(repository().join("include/kernal.asm")).unwrap();
    let mut m = machine();
    let source = format!("{names}\n* = $0A00\n{program}");
    assemble(&mut m.cpu, source.as_bytes()).unwrap();
    m.cpu.core.pc = 0x0a00;
    let options = RunOptions {
        limit: 100_000,
        ..RunOptions::default()
    };
    let got = m.cpu.run_from_memory(0xffff, options);
    assert_eq!(got.stop, Stop::Brk, "{program}");
    m
}

pub fn peek(m: &Computer, addr: usize) -> u8 {
    m.cpu.core.memory[addr]
}

pub fn peek_word(m: &Computer, addr: usize) -> usize {
    usize::from(peek(m, addr)) | usize::from(peek(m, addr + 1)) << 8
}

pub fn poke(m: &mut Computer, addr: usize, bytes: &[u8]) {
    m.cpu.core.memory[addr..addr + bytes.len()].copy_from_slice(bytes);
}

pub fn poke_word(m: &mut Computer, addr: usize, v: i32) {
    poke(m, addr, &(v as u16).to_le_bytes());
}

/// Stores two device registers, low byte first.
pub fn store_word(m: &mut Computer, addr: u16, v: usize) {
    let [low, high, ..] = v.to_le_bytes();
    m.store(addr, low);
    m.store(addr + 1, high);
}

/// Calls a ROM routine that returns, and gives the cycles from its first
/// instruction through its RTS.
#[track_caller]
pub fn call(m: &mut Computer, addr: u16, a: u8, x: u8, y: u8) -> u64 {
    let core = &mut m.cpu.core;
    (core.a, core.x, core.y) = (a, x, y);
    let (sp, before) = (core.s, core.cycles);
    let got = m.call(addr, &mut HostedOptions::limit(30_000_000));
    let core = &m.cpu.core;
    assert_eq!((got.stop, core.s), (Stop::Rts, sp), "${addr:04X}");
    core.cycles - before
}

/// Runs a program at `addr` until it stops.
pub fn go(m: &mut Computer, addr: u16) -> Outcome {
    m.call(addr, &mut HostedOptions::limit(16_000_000))
}

pub fn banks(m: &Computer) -> [Box<Bank>; 3] {
    [1, 2, 3].map(|n| Box::new(*m.cpu.bus.bank(n).unwrap()))
}

/// Hires page 1 or 2 for writing.
pub fn page(m: &mut Computer, n: u8) -> &mut Bank {
    m.cpu.bus.bank_mut(HIRES_1 + n - 1).unwrap()
}

/// Sets the memory-manager registers, stores a command, and returns the status.
pub struct Transfer {
    pub bank: u8,
    pub main: u16,
    pub off: u16,
    pub n: u16,
    pub dst: u16,
    pub fill: u8,
}

pub const TRANSFER: Transfer = Transfer {
    bank: 1,
    main: 0,
    off: 0,
    n: 0,
    dst: 0,
    fill: 0,
};

impl Transfer {
    pub fn run(&self, m: &mut Computer, cmd: u8) -> u8 {
        store_word(m, MM_MAIN, self.main.into());
        store_word(m, MM_OFF, self.off.into());
        m.store(MM_BANK, self.bank);
        store_word(m, MM_LEN, self.n.into());
        store_word(m, MM_DST, self.dst.into());
        m.store(MM_FILL, self.fill);
        m.store(MM_CMD, cmd);
        m.load(MM_CMD)
    }
}

/// The glyph at a row and column of the text page.
pub fn glyph_at(m: &Computer, row: usize, col: usize) -> u8 {
    m.cpu.bus.text()[0x0400 + row * 80 + col]
}
