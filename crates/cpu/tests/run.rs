//! Runs from memory: every way they stop, and interrupts.

use go65_cpu::{Bus, Core, Cpu, Outcome, RunOptions, Stop};

fn with_program(addr: usize, program: &[u8]) -> Cpu {
    let mut c = Cpu::new();
    c.core.memory[addr..addr + program.len()].copy_from_slice(program);
    c
}

fn limit(limit: u64) -> RunOptions<'static> {
    RunOptions {
        limit,
        ..Default::default()
    }
}

fn slice(slice: u64) -> RunOptions<'static> {
    RunOptions {
        slice,
        ..Default::default()
    }
}

#[test]
fn a_call_ends_with_rts() {
    let mut c = with_program(0x0800, &[0xa9, 0x55, 0x60]);
    c.core.pc = 0x1000;
    let got = c.call_from_memory(0x0800, RunOptions::default());
    assert_eq!(
        got,
        Outcome {
            opcode: 0,
            stop: Stop::Rts
        }
    );
    assert_eq!((c.core.a, c.core.pc, c.core.s), (0x55, 0x1000, 0xff));
}

#[test]
fn brk_stops_after_one_byte() {
    let mut c = with_program(0x0800, &[0x00]);
    c.core.pc = 0x0800;
    let got = c.run_from_memory(0xffff, RunOptions::default());
    assert_eq!(
        got,
        Outcome {
            opcode: 0,
            stop: Stop::Brk
        }
    );
    assert_eq!((c.core.pc, c.core.s, c.core.i), (0x0801, 0xff, false));
}

#[test]
fn an_unknown_opcode_stops_before_it() {
    let mut c = with_program(0x0400, &[0x02]);
    c.core.pc = 0x0400;
    let got = c.run_from_memory(0xffff, RunOptions::default());
    assert_eq!(
        got,
        Outcome {
            opcode: 0x02,
            stop: Stop::Unknown
        }
    );
    assert_eq!((c.core.pc, c.core.cycles), (0x0400, 0));
}

#[test]
fn break_comes_before_pause() {
    let mut c = with_program(0x1000, &[0xea]);
    c.core.pc = 0x1000;
    let (mut yes, mut no) = (|_: &mut Cpu| true, |_: &mut Cpu| false);
    let options = RunOptions {
        pause_when: Some(&mut yes),
        ..Default::default()
    };
    assert_eq!(
        c.run_from_memory(0xffff, options),
        Outcome {
            opcode: 0xea,
            stop: Stop::Pause
        }
    );
    let mut also = |_: &mut Cpu| true;
    let options = RunOptions {
        break_when: Some(&mut yes),
        pause_when: Some(&mut also),
        ..Default::default()
    };
    assert_eq!(
        c.run_from_memory(0xffff, options),
        Outcome {
            opcode: 0xea,
            stop: Stop::Break
        }
    );
    assert_eq!(c.core.pc, 0x1000);
    let options = RunOptions {
        break_when: Some(&mut no),
        slice: 1,
        ..Default::default()
    };
    assert_eq!(c.run_from_memory(0xffff, options).stop, Stop::Slice);
}

#[test]
fn a_slice_that_ends_at_the_return_is_an_rts() {
    let mut c = with_program(0x0800, &[0x60]);
    c.core.memory[0x0900..0x0902].copy_from_slice(&[0xa9, 0x55]);
    c.core.pc = 0x0900;
    assert_eq!(c.call_from_memory(0x0800, slice(1)).stop, Stop::Rts);
    assert_eq!((c.core.pc, c.core.a), (0x0900, 0));
}

#[test]
fn a_runaway_program_stops_at_the_limit() {
    let mut c = with_program(0x0800, &[0x4c, 0x00, 0x08]); // JMP $0800
    c.core.pc = 0x0900;
    assert_eq!(c.call_from_memory(0x0800, limit(100)).stop, Stop::Limit);
    assert_eq!((c.core.pc, c.core.cycles), (0x0800, 300));
    assert_eq!(
        c.run_from_memory(0xffff, RunOptions::default()).stop,
        Stop::Limit
    );
    assert_eq!(c.core.cycles, 300 + 3 * 1_048_576);
}

#[test]
fn stops_print_their_names() {
    let all = [
        (Stop::Rts, "rts"),
        (Stop::Brk, "brk"),
        (Stop::Unknown, "unknown"),
        (Stop::Break, "break"),
        (Stop::Pause, "pause"),
        (Stop::Halt, "halt"),
        (Stop::Slice, "slice"),
        (Stop::Limit, "limit"),
    ];
    for (stop, name) in all {
        assert_eq!(stop.to_string(), name);
    }
}

#[test]
fn hardware_brk_returns_with_rti() {
    // The byte after BRK is padding that the return skips.
    let mut c = with_program(0x0800, &[0x00, 0xea, 0xea]);
    c.core.hardware_brk = true;
    c.core.memory[0xfffe..].copy_from_slice(&[0x00, 0x90]);
    c.core.memory[0x9000] = 0x40; // RTI
    c.core.pc = 0x0800;
    assert_eq!(c.run_from_memory(0x0803, limit(10)).stop, Stop::Rts);
    assert_eq!(c.core.pc, 0x0803);
}

#[test]
fn hardware_brk_does_not_stop_a_run() {
    let mut c = with_program(0x9000, &[0xa9, 0x07, 0x60]); // LDA #7, RTS
    c.core.hardware_brk = true;
    c.core.memory[0xfffe..].copy_from_slice(&[0x00, 0x90]);
    let got = c.call_from_memory(0x0800, limit(10));
    assert_ne!(got.stop, Stop::Brk);
    assert_eq!(c.core.a, 7);
}

/// An IRQ line the test holds.
struct Line(bool);

impl Bus for Line {
    fn irq(&mut self, _: &mut Core) -> bool {
        self.0
    }
}

/// A program at $0A05, a handler at $9000 and a held line.
fn irq_machine(program: &[u8], handler: &[u8]) -> Cpu<Line> {
    let mut c = Cpu::with_bus(Line(true));
    c.core.memory[0xfffe..].copy_from_slice(&[0x00, 0x90]);
    c.core.memory[0x0a05..0x0a05 + program.len()].copy_from_slice(program);
    c.core.memory[0x9000..0x9000 + handler.len()].copy_from_slice(handler);
    c.core.pc = 0x0a05;
    c
}

fn go(c: &mut Cpu<Line>, limit: u64) -> Stop {
    let options = RunOptions {
        limit,
        ..Default::default()
    };
    c.run_from_memory(0xffff, options).stop
}

#[test]
fn irq_takes_the_vector() {
    let mut c = irq_machine(&[0xea], &[0xea]);
    c.core.c = true;
    go(&mut c, 1);
    assert_eq!(
        (c.core.pc, c.core.i, c.core.s, c.core.cycles),
        (0x9000, true, 0xfc, 7)
    );
    // Status with bit 5 set and B clear, then PC.
    assert_eq!(c.core.memory[0x01fd..0x0200], [0x21, 0x05, 0x0a]);
}

#[test]
fn irq_returns_with_rti() {
    let mut c = irq_machine(&[0xea], &[0x18, 0x40]); // CLC, RTI
    c.core.c = true;
    go(&mut c, 1);
    c.bus.0 = false;
    go(&mut c, 2);
    assert_eq!(
        (c.core.pc, c.core.c, c.core.i, c.core.s),
        (0x0a05, true, false, 0xff)
    );
}

#[test]
fn irq_waits_for_cli() {
    let mut c = irq_machine(&[0xea, 0x58, 0xea], &[0xea]); // NOP, CLI, NOP
    c.core.i = true;
    go(&mut c, 2);
    assert_eq!((c.core.pc, c.core.s), (0x0a07, 0xff));
    go(&mut c, 1);
    assert_eq!((c.core.pc, c.core.memory[0x01fe]), (0x9000, 0x07));
}

// The terminal session prints a character each time the pause check sees
// COUT, so an IRQ that lands there must not show the address twice.
#[test]
fn irq_shows_an_address_to_the_checks_once() {
    let mut c = irq_machine(&[0xea, 0x00], &[0x40]);
    let mut seen = 0;
    let mut check = |c: &mut Cpu<Line>| {
        c.bus.0 &= c.core.pc != 0x9000;
        seen += u32::from(c.core.pc == 0x0a05);
        false
    };
    let options = RunOptions {
        limit: 10,
        pause_when: Some(&mut check),
        ..Default::default()
    };
    assert_eq!(c.run_from_memory(0xffff, options).stop, Stop::Brk);
    assert_eq!((seen, c.core.pc), (1, 0x0a07));
}

#[test]
fn an_unacknowledged_irq_still_reaches_the_limit() {
    assert_eq!(go(&mut irq_machine(&[0xea], &[0x40]), 100), Stop::Limit);
}

#[test]
fn halted_stops_only_when_asked() {
    struct Halts;
    impl Bus for Halts {
        fn store(cpu: &mut Cpu<Self>, addr: u16, value: u8) {
            if addr == 0x0896 {
                cpu.core.halted = true;
            } else {
                cpu.core.memory[usize::from(addr)] = value;
            }
        }
    }
    for halts in [true, false] {
        let mut c = Cpu::with_bus(Halts);
        // STA $0896, LDA #7, RTS
        c.core.memory[0x0a00..0x0a06].copy_from_slice(&[0x8d, 0x96, 0x08, 0xa9, 0x07, 0x60]);
        c.core.pc = 0x0b00;
        let options = || RunOptions {
            halts,
            ..Default::default()
        };
        let mut got = c.call_from_memory(0x0a00, options());
        if halts {
            assert_eq!(
                (got.stop, c.core.pc, c.core.halted),
                (Stop::Halt, 0x0a03, false)
            );
            got = c.run_from_memory(0x0b00, options());
        }
        assert_eq!((got.stop, c.core.a, c.core.halted), (Stop::Rts, 7, false));
    }
}
