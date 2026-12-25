//! The Rust side of `make parity` (ADR 0133). It puts the processor through a
//! fixed set of cases and prints one digest for each block of them.
//! `internal/parity/cputrace` does the same in Go, and `scripts/parity.sh`
//! compares the two. The programs must stay alike, line by line: the same
//! blocks, draws from the generator, and case texts.
//!
//! ```text
//! cputrace                     print the digest of every block
//! cputrace -rom file           with the functional test, one instruction at a time
//! cputrace [-rom file] -block name    print the cases of one block in full
//! ```

use std::fmt::Write as _;
use std::io::{self, BufWriter, Write};
use std::process::ExitCode;
use std::{env, fs};

use go65_cpu::{
    Bus, Core, Cpu, Flat, MEMORY_SIZE, RunOptions, Stop, opcode_count, opcode_cycles,
    parse_hex_bytes,
};

const OP_CASES: u32 = 2000;
const STREAM_BLOCKS: u32 = 20;
const STREAM_CASES: u32 = 1000;
const RUN_BLOCKS: u32 = 40;
const RUN_CASES: u32 = 100;
const TEXT_BLOCKS: u32 = 20;
const TEXT_CASES: u32 = 500;
const ROM_BLOCK: u64 = 65536;
const ROM_LIMIT: u64 = 100_000_000;

/// splitmix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// 64-bit FNV-1a.
fn digest(h: u64, data: &[u8]) -> u64 {
    data.iter()
        .fold(h, |h, &b| (h ^ u64::from(b)).wrapping_mul(FNV_PRIME))
}

type Line<'a> = &'a mut dyn FnMut(&str);

/// Collects the cases of the blocks. With `only` set it prints that block in
/// full; otherwise it prints a digest of each.
struct Trace<W: Write> {
    out: W,
    only: Option<String>,
    n: u32,
}

impl<W: Write> Trace<W> {
    /// Runs `f` unless another block was asked for. The generator is seeded
    /// by the name, so a block gives the same cases by itself.
    fn block(&mut self, name: &str, f: impl FnOnce(&mut Random, Line)) -> io::Result<()> {
        let full = self.only.is_some();
        if self.only.as_deref().is_some_and(|only| only != name) {
            return Ok(());
        }
        self.n += 1;
        let mut h = FNV_BASIS;
        let mut result = Ok(());
        let out = &mut self.out;
        f(&mut Random(digest(FNV_BASIS, name.as_bytes())), &mut |s| {
            if full && result.is_ok() {
                result = writeln!(out, "{s}");
            }
            h = digest(digest(h, s.as_bytes()), b"\n");
        });
        if !full {
            writeln!(self.out, "{name}: {h:016X}")?;
        }
        result
    }
}

/// Records each access with the cycle total, and does to the processor what
/// the devices of the machine do.
#[derive(Default)]
struct Device {
    log: String,
    irq_from: Option<u64>,
}

impl Device {
    fn note(&mut self, kind: char, addr: u16, value: u8, cycles: u64) {
        write!(self.log, " {kind}{addr:04X}={value:02X}@{cycles}").unwrap();
    }
}

impl Bus for Device {
    fn load(&mut self, core: &mut Core, addr: u16) -> u8 {
        let mut value = core.memory[usize::from(addr)];
        if addr >> 8 == 0xd0 {
            value = addr as u8 ^ core.cycles as u8;
        }
        self.note('r', addr, value, core.cycles);
        value
    }

    fn store(&mut self, core: &mut Core, addr: u16, value: u8) {
        self.note('w', addr, value, core.cycles);
        if addr >> 8 != 0xd0 {
            core.memory[usize::from(addr)] = value;
            return;
        }
        match addr & 3 {
            0 => core.cycles += u64::from(value),
            1 => core.halted = true,
            2 => core.memory[0x3000..0x3010].fill(value),
            _ => {}
        }
    }

    fn irq(&mut self, core: &mut Core) -> bool {
        self.irq_from.is_some_and(|from| core.cycles >= from)
    }
}

fn state(c: &Core) -> String {
    let mut flags = String::new();
    for (name, on) in "nvhdizc"
        .chars()
        .zip([c.n, c.v, c.halted, c.d, c.i, c.z, c.c])
    {
        flags.push(if on { name.to_ascii_uppercase() } else { name });
    }
    format!(
        "A={:02X} X={:02X} Y={:02X} S={:02X} PC={:04X} {flags} CYC={}",
        c.a, c.x, c.y, c.s, c.pc, c.cycles
    )
}

/// Sets registers and flags.
fn scramble(c: &mut Core, r: &mut Random) {
    let v = r.next();
    let bit = |n: u32| (v >> n) & 1 != 0;
    [c.a, c.x, c.y, c.s] = (v as u32).to_le_bytes();
    c.pc = (v >> 32) as u16;
    (c.c, c.z, c.i, c.d) = (bit(48), bit(49), bit(50), bit(51));
    (c.hardware_brk, c.halted) = (bit(52), false);
    (c.v, c.n) = (bit(53), bit(54));
    c.cycles = r.below(100_000);
}

fn fill(c: &mut Core, r: &mut Random) {
    for chunk in c.memory.as_chunks_mut().0 {
        *chunk = r.next().to_le_bytes();
    }
}

fn memory_line(c: &Core) -> String {
    format!("memory {:016X}", digest(FNV_BASIS, &c.memory[..]))
}

fn legal() -> Vec<u8> {
    (0..=255)
        .filter(|&op| opcode_cycles(op).is_some())
        .collect()
}

fn opcodes(line: Line) {
    line(&format!("{} opcodes", opcode_count()));
    for op in legal() {
        line(&format!("{op:02X} {} cycles", opcode_cycles(op).unwrap()));
    }
}

/// Name, PC, X, Y, S, bytes at PC, and addresses with their values.
type Corner = (
    &'static str,
    u16,
    u8,
    u8,
    u8,
    &'static [u8],
    &'static [(u16, u8)],
);

#[rustfmt::skip]
const CORNERS: &[Corner] = &[
    ("JMP (xxFF)", 0x0800, 0, 0, 0xff, &[0x6c, 0xff, 0x11], &[(0x11ff, 0x34), (0x1100, 0x12), (0x1200, 0x99)]),
    ("JMP (FFFF)", 0x0800, 0, 0, 0xff, &[0x6c, 0xff, 0xff], &[(0xffff, 0x34), (0xff00, 0x12), (0x0000, 0x99)]),
    ("LDA (FF),Y", 0x0800, 0, 2, 0xff, &[0xb1, 0xff], &[(0x00ff, 0xff), (0x0000, 0x30), (0x0100, 0x40), (0x3101, 0x55)]),
    ("LDA (FF,X)", 0x0800, 0, 0, 0xff, &[0xa1, 0xff], &[(0x00ff, 0x10), (0x0000, 0x30), (0x3010, 0x66)]),
    ("LDA (80,X) wrap", 0x0800, 0x90, 0, 0xff, &[0xa1, 0x80], &[(0x0010, 0x10), (0x0011, 0x30), (0x3010, 0x77)]),
    ("LDA FF,X wrap", 0x0800, 2, 0, 0xff, &[0xb5, 0xff], &[(0x0001, 0x88), (0x0101, 0x99)]),
    ("LDX FF,Y wrap", 0x0800, 0, 2, 0xff, &[0xb6, 0xff], &[(0x0001, 0x88), (0x0101, 0x99)]),
    ("LDA FFFF,X wrap", 0x0800, 2, 0, 0xff, &[0xbd, 0xff, 0xff], &[(0x0001, 0x42)]),
    ("STA FFFF,Y wrap", 0x0800, 0, 2, 0xff, &[0x99, 0xff, 0xff], &[]),
    ("opcode at FFFF", 0xffff, 0, 0, 0xff, &[0xad, 0x34, 0x12], &[(0x1234, 0x81)]),
    ("operand at FFFF", 0xfffe, 0, 0, 0xff, &[0xad, 0x34, 0x12], &[(0x1234, 0x81)]),
    ("branch back over 0000", 0x0000, 0, 0, 0xff, &[0xd0, 0x80], &[]),
    ("branch on over FFFF", 0xfff0, 0, 0, 0xff, &[0xd0, 0x7f], &[]),
    ("branch from page end", 0x08fe, 0, 0, 0xff, &[0xd0, 0xfd], &[]),
    ("JSR at S=00", 0x0800, 0, 0, 0x00, &[0x20, 0x00, 0x09], &[]),
    ("JSR over its stack", 0x01fd, 0, 0, 0xff, &[0x20, 0x00, 0x09], &[]),
    ("RTS at S=FF", 0x0800, 0, 0, 0xff, &[0x60], &[(0x0100, 0xff), (0x0101, 0xff), (0x0200, 0x12)]),
    ("RTI at S=FE", 0x0800, 0, 0, 0xfe, &[0x40], &[(0x01ff, 0xc3), (0x0100, 0x34), (0x0101, 0x12)]),
    ("BRK", 0x0800, 0, 0, 0x01, &[0x00], &[(0xfffe, 0x34), (0xffff, 0x12)]),
    ("INC D001", 0x0800, 0, 0, 0xff, &[0xee, 0x01, 0xd0], &[]),
    ("DEC D000", 0x0800, 0, 0, 0xff, &[0xce, 0x00, 0xd0], &[]),
    ("STX D002", 0x0800, 7, 0, 0xff, &[0x8e, 0x02, 0xd0], &[]),
];

fn corner_cases(line: Line) {
    for &(name, pc, x, y, s, bytes, poke) in CORNERS {
        for hardware in [false, true] {
            let mut c = Core::new();
            (c.pc, c.x, c.y, c.s, c.hardware_brk) = (pc, x, y, s, hardware);
            for (i, &b) in (0..).zip(bytes) {
                c.memory[usize::from(pc.wrapping_add(i))] = b;
            }
            for &(addr, value) in poke {
                c.memory[usize::from(addr)] = value;
            }
            let (core, end) = step(c, true);
            line(&format!("{name}: {end}"));
            line(&memory_line(&core));
        }
    }
}

/// Runs the instruction at PC, on the device or on plain memory.
fn step(core: Core, device: bool) -> (Core, String) {
    fn run<B: Bus>(c: &mut Cpu<B>) -> String {
        let options = RunOptions {
            slice: 1,
            halts: true,
            ..Default::default()
        };
        let got = c.run_from_memory(0xffff, options);
        format!("{} {:02X} {}", got.stop, got.opcode, state(&c.core))
    }
    if device {
        let mut c = Cpu {
            core,
            bus: Device::default(),
        };
        let end = run(&mut c) + &c.bus.log;
        (c.core, end)
    } else {
        let mut c = Cpu { core, bus: Flat };
        let end = run(&mut c);
        (c.core, end)
    }
}

/// Tries every operand of ADC or SBC, in binary and decimal.
fn arithmetic(op: u8, decimal: bool, carry: bool, line: Line) {
    let mut c = Cpu::new();
    for a in 0..=255 {
        for m in 0..=255 {
            (c.core.a, c.core.d, c.core.c, c.core.pc) = (a, decimal, carry, 0);
            if let Err(err) = c.execute_bytes(&[op, m]) {
                line(&err.to_string());
                return;
            }
            line(&format!("{a:02X},{m:02X}: {}", state(&c.core)));
        }
    }
}

fn one_opcode(op: u8, r: &mut Random, line: Line) {
    let mut c = Core::new();
    fill(&mut c, r);
    for i in 0..OP_CASES {
        scramble(&mut c, r);
        let [lo, hi, ..] = r.next().to_le_bytes();
        for (at, value) in (0..).zip([op, lo, hi]) {
            c.memory[usize::from(c.pc.wrapping_add(at))] = value;
        }
        let from = state(&c);
        let (core, end) = step(c, i % 2 == 1);
        c = core;
        line(&format!("{i}: {op:02X} {lo:02X} {hi:02X} {from} -> {end}"));
    }
    line(&memory_line(&c));
}

fn streams(ops: &[u8], r: &mut Random, line: Line) {
    let mut c = Cpu::new();
    fill(&mut c.core, r);
    for i in 0..STREAM_CASES {
        scramble(&mut c.core, r);
        let bytes: Vec<u8> = (0..r.below(8))
            .map(|_| {
                let v = r.next();
                if (v >> 8).is_multiple_of(16) {
                    v as u8
                } else {
                    ops[(v >> 16) as usize % ops.len()]
                }
            })
            .collect();
        let from = state(&c.core);
        let result = match c.execute_bytes(&bytes) {
            Ok(()) => "ok".into(),
            Err(err) => err.to_string(),
        };
        let to = state(&c.core);
        line(&format!("{i}: {} {from} -> {result} {to}", hex(&bytes)));
    }
    line(&memory_line(&c.core));
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

fn programs(ops: &[u8], r: &mut Random, line: Line) {
    let mut c = Cpu::with_bus(Device::default());
    for i in 0..RUN_CASES {
        for chunk in c.core.memory.as_chunks_mut::<4>().0 {
            let v = r.next();
            for (k, b) in chunk.iter_mut().enumerate() {
                *b = ops[(v >> (16 * k)) as usize % 0x10000 % ops.len()];
            }
        }
        // One undocumented byte in most programs.
        let at = r.below(65536) as usize;
        c.core.memory[at] = r.next() as u8;
        scramble(&mut c.core, r);
        let v = r.next();
        c.bus = Device {
            log: String::new(),
            irq_from: (v & 1 != 0).then_some(c.core.cycles + (v >> 8) % 400),
        };
        let v = r.next();
        let mut options = RunOptions {
            limit: (v >> 8) % 300 + 1,
            halts: v & 1 != 0,
            slice: if v & 2 != 0 { (v >> 24) % 100 + 1 } else { 0 },
            ..Default::default()
        };
        let v = r.next();
        let (break_at, pause_at) = ((v >> 8) as u8, (v >> 16) as u8);
        let mut break_when = |c: &mut Cpu<Device>| {
            write!(c.bus.log, " b{:04X}", c.core.pc).unwrap();
            c.core.pc as u8 == break_at
        };
        let mut pause_when = |c: &mut Cpu<Device>| {
            write!(c.bus.log, " p{:04X}", c.core.pc).unwrap();
            c.core.pc as u8 == pause_at
        };
        if v & 1 != 0 {
            options.break_when = Some(&mut break_when);
        }
        if v & 2 != 0 {
            options.pause_when = Some(&mut pause_when);
        }
        let from = state(&c.core);
        let v = r.next();
        let addr = (v >> 16) as u16;
        let got = if v & 1 != 0 {
            c.call_from_memory(addr, options)
        } else {
            c.run_from_memory(addr, options)
        };
        line(&format!(
            "{i}: {from} -> {} {:02X} {}{}",
            got.stop,
            got.opcode,
            state(&c.core),
            c.bus.log
        ));
        line(&memory_line(&c.core));
    }
}

const PIECES: [&str; 19] = [
    " ", ",", "\t", "$", "0x", "0X", "x", "0", "1", "9", "a", "F", "42", "fF", "g", "-", "é", "\n",
    "\r",
];

fn texts(r: &mut Random, line: Line) {
    let mut c = Core::new();
    fill(&mut c, r);
    for _ in 0..TEXT_CASES {
        scramble(&mut c, r);
        line(&c.format_state());
        let v = r.next();
        let start = v as u16;
        for s in c.disassemble(start, start.wrapping_add(((v >> 16) % 40) as u16)) {
            line(&s);
        }
        let text: String = (0..r.below(8))
            .map(|_| PIECES[r.below(PIECES.len() as u64) as usize])
            .collect();
        let shown = match parse_hex_bytes(&text) {
            Ok(bytes) => format!("{text} -> {}", hex(&bytes)),
            Err(err) => format!("{text} -> {err}"),
        };
        line(
            &shown
                .replace('\n', "\\n")
                .replace('\r', "\\r")
                .replace('\t', "\\t"),
        );
    }
    for s in c.disassemble(0x0001, 0x0000) {
        line(&s);
    }
}

/// Runs Klaus Dormann's test an instruction at a time. Its blocks follow each
/// other, so one block by itself means running up to it.
fn functional<W: Write>(t: &mut Trace<W>, rom: &[u8]) -> io::Result<()> {
    let only: Option<u64> = t
        .only
        .as_deref()
        .and_then(|name| name.strip_prefix("rom "))
        .and_then(|n| n.parse().ok());
    let full = t.only.is_some();
    let mut c = Cpu::new();
    c.core.hardware_brk = true;
    c.core.memory.copy_from_slice(rom);
    c.core.pc = 0x0400;
    let mut h = FNV_BASIS;
    for steps in 1..=ROM_LIMIT {
        let pc = c.core.pc;
        let options = RunOptions {
            slice: 1,
            ..Default::default()
        };
        let stop = c.run_from_memory(0xffff, options).stop;
        let block = (steps - 1) / ROM_BLOCK;
        if only == Some(block) {
            writeln!(t.out, "{steps}: {pc:04X} {stop} {}", state(&c.core))?;
        }
        let core = &c.core;
        let mut v = u64::from(core.pc)
            | u64::from(core.a) << 16
            | u64::from(core.x) << 24
            | u64::from(core.y) << 32
            | u64::from(core.s) << 40;
        for (i, on) in [core.n, core.v, core.d, core.i, core.z, core.c]
            .into_iter()
            .enumerate()
        {
            v |= u64::from(on) << (48 + i);
        }
        h = (h ^ v).wrapping_mul(FNV_PRIME);
        h = (h ^ (h >> 32) ^ core.cycles).wrapping_mul(FNV_PRIME);
        let done = core.pc == pc || stop == Stop::Unknown;
        if !full && (steps % ROM_BLOCK == 0 || done) {
            writeln!(t.out, "rom {block}: {h:016X}")?;
            t.n += 1;
        }
        if done {
            if !full {
                writeln!(
                    t.out,
                    "rom end: PC={:04X} {steps} instructions {} cycles {}",
                    core.pc,
                    core.cycles,
                    memory_line(core)
                )?;
                t.n += 1;
            }
            return Ok(());
        }
    }
    writeln!(t.out, "rom end: no trap")
}

fn run<W: Write>(t: &mut Trace<W>, rom: Option<&[u8]>) -> io::Result<()> {
    t.block("opcodes", |_, line| opcodes(line))?;
    t.block("corners", |_, line| corner_cases(line))?;
    for op in [0x69, 0xe9] {
        for v in 0..4 {
            t.block(&format!("arithmetic {op:02X} {v}"), |_, line| {
                arithmetic(op, v & 2 != 0, v & 1 != 0, line);
            })?;
        }
    }
    for op in 0..=255 {
        t.block(&format!("op {op:02X}"), |r, line| one_opcode(op, r, line))?;
    }
    let ops = legal();
    for i in 0..STREAM_BLOCKS {
        t.block(&format!("bytes {i}"), |r, line| streams(&ops, r, line))?;
    }
    for i in 0..RUN_BLOCKS {
        t.block(&format!("run {i}"), |r, line| programs(&ops, r, line))?;
    }
    for i in 0..TEXT_BLOCKS {
        t.block(&format!("text {i}"), texts)?;
    }
    if let Some(rom) = rom
        && t.only
            .as_deref()
            .is_none_or(|name| name.starts_with("rom "))
    {
        functional(t, rom)?;
    }
    // The comparison asks for this line, so a trace cut short is not taken
    // for a whole one.
    if t.only.is_none() {
        writeln!(t.out, "end: {} blocks", t.n)?;
    }
    t.out.flush()
}

fn start() -> Result<(), String> {
    let (mut rom, mut only) = (None, None);
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = args.next().ok_or(format!("{arg}: value missing"))?;
        match arg.as_str() {
            "-rom" => {
                let data = fs::read(&value).map_err(|err| format!("{value}: {err}"))?;
                if data.len() != MEMORY_SIZE {
                    return Err(format!("{value}: {} bytes, want {MEMORY_SIZE}", data.len()));
                }
                rom = Some(data);
            }
            "-block" => only = Some(value).filter(|name| !name.is_empty()),
            _ => return Err(format!("unknown option {arg}")),
        }
    }
    let mut t = Trace {
        out: BufWriter::new(io::stdout().lock()),
        only,
        n: 0,
    };
    run(&mut t, rom.as_deref()).map_err(|err| err.to_string())
}

fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("cputrace: {err}");
            ExitCode::FAILURE
        }
    }
}

// The Go program has the same values in its tests.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_is_splitmix64() {
        let mut r = Random(0);
        let got = [r.next(), r.next(), r.next()];
        let want = [0xe220a8397b1dcdaf, 0x6e789e6aa1b965f4, 0x06c45d188009454f];
        assert_eq!(got, want);
    }

    #[test]
    fn digest_is_fnv1a() {
        assert_eq!(digest(FNV_BASIS, b""), 0xcbf29ce484222325);
        assert_eq!(digest(FNV_BASIS, b"a"), 0xaf63dc4c8601ec8c);
        assert_eq!(digest(FNV_BASIS, b"foobar"), 0x85944171f73967e8);
    }

    #[test]
    fn one_block_prints_its_cases() {
        let mut t = Trace {
            out: Vec::new(),
            only: Some("op EA".into()),
            n: 0,
        };
        run(&mut t, None).unwrap();
        let text = String::from_utf8(t.out).unwrap();
        assert_eq!(text.lines().count(), OP_CASES as usize + 1);
        assert!(text.starts_with("0: EA "));
    }
}
