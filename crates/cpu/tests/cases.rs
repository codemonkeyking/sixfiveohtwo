//! The cases of github.com/SingleStepTests/65x02 for WDC's 65C02, 10,000 for
//! each opcode: registers, memory and the number of cycles. They are a
//! gigabyte, so `make cmos-cases` fetches them and they are not committed.

use std::path::Path;
use std::{env, fs};

use six_cpu::{Cpu, FlatCmos, RunOptions, Stop};

/// Registers and memory before or after a case.
struct State {
    /// PC, S, A, X, Y and P.
    registers: [u16; 6],
    ram: Vec<(u16, u8)>,
}

/// The numbers in the text behind `key`, up to `end`.
fn numbers(text: &str, key: &str, end: &str) -> Vec<u16> {
    let rest = text.split_once(key).unwrap().1;
    let part = rest.split_once(end).unwrap().0;
    let digits = part.split(|c: char| !c.is_ascii_digit());
    let digits = digits.filter(|part| !part.is_empty());
    digits.map(|part| part.parse().unwrap()).collect()
}

fn state(text: &str) -> State {
    let register = |name: &str| numbers(text, &format!("\"{name}\":"), ",")[0];
    let ram = numbers(text, "\"ram\":", "]]");
    State {
        registers: ["pc", "s", "a", "x", "y", "p"].map(register),
        ram: ram.chunks(2).map(|at| (at[0], at[1] as u8)).collect(),
    }
}

/// Runs one case and says what is wrong.
fn check(c: &mut Cpu<FlatCmos>, op: u8, case: &str) -> Result<(), String> {
    let (_, rest) = case.split_once("\"initial\":").unwrap();
    let (before, rest) = rest.split_once("\"final\":").unwrap();
    let (after, bus) = rest.split_once("\"cycles\":").unwrap();
    let (before, after) = (state(before), state(after));
    let want_cycles = match op {
        // An unused opcode: masswerk's table gives it 8, and the cases 4.
        0x5c => 8,
        _ => bus.matches("\"read\"").count() + bus.matches("\"write\"").count(),
    };

    for &(addr, value) in &before.ram {
        c.core.memory[usize::from(addr)] = value;
    }
    let [pc, s, a, x, y, p] = before.registers;
    let flag = |bit: u16| p >> bit & 1 != 0;
    let core = &mut c.core;
    core.pc = pc;
    [core.s, core.a, core.x, core.y] = [s, a, x, y].map(|r| r as u8);
    (core.c, core.z, core.i, core.d) = (flag(0), flag(1), flag(2), flag(3));
    (core.v, core.n) = (flag(6), flag(7));
    core.cycles = 0;
    core.hardware_brk = true;
    let options = RunOptions {
        limit: 1,
        ..Default::default()
    };
    // No case returns to this address on purpose, and one step is all.
    let got = c.run_from_memory(0, options);

    let core = &c.core;
    let flags = [core.c, core.z, core.i, core.d, true, true, core.v, core.n];
    let flags = (0..).zip(flags);
    let p = flags.fold(0, |p, (bit, set)| p | u16::from(set) << bit);
    let bytes = [core.s, core.a, core.x, core.y].map(u16::from);
    let registers = [core.pc, bytes[0], bytes[1], bytes[2], bytes[3], p];
    let mut want = after.registers;
    want[5] |= 0x30; // B and the bit without a name are not in the processor
    let wrong = after
        .ram
        .iter()
        .find(|at| core.memory[usize::from(at.0)] != at.1);
    if got.stop == Stop::Unknown {
        return Err(format!("${op:02X} is unknown"));
    }
    if registers != want || wrong.is_some() || core.cycles != want_cycles as u64 {
        return Err(format!(
            "${op:02X} {case}: {registers:?} in {} cycles, not {want:?} in {want_cycles}; {wrong:?}",
            core.cycles
        ));
    }
    Ok(())
}

#[test]
fn every_opcode_does_as_the_cases_say() {
    // Not only because they are there: they take minutes if not optimized.
    if env::var_os("CMOS_CASES_REQUIRED").is_none_or(|v| v.is_empty()) {
        eprintln!("skipped: make cmos-cases runs the cases");
        return;
    }
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/wdc65c02");
    let mut c = Cpu::with_bus(FlatCmos);
    let mut wrong = Vec::new();
    let mut ran = 0;
    for op in (0..=255).filter(|op| ![0xcb, 0xdb].contains(op)) {
        let text = fs::read_to_string(dir.join(format!("{op:02x}.json"))).unwrap();
        let cases = text.split("\"name\":").skip(1);
        let mut failed = Vec::new();
        for case in cases {
            ran += 1;
            failed.extend(check(&mut c, op, case).err());
        }
        if let Some(first) = failed.first() {
            wrong.push(format!(
                "{} of ${op:02X} fail, first: {first}",
                failed.len()
            ));
        }
    }
    println!("{ran} cases");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
