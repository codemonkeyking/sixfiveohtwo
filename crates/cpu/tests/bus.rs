//! What a device behind the bus sees, and what it may do to the processor.

use go65_cpu::{Bus, Core, Cpu, Flat, RunOptions, Stop};

/// Does to the processor all that the devices of the machine do.
#[derive(Default)]
struct Device {
    seen: Vec<(char, u16, u8, u64, u16)>,
    irq_from: Option<u64>,
}

const SKIP: u16 = 0xd100; // a store counts 1,000 cycles
const HALT: u16 = 0xd101; // a store sets `halted`
const FILL: u16 = 0xd102; // a store fills $3000-$30FF
const STATUS: u16 = 0xd103; // a load gives $5A

impl Bus for Device {
    fn load(&mut self, core: &mut Core, addr: u16) -> u8 {
        let value = match addr {
            STATUS => 0x5a,
            _ => Flat.load(core, addr),
        };
        self.seen.push(('r', addr, value, core.cycles, core.pc));
        value
    }

    fn store(cpu: &mut Cpu<Self>, addr: u16, value: u8) {
        let Cpu { core, bus } = cpu;
        bus.seen.push(('w', addr, value, core.cycles, core.pc));
        match addr {
            SKIP => core.cycles += 1000,
            HALT => core.halted = true,
            FILL => core.memory[0x3000..0x3100].fill(value),
            _ => core.memory[usize::from(addr)] = value,
        }
    }

    fn irq(&mut self, core: &mut Core) -> bool {
        self.irq_from.is_some_and(|from| core.cycles >= from)
    }
}

fn machine(program: &[u8]) -> Cpu<Device> {
    let mut c = Cpu::with_bus(Device::default());
    c.core.memory[0x0800..0x0800 + program.len()].copy_from_slice(program);
    c.core.pc = 0x0800;
    c
}

fn run(c: &mut Cpu<Device>, slice: u64) -> Stop {
    let options = RunOptions {
        slice,
        halts: true,
        ..Default::default()
    };
    c.run_from_memory(0xffff, options).stop
}

#[test]
fn reset_state() {
    let c = Cpu::new();
    assert_eq!((c.core.a, c.core.x, c.core.y, c.core.s), (0, 0, 0, 0xff));
    assert_eq!((c.core.pc, c.core.cycles), (0, 0));
    assert!(!c.core.i && !c.core.d && !c.core.hardware_brk && !c.core.halted);
    assert!(c.core.memory.iter().all(|&b| b == 0));
    assert_eq!(Cpu::default().core, Core::default());
}

#[test]
fn plain_memory_loads_and_stores() {
    let mut c = Cpu::new();
    c.store(0xffff, 0x12);
    assert_eq!((c.load(0xffff), c.core.memory[0xffff]), (0x12, 0x12));
}

#[test]
fn a_device_is_wired_to_loads_and_stores() {
    let mut c = machine(&[]);
    c.store(0x2000, 0x12);
    assert_eq!(c.load(0x2000), 0x12);
    assert_eq!(c.load(STATUS), 0x5a);
    assert_eq!(c.core.memory[usize::from(STATUS)], 0);
}

#[test]
fn a_store_may_change_cycles_and_memory() {
    let mut c = machine(&[0xa9, 0x42, 0x8d, 0x00, 0xd1, 0x8d, 0x02, 0xd1]);
    assert_eq!(run(&mut c, 3), Stop::Slice);
    assert_eq!(c.core.cycles, 2 + 1000 + 4 + 4);
    assert_eq!((c.core.memory[0x3000], c.core.memory[0x30ff]), (0x42, 0x42));
    assert_eq!((c.core.memory[0x2fff], c.core.memory[0x3100]), (0, 0));
}

#[test]
fn a_store_may_halt() {
    let mut c = machine(&[0x8d, 0x01, 0xd1, 0xea]);
    assert_eq!(run(&mut c, 10), Stop::Halt);
    assert!(!c.core.halted);
    assert_eq!(c.core.pc, 0x0803);
}

#[test]
fn a_device_holds_irq_from_a_cycle() {
    let mut c = machine(&[0xea, 0xea, 0xea, 0xea]);
    c.core.memory[0xfffe..].copy_from_slice(&[0x00, 0x90]);
    c.bus.irq_from = Some(4);
    let options = RunOptions {
        limit: 3, // the interrupt counts as one
        ..Default::default()
    };
    assert_eq!(c.run_from_memory(0xffff, options).stop, Stop::Limit);
    assert_eq!((c.core.pc, c.core.cycles), (0x9000, 4 + 7));
    assert_eq!(c.core.memory[0x01fe], 0x02);
}

#[test]
fn accesses_come_in_order_with_the_cycles_so_far() {
    let mut c = machine(&[0xee, 0x00, 0x20]); // INC $2000
    c.core.cycles = 10;
    run(&mut c, 1);
    assert_eq!(
        c.bus.seen,
        [
            ('r', 0x0800, 0xee, 10, 0x0800),
            ('r', 0x0801, 0x00, 10, 0x0800),
            ('r', 0x0802, 0x20, 10, 0x0800),
            ('r', 0x2000, 0x00, 10, 0x0800),
            ('w', 0x2000, 0x01, 10, 0x0800),
        ]
    );
}

#[test]
fn a_page_cross_is_counted_before_the_load() {
    let mut c = machine(&[0xbd, 0xff, 0x20]); // LDA $20FF,X
    c.core.x = 1;
    run(&mut c, 1);
    assert_eq!(c.bus.seen.last(), Some(&('r', 0x2100, 0, 1, 0x0800)));
}

#[test]
fn sta_and_pha_store_once_and_lda_never() {
    let mut c = machine(&[]);
    c.core.a = 0x41;
    c.execute_bytes(&[0x8d, 0x00, 0x04, 0x48, 0xad, 0x00, 0x04])
        .unwrap();
    let writes: Vec<_> = c
        .bus
        .seen
        .iter()
        .filter(|s| s.0 == 'w')
        .map(|s| (s.1, s.2))
        .collect();
    assert_eq!(writes, [(0x0400, 0x41), (0x01ff, 0x41)]);
}

#[test]
fn pull_reads_through_the_bus() {
    struct Aux;
    impl Bus for Aux {
        fn load(&mut self, core: &mut Core, addr: u16) -> u8 {
            if addr == 0x0100 {
                0x77
            } else {
                Flat.load(core, addr)
            }
        }
    }
    let mut c = Cpu::with_bus(Aux);
    c.execute_bytes(&[0x68]).unwrap(); // PLA
    assert_eq!((c.core.a, c.core.s), (0x77, 0x00));
}

#[test]
fn a_store_can_run_a_routine() {
    const CALL: u16 = 0xd100;
    struct Caller;
    impl Bus for Caller {
        fn store(cpu: &mut Cpu<Self>, addr: u16, value: u8) {
            if addr != CALL {
                cpu.core.memory[usize::from(addr)] = value;
                return;
            }
            let (a, pc) = (cpu.core.a, cpu.core.pc);
            cpu.core.a = value;
            let stop = cpu.call_from_memory(0x0b00, RunOptions::default()).stop;
            assert_eq!((stop, pc), (Stop::Rts, 0x0a02));
            cpu.core.a = a;
        }
    }
    let mut c = Cpu::with_bus(Caller);
    // LDA #5, STA CALL, RTS; the routine: ASL, STA $20, RTS
    c.core.memory[0x0a00..0x0a06].copy_from_slice(&[0xa9, 5, 0x8d, 0x00, 0xd1, 0x60]);
    c.core.memory[0x0b00..0x0b04].copy_from_slice(&[0x0a, 0x85, 0x20, 0x60]);
    let got = c.call_from_memory(0x0a00, RunOptions::default());
    assert_eq!(
        (got.stop, c.core.a, c.core.memory[0x20]),
        (Stop::Rts, 5, 10)
    );
    assert_eq!(c.core.cycles, 2 + (2 + 3 + 6) + 4 + 6);
}
