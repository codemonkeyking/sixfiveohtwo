//! The programs on the 68000 and 68030. Without the compiler and the emulator,
//! which `make compare` asks for, the tests that need them are skipped.

use std::env;
use std::ffi::OsStr;
use std::fs;

use six_compare::gcc::{self, KINDS, missing};
use six_compare::m68k::{Model, runner};
use six_compare::programs::{BY_HAND, PROGRAMS, right};
use six_compare::report;

fn ready() -> bool {
    let tools = missing(&env::var_os("PATH").unwrap_or_default(), "c++");
    let ready = tools.is_ok() && runner().exists();
    if !ready {
        eprintln!("skipped: no compiler or no emulator (run make compare)");
    }
    ready
}

#[test]
fn a_missing_tool_is_named_with_how_to_get_it() {
    let err = missing(OsStr::new(""), "c++").unwrap_err();
    for part in [
        "m68k-elf-gcc: not found (brew install m68k-elf-gcc)",
        "m68k-elf-as: not found (brew install m68k-elf-binutils)",
        "c++: not found",
    ] {
        assert!(err.contains(part), "{part} in {err}");
    }
}

#[test]
fn compiled_programs_give_their_results_on_the_68000() {
    if !ready() {
        return;
    }
    for (name, _) in PROGRAMS {
        for kind in &KINDS {
            if kind.measures(name) {
                let code = gcc::compiled(name, "68000", kind).unwrap();
                right(name, "68000", code.measure(Model::M68000)).unwrap();
            }
        }
    }
}

#[test]
fn code_by_hand_gives_its_results_on_both() {
    if !ready() {
        return;
    }
    let cached = Model::M68030 {
        caches: true,
        clocks: 5,
    };
    for name in BY_HAND {
        let code = gcc::by_hand(name, "68000").unwrap();
        right(name, "68000", code.measure(Model::M68000)).unwrap();
        right(name, "68030", code.measure(cached)).unwrap();
    }
    let scaled = gcc::by_hand("matrix", "68030").unwrap();
    right("matrix", "68030", scaled.measure(cached)).unwrap();
}

#[test]
fn a_wrong_result_is_refused_with_both() {
    if !ready() {
        return;
    }
    let sieve = gcc::by_hand("sieve", "68000").unwrap();
    let err = right("crc", "68000", sieve.measure(Model::M68000)).unwrap_err();
    assert_eq!(err, "crc on the 68000 gives 172, not 533");
}

#[test]
fn the_report_names_the_tools() {
    let report = fs::read_to_string(report::file()).unwrap();
    for part in [gcc::VERSION, gcc::OPTIONS, "7bf618e"] {
        assert!(report.contains(part), "{part} in the report");
    }
}
