//! Klaus Dormann's functional tests of the 6502 and the 65C02
//! (github.com/Klaus2m5/6502_65C02_functional_tests), loaded at $0000 and
//! started at $0400. That of the 6502 has decimal tests. The binaries are
//! GPLv3, so they are not committed; `make functional-rom` fetches them.

use std::{env, fs, path::PathBuf};

use six_cpu::{Bus, Cpu, Flat, FlatCmos, RunOptions, Stop};

const START: u16 = 0x0400;

/// Reads a test, or `None` when it is missing and need not be there.
fn image(variable: &str, name: &str) -> Option<Vec<u8>> {
    let path = env::var_os(variable).filter(|p| !p.is_empty()).map_or_else(
        || {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("testdata")
                .join(name)
        },
        PathBuf::from,
    );
    match fs::read(&path) {
        Ok(data) => Some(data),
        Err(err) => {
            let required = env::var_os("FUNCTIONAL_TEST_REQUIRED").is_some_and(|v| !v.is_empty());
            assert!(
                !required,
                "functional test binary not found: {}: {err}",
                path.display()
            );
            eprintln!("skipped: no functional test binary (run make functional-rom): {err}");
            None
        }
    }
}

/// Runs a test until it traps, which has to be at `success`, and gives its
/// steps and cycles. It keeps the number of its case at `case`.
fn run<B: Bus>(bus: B, data: &[u8], success: u16, case: usize) -> (u64, u64) {
    assert_eq!(data.len(), 0x10000);
    let mut c = Cpu::with_bus(bus);
    c.core.hardware_brk = true;
    c.core.memory.copy_from_slice(data);
    c.core.pc = START;
    let mut steps = 0_u64;
    loop {
        steps += 1;
        let pc = c.core.pc;
        let got = c.run_from_memory(
            0xffff,
            RunOptions {
                slice: 1,
                ..Default::default()
            },
        );
        assert_ne!(
            got.stop,
            Stop::Unknown,
            "opcode ${:02X} at ${pc:04X}",
            got.opcode
        );
        if c.core.pc == pc {
            break; // a trap jumps to itself
        }
        assert!(steps < 100_000_000, "no trap, PC=${pc:04X}");
    }
    let case = c.core.memory[case];
    assert_eq!(
        c.core.pc,
        success,
        "trapped in case ${case:02X}: {}",
        c.core.format_state()
    );
    (steps, c.core.cycles)
}

#[test]
fn klaus_dormann_functional() {
    if let Some(data) = image("FUNCTIONAL_TEST_BIN", "6502_functional_test.bin") {
        let took = run(Flat, &data, 0x3469, 0x0200);
        assert_eq!(took, (30_646_177, 96_241_367));
    }
}

#[test]
fn klaus_dormann_extended_opcodes() {
    if let Some(data) = image("CMOS_TEST_BIN", "65C02_extended_opcodes_test.bin") {
        run(FlatCmos, &data, 0x24f1, 0x0202);
    }
}
