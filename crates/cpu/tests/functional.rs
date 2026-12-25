//! Klaus Dormann's 6502 functional test
//! (github.com/Klaus2m5/6502_65C02_functional_tests), loaded at $0000 and
//! started at $0400, with decimal tests. The binary is GPLv3, so it is not
//! committed; `make functional-rom` fetches it for Go and Rust alike.

use std::{env, fs, path::PathBuf};

use go65_cpu::{Cpu, RunOptions, Stop};

const START: u16 = 0x0400;
const SUCCESS: u16 = 0x3469;
/// The byte the test bumps before each case.
const CASE: usize = 0x0200;

#[test]
fn klaus_dormann_functional() {
    let path = env::var_os("FUNCTIONAL_TEST_BIN")
        .filter(|p| !p.is_empty())
        .map_or_else(
            || {
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("../../internal/cpu/testdata/6502_functional_test.bin")
            },
            PathBuf::from,
        );
    let data = match fs::read(&path) {
        Ok(data) => data,
        Err(err) => {
            let required = env::var_os("FUNCTIONAL_TEST_REQUIRED").is_some_and(|v| !v.is_empty());
            assert!(
                !required,
                "functional test binary not found: {}: {err}",
                path.display()
            );
            eprintln!("skipped: no functional test binary (run make functional-rom): {err}");
            return;
        }
    };
    assert_eq!(data.len(), 0x10000);
    let mut c = Cpu::new();
    c.core.hardware_brk = true;
    c.core.memory.copy_from_slice(&data);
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
    let case = c.core.memory[CASE];
    assert_eq!(
        c.core.pc,
        SUCCESS,
        "trapped in case ${case:02X}: {}",
        c.core.format_state()
    );
    assert_eq!((steps, c.core.cycles), (30_646_177, 96_241_367));
}
