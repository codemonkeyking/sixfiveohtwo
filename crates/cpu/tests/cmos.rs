//! The 65C02 that a bus can ask for, beside the NMOS processor.

use six_cpu::{Bus, Cpu, Error, Flat, FlatCmos, RunOptions, Stop};

fn cmos() -> Cpu<FlatCmos> {
    Cpu::with_bus(FlatCmos)
}

/// Runs bytes and gives the cycles they took.
#[track_caller]
fn run<B: Bus>(c: &mut Cpu<B>, bytes: &[u8]) -> u64 {
    let start = c.core.cycles;
    c.execute_bytes(bytes).unwrap();
    c.core.cycles - start
}

fn known<B: Bus>(bus: fn() -> B) -> Vec<u8> {
    let runs = |op: &u8| {
        let mut c = Cpu::with_bus(bus());
        let before = c.core.clone();
        let unknown = c.execute_bytes(&[*op]) == Err(Error::Unimplemented(*op));
        assert!(!unknown || c.core == before, "${op:02X}");
        !unknown
    };
    (0..=255).filter(runs).collect()
}

#[test]
fn only_a_bus_that_asks_gets_a_65c02() {
    let nmos = known(|| Flat);
    assert_eq!(nmos.len(), 151);
    assert!(!nmos.contains(&0x64));
    let cmos = known(|| FlatCmos);
    assert_eq!(cmos.len(), 254);
    assert!(!cmos.contains(&0xcb) && !cmos.contains(&0xdb));
}

#[test]
fn stz_stores_zero_and_keeps_the_flags() {
    let mut c = cmos();
    c.core.memory[0x10] = 0xff;
    c.core.memory[0x02] = 0xff;
    c.core.memory[0x2000] = 0xff;
    c.core.memory[0x2100] = 0xff;
    c.core.n = true;
    c.core.x = 3;
    assert_eq!(run(&mut c, &[0x64, 0x10]), 3);
    assert_eq!(run(&mut c, &[0x74, 0xff]), 4);
    assert_eq!(run(&mut c, &[0x9c, 0x00, 0x20]), 4);
    assert_eq!(run(&mut c, &[0x9e, 0xfd, 0x20]), 5);
    let at = |addr: usize| c.core.memory[addr];
    assert_eq!([at(0x10), at(0x02), at(0x2000), at(0x2100)], [0; 4]);
    assert_eq!((c.core.n, c.core.z), (true, false));
}

#[test]
fn bra_always_branches() {
    for (pc, offset, cycles, to) in [(0x300, 0x05, 3, 0x307), (0x300, 0x80, 4, 0x282)] {
        let mut c = cmos();
        c.core.pc = pc;
        assert_eq!(run(&mut c, &[0x80, offset]), cycles);
        assert_eq!(c.core.pc, to);
    }
}

#[test]
fn x_and_y_go_to_the_stack_and_back() {
    let mut c = cmos();
    (c.core.x, c.core.y) = (0x80, 0x00);
    assert_eq!(run(&mut c, &[0xda, 0x5a]), 6);
    assert_eq!(c.core.s, 0xfd);
    assert_eq!(run(&mut c, &[0xfa]), 4);
    assert_eq!((c.core.x, c.core.z, c.core.n), (0, true, false));
    assert_eq!(run(&mut c, &[0x7a]), 4);
    assert_eq!((c.core.y, c.core.z, c.core.n), (0x80, false, true));
}

#[test]
fn trb_and_tsb_test_and_change_bits() {
    let mut c = cmos();
    c.core.a = 0x0f;
    c.core.memory[0x10] = 0x3c;
    c.core.memory[0x2000] = 0xf0;
    assert_eq!(run(&mut c, &[0x14, 0x10]), 5);
    assert_eq!((c.core.memory[0x10], c.core.z), (0x30, false));
    assert_eq!(run(&mut c, &[0x0c, 0x00, 0x20]), 6);
    assert_eq!((c.core.memory[0x2000], c.core.z), (0xff, true));
    assert_eq!(run(&mut c, &[0x1c, 0x00, 0x20]), 6);
    assert_eq!((c.core.memory[0x2000], c.core.z), (0xf0, false));
    assert_eq!(run(&mut c, &[0x04, 0x10]), 5);
    assert_eq!((c.core.memory[0x10], c.core.z), (0x3f, true));
}

#[test]
fn a_counts_up_and_down() {
    let mut c = cmos();
    assert_eq!(run(&mut c, &[0x3a]), 2);
    assert_eq!((c.core.a, c.core.n), (0xff, true));
    assert_eq!(run(&mut c, &[0x1a]), 2);
    assert_eq!((c.core.a, c.core.z), (0, true));
}

#[test]
fn bit_has_more_modes_and_immediate_sets_only_z() {
    let mut c = cmos();
    c.core.a = 0x01;
    c.core.x = 1;
    c.core.memory[0x11] = 0xc0;
    c.core.memory[0x2100] = 0x41;
    assert_eq!(run(&mut c, &[0x34, 0x10]), 4);
    assert_eq!((c.core.n, c.core.v, c.core.z), (true, true, true));
    assert_eq!(run(&mut c, &[0x89, 0x01]), 2);
    assert_eq!((c.core.n, c.core.v, c.core.z), (true, true, false));
    assert_eq!(run(&mut c, &[0x3c, 0xff, 0x20]), 5);
    assert_eq!((c.core.n, c.core.v, c.core.z), (false, true, false));
}

#[test]
fn a_pointer_needs_no_index() {
    let mut c = cmos();
    c.core.pc = 0x300;
    c.core.memory[0xff] = 0x34; // the high byte is at $00
    c.core.memory[0x00] = 0x12;
    c.core.memory[0x1234] = 0x0f;
    c.core.y = 9;
    assert_eq!(run(&mut c, &[0xb2, 0xff]), 5);
    assert_eq!(c.core.a, 0x0f);
    c.core.a = 0xf0;
    assert_eq!(run(&mut c, &[0x12, 0xff]), 5);
    assert_eq!(c.core.a, 0xff);
    run(&mut c, &[0x32, 0xff]);
    assert_eq!(c.core.a, 0x0f);
    run(&mut c, &[0xd2, 0xff]);
    assert!(c.core.z && c.core.c);
    run(&mut c, &[0x72, 0xff]); // with the carry
    assert_eq!(c.core.a, 0x1f);
    c.core.c = true;
    run(&mut c, &[0xf2, 0xff]);
    assert_eq!(c.core.a, 0x10);
    run(&mut c, &[0x52, 0xff]);
    assert_eq!(c.core.a, 0x1f);
    assert_eq!(run(&mut c, &[0x92, 0xff]), 5);
    assert_eq!(c.core.memory[0x1234], 0x1f);
}

#[test]
fn jumps_through_a_table() {
    let mut c = cmos();
    c.core.x = 2;
    c.core.memory[0x2100] = 0x78;
    c.core.memory[0x2101] = 0x56;
    assert_eq!(run(&mut c, &[0x7c, 0xfe, 0x20]), 6);
    assert_eq!(c.core.pc, 0x5678);
}

#[test]
fn a_vector_may_cross_a_page() {
    fn target<B: Bus>(mut c: Cpu<B>) -> (u16, u64) {
        c.core.memory[0x20ff] = 0x00;
        c.core.memory[0x2100] = 0x30;
        c.core.memory[0x2000] = 0x40;
        let cycles = run(&mut c, &[0x6c, 0xff, 0x20]);
        (c.core.pc, cycles)
    }
    assert_eq!(target(cmos()), (0x3000, 6));
    assert_eq!(target(Cpu::new()), (0x4000, 5));
}

#[test]
fn bits_of_zero_page_change_and_branch() {
    let mut c = cmos();
    c.core.memory[0x10] = 0xff;
    assert_eq!(run(&mut c, &[0x37, 0x10]), 5); // RMB3
    assert_eq!(c.core.memory[0x10], 0xf7);
    assert_eq!(run(&mut c, &[0xb7, 0x10]), 5); // SMB3
    assert_eq!(c.core.memory[0x10], 0xff);
    c.core.pc = 0x300;
    assert_eq!(run(&mut c, &[0x3f, 0x10, 0x20]), 5); // BBR3
    assert_eq!(c.core.pc, 0x303);
    assert_eq!(run(&mut c, &[0xbf, 0x10, 0x20]), 6); // BBS3
    assert_eq!(c.core.pc, 0x326);
    assert_eq!(run(&mut c, &[0xbf, 0x10, 0x80]), 7);
    assert_eq!(c.core.pc, 0x2a9);
    assert!(!c.core.z && !c.core.n);
}

#[test]
fn unused_opcodes_only_take_time() {
    for (bytes, cycles) in [
        (&[0x03][..], 1),
        (&[0xfb], 1),
        (&[0x02, 0xff], 2),
        (&[0x44, 0xff], 3),
        (&[0xf4, 0xff], 4),
        (&[0x5c, 0xff, 0xff], 8),
        (&[0xdc, 0xff, 0xff], 4),
    ] {
        let mut c = cmos();
        let mut want = c.core.clone();
        want.memory[..bytes.len()].copy_from_slice(bytes);
        want.pc = bytes.len() as u16;
        want.cycles = cycles;
        run(&mut c, bytes);
        assert!(c.core == want, "{bytes:02X?} {}", c.core.format_state());
    }
}

#[test]
fn decimal_flags_come_from_the_result() {
    fn add<B: Bus>(mut c: Cpu<B>) -> (u8, bool, bool, bool, u64) {
        (c.core.d, c.core.c, c.core.a) = (true, true, 0x99);
        let cycles = run(&mut c, &[0x69, 0x00]);
        (c.core.a, c.core.c, c.core.z, c.core.n, cycles)
    }
    assert_eq!(add(cmos()), (0, true, true, false, 3));
    assert_eq!(add(Cpu::new()), (0, true, false, true, 2));

    fn subtract<B: Bus>(mut c: Cpu<B>) -> (u8, bool, bool, bool, u64) {
        (c.core.d, c.core.c, c.core.a) = (true, true, 0x00);
        let cycles = run(&mut c, &[0xe9, 0x21]);
        (c.core.a, c.core.c, c.core.z, c.core.n, cycles)
    }
    assert_eq!(subtract(cmos()), (0x79, false, false, false, 3));
    assert_eq!(subtract(Cpu::new()), (0x79, false, false, true, 2));

    let mut c = cmos();
    assert_eq!(run(&mut c, &[0x69, 0x01, 0xe9, 0x01]), 4); // binary
}

#[test]
fn shifts_are_faster_within_a_page() {
    fn costs<B: Bus>(mut c: Cpu<B>, op: u8) -> [u64; 2] {
        c.core.x = 1;
        [0x00, 0xff].map(|low| run(&mut c, &[op, low, 0x20]))
    }
    for op in [0x1e, 0x3e, 0x5e, 0x7e] {
        assert_eq!(costs(cmos(), op), [6, 7], "${op:02X}");
        assert_eq!(costs(Cpu::new(), op), [7, 7], "${op:02X}");
    }
    for op in [0xde, 0xfe] {
        assert_eq!(costs(cmos(), op), [7, 7], "${op:02X}");
    }
}

#[test]
fn an_interrupt_clears_d() {
    fn after<B: Bus>(mut c: Cpu<B>) -> (bool, u8) {
        c.core.hardware_brk = true;
        c.core.d = true;
        run(&mut c, &[0x00]);
        (c.core.d, c.core.memory[0x01fd] & 0x08)
    }
    assert_eq!(after(cmos()), (false, 0x08));
    assert_eq!(after(Cpu::new()), (true, 0x08));
}

#[test]
fn wai_stops_a_run() {
    let mut c = cmos();
    c.core.memory[0x300] = 0xcb;
    let got = c.call_from_memory(0x300, RunOptions::default());
    assert_eq!((got.stop, got.opcode), (Stop::Unknown, 0xcb));
}
