//! The masswerk cycle table: https://www.masswerk.at/6502/ (ADR 0048).

use go65_cpu::{Cpu, RunOptions, opcode_cycles};

#[derive(Clone, Copy, PartialEq)]
enum Extra {
    None,
    /// `*`: one more when an indexed read crosses a page.
    Cross,
    /// `**`: one more when taken, two when taken to another page.
    Branch,
}

use Extra::{Branch, Cross, None as Same};

/// The legal NMOS set with its base cycles.
#[rustfmt::skip]
const NMOS: [(u8, u64, Extra); 151] = [
    (0x00, 7, Same), (0x01, 6, Same), (0x05, 3, Same), (0x06, 5, Same), (0x08, 3, Same),
    (0x09, 2, Same), (0x0a, 2, Same), (0x0d, 4, Same), (0x0e, 6, Same), (0x10, 2, Branch),
    (0x11, 5, Cross), (0x15, 4, Same), (0x16, 6, Same), (0x18, 2, Same), (0x19, 4, Cross),
    (0x1d, 4, Cross), (0x1e, 7, Same), (0x20, 6, Same), (0x21, 6, Same), (0x24, 3, Same),
    (0x25, 3, Same), (0x26, 5, Same), (0x28, 4, Same), (0x29, 2, Same), (0x2a, 2, Same),
    (0x2c, 4, Same), (0x2d, 4, Same), (0x2e, 6, Same), (0x30, 2, Branch), (0x31, 5, Cross),
    (0x35, 4, Same), (0x36, 6, Same), (0x38, 2, Same), (0x39, 4, Cross), (0x3d, 4, Cross),
    (0x3e, 7, Same), (0x40, 6, Same), (0x41, 6, Same), (0x45, 3, Same), (0x46, 5, Same),
    (0x48, 3, Same), (0x49, 2, Same), (0x4a, 2, Same), (0x4c, 3, Same), (0x4d, 4, Same),
    (0x4e, 6, Same), (0x50, 2, Branch), (0x51, 5, Cross), (0x55, 4, Same), (0x56, 6, Same),
    (0x58, 2, Same), (0x59, 4, Cross), (0x5d, 4, Cross), (0x5e, 7, Same), (0x60, 6, Same),
    (0x61, 6, Same), (0x65, 3, Same), (0x66, 5, Same), (0x68, 4, Same), (0x69, 2, Same),
    (0x6a, 2, Same), (0x6c, 5, Same), (0x6d, 4, Same), (0x6e, 6, Same), (0x70, 2, Branch),
    (0x71, 5, Cross), (0x75, 4, Same), (0x76, 6, Same), (0x78, 2, Same), (0x79, 4, Cross),
    (0x7d, 4, Cross), (0x7e, 7, Same), (0x81, 6, Same), (0x84, 3, Same), (0x85, 3, Same),
    (0x86, 3, Same), (0x88, 2, Same), (0x8a, 2, Same), (0x8c, 4, Same), (0x8d, 4, Same),
    (0x8e, 4, Same), (0x90, 2, Branch), (0x91, 6, Same), (0x94, 4, Same), (0x95, 4, Same),
    (0x96, 4, Same), (0x98, 2, Same), (0x99, 5, Same), (0x9a, 2, Same), (0x9d, 5, Same),
    (0xa0, 2, Same), (0xa1, 6, Same), (0xa2, 2, Same), (0xa4, 3, Same), (0xa5, 3, Same),
    (0xa6, 3, Same), (0xa8, 2, Same), (0xa9, 2, Same), (0xaa, 2, Same), (0xac, 4, Same),
    (0xad, 4, Same), (0xae, 4, Same), (0xb0, 2, Branch), (0xb1, 5, Cross), (0xb4, 4, Same),
    (0xb5, 4, Same), (0xb6, 4, Same), (0xb8, 2, Same), (0xb9, 4, Cross), (0xba, 2, Same),
    (0xbc, 4, Cross), (0xbd, 4, Cross), (0xbe, 4, Cross), (0xc0, 2, Same), (0xc1, 6, Same),
    (0xc4, 3, Same), (0xc5, 3, Same), (0xc6, 5, Same), (0xc8, 2, Same), (0xc9, 2, Same),
    (0xca, 2, Same), (0xcc, 4, Same), (0xcd, 4, Same), (0xce, 6, Same), (0xd0, 2, Branch),
    (0xd1, 5, Cross), (0xd5, 4, Same), (0xd6, 6, Same), (0xd8, 2, Same), (0xd9, 4, Cross),
    (0xdd, 4, Cross), (0xde, 7, Same), (0xe0, 2, Same), (0xe1, 6, Same), (0xe4, 3, Same),
    (0xe5, 3, Same), (0xe6, 5, Same), (0xe8, 2, Same), (0xe9, 2, Same), (0xea, 2, Same),
    (0xec, 4, Same), (0xed, 4, Same), (0xee, 6, Same), (0xf0, 2, Branch), (0xf1, 5, Cross),
    (0xf5, 4, Same), (0xf6, 6, Same), (0xf8, 2, Same), (0xf9, 4, Cross), (0xfd, 4, Cross),
    (0xfe, 7, Same),
];

#[test]
fn base_cycles_match_masswerk() {
    for op in 0..=255 {
        let mut rows = NMOS.iter().filter(|row| row.0 == op);
        assert_eq!(opcode_cycles(op), rows.next().map(|row| row.1), "${op:02X}");
        assert!(rows.next().is_none(), "${op:02X} twice");
    }
}

/// Runs `op` at $08F0 with an operand that crosses a page or not, and with
/// all flags set or clear, and returns the cycles.
fn cycles(op: u8, cross: bool, flags: bool) -> u64 {
    let mut c = Cpu::new();
    // $20FF is an address for the absolute modes; ($FF),Y reads $30FF.
    c.core.memory[0x08f0..0x08f3].copy_from_slice(&[op, 0xff, 0x20]);
    (c.core.memory[0x00ff], c.core.memory[0x0000]) = (0xff, 0x30);
    if cross {
        (c.core.x, c.core.y) = (1, 1);
    }
    (c.core.c, c.core.z, c.core.v, c.core.n) = (flags, flags, flags, flags);
    c.core.pc = 0x08f0;
    c.run_from_memory(
        0xffff,
        RunOptions {
            slice: 1,
            ..Default::default()
        },
    );
    c.core.cycles
}

#[test]
fn page_crosses_cost_reads_one_more() {
    for (op, base, extra) in NMOS {
        if extra != Branch {
            assert_eq!(cycles(op, false, false), base, "${op:02X}");
            let more = u64::from(extra == Cross);
            assert_eq!(
                cycles(op, true, false),
                base + more,
                "${op:02X} across a page"
            );
        }
    }
}

#[test]
fn branches_cost_more_when_taken() {
    for (op, base, extra) in NMOS {
        if extra == Branch {
            let mut both = [cycles(op, false, false), cycles(op, false, true)];
            both.sort();
            assert_eq!(both, [base, base + 1], "${op:02X}");
        }
    }
}

fn bne(pc: u16, offset: u8) -> (u16, u64) {
    let mut c = Cpu::new();
    c.core.pc = pc;
    c.execute_bytes(&[0xd0, offset]).unwrap();
    (c.core.pc, c.core.cycles)
}

#[test]
fn a_branch_to_another_page_costs_two_more() {
    assert_eq!(bne(0x0810, 0xf0), (0x0802, 3)); // back, same page
    assert_eq!(bne(0x08f0, 0x20), (0x0912, 4));
    assert_eq!(bne(0x00fd, 0x01), (0x0100, 4)); // from $00FF, the next instruction
    assert_eq!(bne(0x0000, 0xfd), (0xffff, 4)); // around the end of memory
}
