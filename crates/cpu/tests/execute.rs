//! Byte streams through `execute_bytes`, and single instructions.

use go65_cpu::{Cpu, Error, opcode_count, opcode_cycles};

fn run(bytes: &[u8], setup: impl FnOnce(&mut Cpu)) -> Cpu {
    let mut c = Cpu::new();
    setup(&mut c);
    c.execute_bytes(bytes).unwrap();
    c
}

#[test]
fn unknown_opcode_leaves_the_state() {
    let mut c = Cpu::new();
    (c.core.a, c.core.pc, c.core.cycles) = (0x11, 0x0800, 7);
    let before = c.core.clone();
    // The LDA before the unknown opcode does not run either.
    let err = c.execute_bytes(&[0xa9, 0x42, 0x02]).unwrap_err();
    assert_eq!(err, Error::Unimplemented(0x02));
    assert_eq!(err.to_string(), "unimplemented opcode $02");
    assert_eq!(c.core, before);
}

#[test]
fn incomplete_operand_leaves_the_state() {
    let mut c = Cpu::new();
    c.core.a = 1;
    let before = c.core.clone();
    for (bytes, text) in [
        (
            &[0xa9][..],
            "incomplete LDA #oper (A9 needs an operand byte)",
        ),
        (
            &[0xea, 0x8d, 0x00],
            "incomplete STA absolute (8D needs two operand bytes)",
        ),
    ] {
        assert_eq!(c.execute_bytes(bytes).unwrap_err().to_string(), text);
        assert_eq!(c.core, before);
    }
}

#[test]
fn no_bytes_do_nothing() {
    assert_eq!(run(&[], |_| {}).core, Cpu::new().core);
}

#[test]
fn a_store_reaches_the_last_address() {
    let c = run(&[0x8d, 0xff, 0xff], |c| c.core.a = 0x42);
    assert_eq!((c.core.memory[0xffff], c.core.pc), (0x42, 3));
}

#[test]
fn the_program_counter_wraps() {
    let c = run(&[0xa9, 0x42], |c| c.core.pc = 0xffff);
    assert_eq!((c.core.memory[0xffff], c.core.memory[0]), (0xa9, 0x42));
    assert_eq!((c.core.a, c.core.pc), (0x42, 1));
}

#[test]
fn legal_opcodes_execute_and_the_rest_are_refused() {
    assert_eq!(opcode_count(), 151);
    let ran = (0..=255)
        .filter(|&op| Cpu::new().execute_bytes(&[op, 0, 0]).is_ok())
        .count();
    assert_eq!(ran, 151);
    assert_eq!((opcode_cycles(0x02), opcode_cycles(0xea)), (None, Some(2)));
}

#[test]
fn lda_immediate_sets_n_and_z() {
    let c = run(&[0xa9, 0x42], |_| {});
    assert_eq!((c.core.a, c.core.z, c.core.n), (0x42, false, false));
    let c = run(&[0xa9, 0x00], |_| {});
    assert_eq!((c.core.a, c.core.z, c.core.n), (0, true, false));
    let c = run(&[0xa9, 0x80], |_| {});
    assert_eq!((c.core.a, c.core.z, c.core.n), (0x80, false, true));
}

#[test]
fn indexed_store_and_indirect_load() {
    let c = run(&[0xa9, 0x99, 0x95, 0x10], |c| c.core.x = 1);
    assert_eq!(c.core.memory[0x11], 0x99);
    let c = run(&[0xbd, 0xff, 0x01], |c| {
        c.core.x = 1;
        c.core.memory[0x0200] = 0x80;
    });
    assert_eq!(c.core.a, 0x80);
    let c = run(&[0xa1, 0x20], |c| {
        c.core.memory[0x21] = 0x30;
        c.core.memory[0x3000] = 0xab;
    });
    assert_eq!(c.core.a, 0xab);
}

#[test]
fn a_zero_page_pointer_wraps_in_the_zero_page() {
    let c = run(&[0xb1, 0xff], |c| {
        c.core.pc = 0x0800;
        c.core.y = 2;
        c.core.memory[0xff] = 0x00;
        c.core.memory[0x00] = 0x30;
        c.core.memory[0x3002] = 0xcd;
    });
    assert_eq!(c.core.a, 0xcd);
}

#[test]
fn transfers() {
    let c = run(
        &[0xa9, 0x07, 0xaa, 0xa8, 0x9a, 0xa9, 0x00, 0xba, 0x8a],
        |_| {},
    );
    assert_eq!((c.core.a, c.core.x, c.core.y, c.core.s), (7, 7, 7, 7));
}

#[test]
fn flags_set_and_clear() {
    let c = run(&[0x38, 0x78, 0xf8], |_| {});
    assert!(c.core.c && c.core.i && c.core.d);
    let c = run(&[0x38, 0x78, 0xf8, 0x18, 0x58, 0xd8, 0xb8], |c| {
        c.core.v = true
    });
    assert!(!c.core.c && !c.core.i && !c.core.d && !c.core.v);
}

#[test]
fn branches() {
    assert_eq!(run(&[0xf0, 0x02], |c| c.core.z = true).core.pc, 4);
    assert_eq!(run(&[0xf0, 0x10], |_| {}).core.pc, 2);
}

#[test]
fn adc_overflow_and_sbc() {
    let c = run(&[0x69, 0x50], |c| c.core.a = 0x50);
    assert_eq!((c.core.a, c.core.v, c.core.c), (0xa0, true, false));
    let c = run(&[0xe9, 0x01], |c| (c.core.a, c.core.c) = (1, true));
    assert_eq!((c.core.a, c.core.z, c.core.c), (0, true, true));
}

#[test]
fn rotates_take_the_carry_in() {
    let c = run(&[0x2a], |c| (c.core.a, c.core.c) = (0x40, true)); // ROL A
    assert_eq!((c.core.a, c.core.c, c.core.n), (0x81, false, true));
    let c = run(&[0x6a], |c| (c.core.a, c.core.c) = (0x02, true)); // ROR A
    assert_eq!((c.core.a, c.core.c, c.core.n), (0x81, false, true));
    let c = run(&[0x6a], |c| c.core.a = 0x01);
    assert_eq!((c.core.a, c.core.c, c.core.z), (0, true, true));
}

#[test]
fn shifts_push_and_pull() {
    // ASL, LSR, ROL and ROR of $80, then PHA and PLA.
    let c = run(&[0x0a, 0x4a, 0x2a, 0x6a, 0x48, 0x68], |c| c.core.a = 0x80);
    assert_eq!(
        (c.core.a, c.core.z, c.core.c, c.core.s),
        (0, true, false, 0xff)
    );
}

#[test]
fn jmp_indirect_stays_in_the_page() {
    let c = run(&[0x6c, 0x00, 0x20], |c| c.core.memory[0x2001] = 0x30);
    assert_eq!(c.core.pc, 0x3000);
    let c = run(&[0x6c, 0xff, 0x11], |c| {
        c.core.memory[0x1100] = 0x20;
        c.core.memory[0x1200] = 0x99;
    });
    assert_eq!((c.core.pc, c.core.cycles), (0x2000, 5));
}

#[test]
fn the_stack_wraps() {
    let c = run(&[0x48], |c| (c.core.a, c.core.s) = (0x55, 0x00));
    assert_eq!((c.core.memory[0x0100], c.core.s), (0x55, 0xff));
}

#[test]
fn php_plp_keep_every_flag() {
    let set = |c: &mut Cpu| {
        (c.core.c, c.core.z, c.core.i) = (true, true, true);
        (c.core.d, c.core.v, c.core.n) = (true, true, true);
    };
    let c = run(&[0x08, 0x18, 0x28], set);
    assert!(c.core.c && c.core.z && c.core.i && c.core.d && c.core.v && c.core.n);
    assert_eq!(c.core.memory[0x01ff], 0xff);
    let c = run(&[0x08], |_| {});
    assert_eq!(c.core.memory[0x01ff], 0x30);
}

#[test]
fn rti_pulls_status_and_address() {
    let c = run(&[0x40], |c| {
        c.core.memory[0x01fd..0x0200].copy_from_slice(&[0x01, 0x00, 0x12]);
        c.core.s = 0xfc;
    });
    assert_eq!((c.core.pc, c.core.c, c.core.s), (0x1200, true, 0xff));
}

#[test]
fn hardware_brk_takes_the_vector() {
    let c = run(&[0x00], |c| {
        c.core.hardware_brk = true;
        c.core.memory[0xfffe..].copy_from_slice(&[0x00, 0x90]);
        c.core.pc = 0x0800;
        (c.core.c, c.core.n) = (true, true);
    });
    assert_eq!(
        (c.core.pc, c.core.i, c.core.s, c.core.cycles),
        (0x9000, true, 0xfc, 7)
    );
    // Status, with B and bit 5 set, then PC+2.
    assert_eq!(c.core.memory[0x01fd..0x0200], [0x81 | 0x30, 0x02, 0x08]);
}
