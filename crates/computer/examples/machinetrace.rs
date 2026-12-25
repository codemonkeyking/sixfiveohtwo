//! The Rust side of `make parity` for the computer and its devices (ADR 0137).
//! `internal/parity/machinetrace` does the same in Go; see `cputrace` for the
//! rules.
//!
//! ```text
//! machinetrace [-block name] -names kernal.asm -mp3 file.mp3 example.asm ...
//! ```

use std::cell::RefCell;
use std::fmt::{Display, Write as _};
use std::io::{Cursor, Read};
use std::path::Path;
use std::process::ExitCode;
use std::rc::Rc;
use std::{env, fs, mem};

use go65_computer::bank::*;
use go65_computer::filedev::*;
use go65_computer::mm::*;
use go65_computer::rtc::{LocalTime, RTC_SNAP};
use go65_computer::sound::*;
use go65_computer::stdio::*;
use go65_computer::timer::*;
use go65_computer::{Computer, Devices, HostedOptions, KEY_LATCH};
use go65_cpu::{Bus, Cpu, Stop};
use go65_trace::{FNV_BASIS, Line, Random, digest};

const TRAFFIC_BLOCKS: u32 = 40;
const TRAFFIC_STEPS: u32 = 2000;
const DIGEST_STEPS: u32 = 100;
const CALL_CASES: u32 = 24;
const CALL_LIMIT: u64 = 400_000;
const RUN_STOPS: u32 = 120;
const RUN_SLICE: u64 = 50_000;
const NO_RETURN: u16 = 0xffff;

/// The registers that random traffic prefers, as the rest of the I/O page is
/// mostly empty.
const BUSY: [u16; 31] = [
    RAM_RD_OFF,
    RAM_RD_ON,
    RAM_WRT_OFF,
    RAM_WRT_ON,
    PAGE_1,
    PAGE_2,
    BANK_SEL,
    BANK_SEL,
    MM_BANK,
    MM_DBANK,
    MM_ROWS,
    MM_PAL,
    TMR_CTL,
    TMR_STAT,
    TMR_PER,
    TMR_PER_H,
    TMR_CNT,
    TMR_CNT_H,
    TMR_HALT,
    SMP_CTL,
    SMP_PER,
    SMP_LEFT,
    SMP_LEFT + 1,
    STD_STAT,
    STD_PUT,
    STD_GET,
    RTC_SNAP,
    FILE_ERR,
    FILE_CNT,
    FILE_DIR,
    FILE_SIZE,
];

/// What the services share.
struct Services {
    r: Random,
    log: String,
    out: bool,
    input: bool,
    mp3: Vec<u8>,
    taken: Vec<u8>,
}

/// A file system, a sound listener and a pair of redirected streams. It answers
/// at random, and logs what it is asked.
#[derive(Clone)]
struct Host(Rc<RefCell<Services>>);

fn sum(b: &[u8]) -> String {
    format!("{}:{:016X}", b.len(), digest(FNV_BASIS, b))
}

fn random_bytes(r: &mut Random, n: u64) -> Vec<u8> {
    (0..n).map(|_| (r.draw() >> 32) as u8).collect()
}

impl Host {
    fn note(&self, what: impl Display) {
        write!(self.0.borrow_mut().log, " {what}").unwrap();
    }

    fn take_log(&self) -> String {
        mem::take(&mut self.0.borrow_mut().log)
    }

    fn draw(&self) -> u64 {
        self.0.borrow_mut().r.draw()
    }

    fn below(&self, n: u64) -> u64 {
        self.draw() % n
    }

    fn bytes(&self, n: u64) -> Vec<u8> {
        random_bytes(&mut self.0.borrow_mut().r, n)
    }

    /// Fails one call in four.
    fn answer(&self) -> Result<(), Errno> {
        let v = self.draw();
        if v.is_multiple_of(4) {
            return Err((1 + (v >> 8) % 200) as u8);
        }
        Ok(())
    }

    fn info(&self) -> FileInfo {
        let n = self.below(300);
        let v = self.draw();
        FileInfo {
            name: self.bytes(n),
            dir: v.is_multiple_of(4),
            size: (v >> 8) % (1 << 26),
            mtime: (v >> 34) as i64,
        }
    }
}

impl FileDev for Host {
    fn open(&mut self, path: &[u8], mode: u8) -> Result<(u8, FileInfo), Errno> {
        self.note(format_args!("open({},{mode})", sum(path)));
        self.answer()?;
        Ok((self.below(256) as u8, self.info()))
    }

    fn read(&mut self, _: &mut Cpu<Devices>, handle: u8, buf: &mut [u8]) -> Result<usize, Errno> {
        self.note(format_args!("read({handle},{})", buf.len()));
        self.answer()?;
        let data = self.bytes(self.below(buf.len() as u64 + 1));
        buf[..data.len()].copy_from_slice(&data);
        Ok(data.len())
    }

    fn write(&mut self, _: &mut Cpu<Devices>, handle: u8, data: &[u8]) -> Result<(), Errno> {
        self.note(format_args!("write({handle},{})", sum(data)));
        self.answer()
    }

    fn seek(&mut self, handle: u8, at: u32) -> Result<(), Errno> {
        self.note(format_args!("seek({handle},{at})"));
        self.answer()
    }

    fn close(&mut self, handle: u8) -> Result<(), Errno> {
        self.note(format_args!("close({handle})"));
        self.answer()
    }

    fn close_all(&mut self) {
        self.note("closeall");
    }

    fn read_dir(&mut self, handle: u8) -> Result<Option<FileInfo>, Errno> {
        self.note(format_args!("readdir({handle})"));
        self.answer()?;
        Ok((self.below(4) != 0).then(|| self.info()))
    }

    fn chdir(&mut self, path: &[u8]) -> Result<(), Errno> {
        self.note(format_args!("chdir({})", sum(path)));
        self.answer()
    }

    fn mkdir(&mut self, path: &[u8]) -> Result<(), Errno> {
        self.note(format_args!("mkdir({})", sum(path)));
        self.answer()
    }

    fn cwd(&self) -> Vec<u8> {
        self.note("cwd");
        let n = self.0.borrow().log.len() % 80;
        format!("/{}", "dir/".repeat(n)).into_bytes()
    }

    fn remove(&mut self, path: &[u8]) -> Result<(), Errno> {
        self.note(format_args!("remove({})", sum(path)));
        self.answer()
    }

    fn rename(&mut self, from: &[u8], to: &[u8]) -> Result<(), Errno> {
        self.note(format_args!("rename({},{})", sum(from), sum(to)));
        self.answer()
    }

    fn stat(&mut self, path: &[u8]) -> Result<FileInfo, Errno> {
        self.note(format_args!("stat({})", sum(path)));
        self.answer()?;
        Ok(self.info())
    }

    fn take(&mut self, handle: u8) -> Result<(Box<dyn SoundFile>, u64), Errno> {
        self.note(format_args!("take({handle})"));
        self.answer()?;
        let data = if self.below(2) == 0 {
            self.0.borrow().mp3.clone()
        } else {
            self.bytes(self.below(3000))
        };
        self.0.borrow_mut().taken.clone_from(&data);
        Ok((Box::new(Cursor::new(data)), self.below(5000)))
    }
}

impl StdIo for Host {
    fn redirects(&self) -> (bool, bool) {
        let services = self.0.borrow();
        (services.out, services.input)
    }

    fn put(&mut self, b: u8) {
        self.note(format_args!("put({b:02X})"));
    }

    fn get(&mut self) -> u8 {
        let b = (self.draw() >> 32) as u8;
        self.note(format_args!("get({b:02X})"));
        b
    }
}

impl SoundSink for Host {
    fn store(&mut self, cycle: u64, reg: u8, value: u8) {
        self.note(format_args!("sound({cycle},{reg:02X},{value:02X})"));
    }

    fn reset(&mut self, cycle: u64) {
        self.note(format_args!("silence({cycle})"));
    }

    fn queue(&mut self, cycle: u64, block: &[u8]) {
        self.note(format_args!("queue({cycle},{})", sum(block)));
    }

    /// Tells the file as it was taken from a decoded one, whose samples may
    /// differ a little (ADR 0136).
    fn file(&mut self, cycle: u64, file: Box<dyn Read>, size: u64) {
        let mut head = Vec::new();
        let _ = file.take(64).read_to_end(&mut head);
        let raw = self.0.borrow().taken.starts_with(&head);
        let kind = if raw { "raw" } else { "decoded" };
        self.note(format_args!("play({cycle},{kind},{size})"));
    }
}

struct Machine {
    m: Computer,
    host: Host,
}

/// Fills most of the bytes. One in 32 is left, which is a zero in most places,
/// to end strings.
fn fill(r: &mut Random, bytes: &mut [u8]) {
    for b in bytes {
        let v = r.draw();
        if !v.is_multiple_of(32) {
            *b = (v >> 32) as u8;
        }
    }
}

/// Draws an address in the I/O page.
fn register(r: &mut Random) -> u16 {
    let v = r.draw();
    let some = |base: u16, n: u64| base + ((v >> 8) % n) as u16;
    match v % 8 {
        0 => some(IO_BASE, 0x200),
        1 => some(MM_BASE, 16),
        2 => some(MM_ROWS, 7),
        3 => some(FILE_BASE, 16),
        4 => some(SND_CTL, 0x52),
        _ => BUSY[(v >> 8) as usize % BUSY.len()],
    }
}

/// Draws what is stored there: a command that exists, most of the time, and a
/// length that is short, most of the time.
fn value(r: &mut Random, addr: u16) -> u8 {
    const MM_LEN_H: u16 = MM_LEN + 1;
    const MM_OFF_H: u16 = MM_OFF + 1;
    const MM_DST_H: u16 = MM_DST + 1;
    const SMP_LEN_H: u16 = SMP_LEN + 1;
    let v = r.draw();
    let b = (v >> 32) as u8;
    match addr {
        MM_CMD => (v % 12) as u8,
        SMP_CMD => (v % 6) as u8,
        FILE_CMD => (v % 15) as u8,
        MM_BANK | MM_DBANK => (v % 5) as u8,
        MM_LEN_H | SMP_LEN_H if !v.is_multiple_of(32) => b & 0x03,
        // Near each other, so that source and destination overlap.
        MM_OFF_H | MM_DST_H if !v.is_multiple_of(4) => 0x20 | b & 0x01,
        _ => b,
    }
}

impl Machine {
    /// A computer with all services, whose answers come from `r`.
    fn new(r: &mut Random, mp3: &[u8]) -> Self {
        let mut m = Computer::new().unwrap();
        let host = Host(Rc::new(RefCell::new(Services {
            r: Random(r.draw()),
            log: String::new(),
            out: false,
            input: false,
            mp3: mp3.to_vec(),
            taken: Vec::new(),
        })));
        let devices = &mut m.cpu.bus;
        devices.set_file_dev(Some(Box::new(host.clone())));
        devices.set_std_io(Some(Box::new(host.clone())));
        devices.set_sound(Some(Box::new(host.clone())));
        let clock = host.clone();
        devices.set_now(move || {
            let v = clock.draw();
            LocalTime {
                year: (1970 + v % 200) as u16,
                month: (1 + (v >> 8) % 12) as u8,
                day: (1 + (v >> 16) % 28) as u8,
                hour: ((v >> 24) % 24) as u8,
                minute: ((v >> 32) % 60) as u8,
                second: ((v >> 40) % 60) as u8,
            }
        });
        Machine { m, host }
    }

    fn banks(&self) -> [&[u8]; 3] {
        [1, 2, 3].map(|n| &self.m.cpu.bus.bank(n).unwrap()[..])
    }

    fn digest(&self) -> u64 {
        let main = digest(FNV_BASIS, &self.m.cpu.core.memory[..]);
        self.banks().into_iter().fold(main, digest)
    }

    fn pictures(&self) -> u64 {
        self.m.cpu.bus.picture()
    }

    fn state(&self) -> String {
        let c = &self.m.cpu.core;
        let flags = [c.n, c.v, c.d, c.i, c.z, c.c].map(u8::from);
        let [n, v, d, i, z, carry] = flags;
        format!(
            "A={:02X} X={:02X} Y={:02X} S={:02X} PC={:04X} {n}{v}{d}{i}{z}{carry} @{}",
            c.a, c.x, c.y, c.s, c.pc, c.cycles
        )
    }

    /// Fills main memory between the I/O page and the ROM, and the banks.
    fn scramble(&mut self, r: &mut Random) {
        let cpu = &mut self.m.cpu;
        let (from, to) = (usize::from(IO_LAST) + 1, usize::from(ROM_BASE));
        fill(r, &mut cpu.core.memory[from..to]);
        for n in 1..=3 {
            fill(r, &mut cpu.bus.bank_mut(n).unwrap()[..]);
        }
    }

    fn step(&mut self, r: &mut Random) -> String {
        let m = &mut self.m;
        m.cpu.core.cycles += r.below(400);
        match r.below(100) {
            0..50 => {
                let addr = register(r);
                let b = value(r, addr);
                m.store(addr, b);
                format!("store {addr:04X} {b:02X}")
            }
            50..60 => {
                // A command by itself would be rare.
                let addr = [MM_CMD, SMP_CMD, FILE_CMD][r.below(3) as usize];
                let b = value(r, addr);
                m.store(addr, b);
                format!("command {addr:04X} {b:02X}")
            }
            60..78 => {
                let addr = register(r);
                format!("load {addr:04X} {:02X}", m.load(addr))
            }
            78..86 => {
                let (addr, b) = (r.draw() as u16, r.draw() as u8);
                m.store(addr, b);
                format!("store {addr:04X} {b:02X}")
            }
            86..94 => {
                let addr = r.draw() as u16;
                format!("load {addr:04X} {:02X}", m.load(addr))
            }
            94..96 => {
                let v = r.draw();
                self.host.redirect(v & 1 != 0, v & 2 != 0);
                "redirect".into()
            }
            96 => {
                let on = r.below(2) == 0;
                m.cpu.bus.set_hold(on);
                format!("hold {}", u8::from(on))
            }
            97 if r.below(4) == 0 => {
                m.reset_sound();
                "reset sound".into()
            }
            98 if r.below(4) == 0 => {
                m.cpu.bus.reset_timer();
                "reset timer".into()
            }
            97 | 98 => "none".into(),
            _ => {
                m.cpu.core.cycles += r.below(1_000_000);
                "wait".into()
            }
        }
    }

    fn traffic(mut self, r: &mut Random, line: Line) {
        self.scramble(r);
        for i in 0..TRAFFIC_STEPS {
            let what = self.step(r);
            let pictures = self.pictures();
            let (core, bus) = (&mut self.m.cpu.core, &mut self.m.cpu.bus);
            let irq = bus.irq(core);
            line(&format!(
                "{} {what} irq={} halted={} std={:02X} bank={:02X} shown={} pictures={pictures}{}",
                core.cycles,
                u8::from(irq),
                u8::from(core.halted),
                bus.std_status(),
                bus.bank_select(),
                bus.shown_bank(),
                self.host.take_log()
            ));
            core.halted = false;
            if i % DIGEST_STEPS == DIGEST_STEPS - 1 {
                line(&format!("memory {:016X}", self.digest()));
            }
        }
    }

    fn fresh(mut self, line: Line) {
        let [one, two, three] = self.banks();
        let parts = [&self.m.cpu.core.memory[..], one, two, three];
        for (i, part) in parts.into_iter().enumerate() {
            for (n, page) in part.chunks(256).enumerate() {
                line(&format!(
                    "{i}:{:04X} {:016X}",
                    n * 256,
                    digest(FNV_BASIS, page)
                ));
            }
        }
        for addr in IO_BASE..=IO_LAST {
            line(&format!("{addr:04X} {:02X}", self.m.load(addr)));
        }
        self.m.beep();
        line(&format!("{}{}", self.state(), self.host.take_log()));
    }

    /// Enters a routine of the ROM in a random state.
    fn call(mut self, r: &mut Random, addr: u16) -> String {
        self.scramble(r);
        let core = &mut self.m.cpu.core;
        for b in &mut core.memory[..0x28] {
            *b = (r.draw() >> 32) as u8;
        }
        core.memory[0x24] = r.below(81) as u8;
        core.memory[0x25] = r.below(25) as u8;
        core.memory[KEY_LATCH] |= 0x80;
        let v = r.draw();
        let bit = |n: u32| v >> n & 1 != 0;
        (core.a, core.x, core.y) = (v as u8, (v >> 8) as u8, (v >> 16) as u8);
        (core.c, core.v, core.n, core.z) = (bit(24), bit(25), bit(26), bit(27));
        // Small numbers are where most routines have something to do.
        if bit(28) {
            for b in [&mut core.a, &mut core.x, &mut core.y] {
                *b &= 0x0f;
            }
            core.memory[0x13] &= 1;
            core.memory[0x15] &= 1;
        }
        self.m.store(BANK_SEL, ((v >> 32) % 8) as u8);
        self.host
            .redirect((v >> 40).is_multiple_of(4), (v >> 42).is_multiple_of(4));
        let before = self.state();
        let got = self.m.call(addr, &mut HostedOptions::limit(CALL_LIMIT));
        format!(
            "{before} -> {} {:02X} {} pictures={} memory {:016X}{}",
            got.stop,
            got.opcode,
            self.state(),
            self.pictures(),
            self.digest(),
            self.host.take_log()
        )
    }

    /// Plays an example for a while with random keys.
    fn run(mut self, r: &mut Random, path: &str, line: Line) {
        const KEYS: &[u8] = b"123456789         \r\x08\x15wasdhjkln";
        match go65_load::file(&mut self.m.cpu, Path::new(path)) {
            Ok(addr) => self.m.cpu.core.pc = addr,
            Err(err) => return line(&err.to_string()),
        }
        let key = |r: &mut Random| KEYS[r.below(KEYS.len() as u64) as usize];
        for _ in 0..RUN_STOPS {
            if self.m.cpu.core.memory[KEY_LATCH] == 0 && r.below(8) == 0 {
                self.m.cpu.core.memory[KEY_LATCH] = key(r) | 0x80;
            }
            let mut read_key = || Some(key(r));
            let mut options = HostedOptions {
                slice: RUN_SLICE,
                halts: true,
                read_key: Some(&mut read_key),
                ..HostedOptions::default()
            };
            let got = self.m.run_hosted(NO_RETURN, &mut options);
            line(&format!(
                "{} {:02X} {} pictures={} memory {:016X}{}",
                got.stop,
                got.opcode,
                self.state(),
                self.pictures(),
                self.digest(),
                self.host.take_log()
            ));
            if !matches!(got.stop, Stop::Slice | Stop::Halt) {
                return;
            }
        }
    }
}

impl Host {
    fn redirect(&self, out: bool, input: bool) {
        let mut services = self.0.borrow_mut();
        (services.out, services.input) = (out, input);
    }
}

/// Finds the kernal entries, whose names start with K.
fn routines(source: &str) -> Vec<(&str, u16)> {
    source
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let name = words.next().filter(|name| name.starts_with('K'))?;
            words.next().filter(|&word| word == "=")?;
            let addr = u16::from_str_radix(words.next()?.trim_start_matches('$'), 16).ok()?;
            (addr >= ROM_BASE).then_some((name, addr))
        })
        .collect()
}

fn start() -> Result<(), String> {
    let (mut only, mut names, mut mp3) = (None, String::new(), String::new());
    let mut examples = Vec::new();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut option = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "-block" => only = Some(option()?),
            "-names" => names = option()?,
            "-mp3" => mp3 = option()?,
            _ => examples.push(arg),
        }
    }
    let source = fs::read_to_string(&names).map_err(|err| format!("{names}: {err}"))?;
    let mp3 = fs::read(&mp3).map_err(|err| format!("{mp3}: {err}"))?;
    let traced = go65_trace::run(only, |t| {
        t.block("new", |r, line| Machine::new(r, &mp3).fresh(line))?;
        for i in 0..TRAFFIC_BLOCKS {
            t.block(&format!("traffic {i}"), |r, line| {
                Machine::new(r, &mp3).traffic(r, line);
            })?;
        }
        for (name, addr) in routines(&source) {
            t.block(&format!("call {name}"), |r, line| {
                for _ in 0..CALL_CASES {
                    line(&Machine::new(r, &mp3).call(r, addr));
                }
            })?;
        }
        for path in &examples {
            t.block(&format!("run {path}"), |r, line| {
                Machine::new(r, &mp3).run(r, path, line);
            })?;
        }
        Ok(())
    });
    traced.map_err(|err| err.to_string())
}

fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("machinetrace: {err}");
            ExitCode::FAILURE
        }
    }
}
