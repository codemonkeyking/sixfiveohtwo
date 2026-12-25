mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use common::*;
use go65_computer::bank::is_device;
use go65_computer::rtc::*;
use go65_computer::stdio::*;
use go65_computer::timer::*;
use go65_computer::{Computer, KEY_LATCH, RDKEY};
use go65_cpu::Bus;

/// Sets the period and control byte at the current cycle.
fn start_timer(m: &mut Computer, period: usize, ctl: u8) {
    store_word(m, TMR_PER, period);
    m.store(TMR_CTL, ctl);
}

fn count(m: &mut Computer) -> u16 {
    let low = m.load(TMR_CNT);
    u16::from_le_bytes([low, m.load(TMR_CNT_H)])
}

fn irq(m: &mut Computer) -> bool {
    m.cpu.bus.irq(&mut m.cpu.core)
}

#[test]
fn ticks_fall_at_exact_multiples() {
    let mut m = machine();
    m.cpu.core.cycles = 1000;
    start_timer(&mut m, 100, 1);
    for (at, ticks) in [(1099, 0), (1100, 1), (1299, 2), (7000, 60)] {
        m.cpu.core.cycles = at;
        assert_eq!(count(&mut m), ticks, "at {at}");
    }
    m.cpu.core.cycles = 0;
    start_timer(&mut m, 0, 1); // 65536
    m.cpu.core.cycles = 65535;
    assert_eq!(count(&mut m), 0);
    m.cpu.core.cycles = 65536;
    assert_eq!(count(&mut m), 1);
}

#[test]
fn a_new_period_waits_for_a_start_which_clears() {
    let mut m = machine();
    start_timer(&mut m, 100, 1);
    m.store(TMR_PER, 10);
    m.cpu.core.cycles = 100;
    assert_eq!((count(&mut m), m.load(TMR_PER)), (1, 10));
    m.store(TMR_CTL, 1);
    assert_eq!((count(&mut m), m.load(TMR_STAT)), (0, 0));
    m.cpu.core.cycles = 130;
    assert_eq!(count(&mut m), 3);
}

#[test]
fn a_stop_keeps_the_count() {
    let mut m = machine();
    start_timer(&mut m, 100, 3);
    assert_eq!(m.load(TMR_CTL), 3);
    m.cpu.core.cycles = 250;
    m.store(TMR_CTL, 0xfc);
    m.cpu.core.cycles = 900;
    assert_eq!((count(&mut m), m.load(TMR_CTL)), (2, 0));
}

#[test]
fn the_bytes_of_the_count_agree() {
    let mut m = machine();
    start_timer(&mut m, 10, 1);
    m.cpu.core.cycles = 0xff * 10;
    let low = m.load(TMR_CNT);
    m.cpu.core.cycles += 10;
    assert_eq!((low, m.load(TMR_CNT_H)), (0xff, 0));
}

#[test]
fn a_tick_is_acknowledged_by_a_store() {
    let mut m = machine();
    start_timer(&mut m, 100, 1);
    m.cpu.core.cycles = 250;
    assert_eq!((m.load(TMR_STAT), m.load(TMR_STAT)), (0x80, 0x80));
    m.store(TMR_STAT, 0);
    assert_eq!(m.load(TMR_STAT), 0);
    m.cpu.core.cycles = 300;
    assert_eq!(m.load(TMR_STAT), 0x80);
}

#[test]
fn cycles_before_the_start_count_nothing() {
    let mut m = machine();
    m.cpu.core.cycles = 1000;
    start_timer(&mut m, 100, 1);
    m.cpu.core.cycles = 10; // the monitor restores the operator's cycle count
    assert_eq!((count(&mut m), m.load(TMR_STAT)), (0, 0));
}

#[test]
fn the_timer_slot() {
    let mut m = machine();
    store_word(&mut m, TMR_VEC, 0x1234);
    assert_eq!((m.load(TMR_VEC), m.load(TMR_VEC_H)), (0x34, 0x12));
    for addr in [0x0897, 0x089a, 0x089f] {
        m.store(addr, 0xff);
        assert_eq!(m.load(addr), 0);
    }
    assert_eq!((m.load(TMR_CTL), m.load(TMR_HALT)), (0, 0));
}

#[test]
fn the_irq_line() {
    let mut m = machine();
    start_timer(&mut m, 100, 1);
    m.cpu.core.cycles = 100;
    assert!(!irq(&mut m)); // not asked for
    start_timer(&mut m, 100, 3);
    assert!(!irq(&mut m));
    m.cpu.core.cycles = 200;
    assert!(irq(&mut m));
    m.store(TMR_STAT, 0);
    assert!(!irq(&mut m));
    m.cpu.core.cycles = 300;
    assert!(irq(&mut m));
    m.store(TMR_CTL, 2);
    assert!(!irq(&mut m)); // a stopped timer
}

#[test]
fn a_halt_skips_to_the_next_tick() {
    let mut m = machine();
    m.cpu.core.cycles = 1000;
    start_timer(&mut m, 17050, 1);
    m.cpu.core.cycles = 1500;
    m.store(TMR_HALT, 0);
    assert_eq!((m.cpu.core.cycles, m.cpu.core.halted), (18050, true));
    assert_eq!(m.load(TMR_STAT), 0x80);
    // A tick that waits returns at once and still tells the host.
    (m.cpu.core.halted, m.cpu.core.cycles) = (false, 18100);
    m.store(TMR_HALT, 0);
    assert_eq!((m.cpu.core.cycles, m.cpu.core.halted), (18100, true));
    m.store(TMR_CTL, 0);
    m.store(TMR_HALT, 0);
    assert_eq!(m.cpu.core.cycles, 18100);
}

#[test]
fn a_reset_clears_the_timer() {
    let mut m = machine();
    m.store(TMR_VEC, 1);
    start_timer(&mut m, 100, 3);
    m.cpu.core.cycles = 500;
    m.cpu.bus.reset_timer();
    assert!((TMR_CTL..=TMR_LAST).all(|addr| m.load(addr) == 0));
    assert!(!irq(&mut m));
}

/// Starts a 200-cycle timer with an IRQ, then halts until three ticks pass.
const THREE_TICKS: &str = "
  LDA #200
  STA TMRPER
  LDA #0
  STA TMRPERH
  STA $80
  LDA #$03
  STA TMRCTL
  CLI
  LDX #$5A
  LDY #$A5
wait:
  STA TMRHALT
  LDA TMRCNT
  CMP #3
  BCC wait
  SEI
  LDA #$42
  SEC
";

#[test]
fn the_rom_runs_the_program_s_handler() {
    let m = run_timed(&format!(
        "
  LDA #<tick
  STA TMRVEC
  LDA #>tick
  STA TMRVECH
{THREE_TICKS}
  BRK
tick:
  INC $80
  STA TMRSTAT
  RTI
"
    ));
    let c = &m.cpu.core;
    assert_eq!((c.memory[0x80], c.x, c.y, c.s), (3, 0x5a, 0xa5, 0xff));
}

#[test]
fn the_rom_ignores_an_irq_without_a_handler() {
    let m = run_timed(
        "
  LDA #100
  STA TMRPER
  LDA #0
  STA TMRPERH
  LDA #$03
  STA TMRCTL
  LDA #$42
  LDX #$5A
  LDY #$A5
  SEC
  CLI
  NOP
  LDY TMRCNT
spin:
  CPY TMRCNT
  BEQ spin
  LDY #$A5
  BRK
",
    );
    let c = &m.cpu.core;
    assert_eq!((c.a, c.x, c.y, c.s, c.i), (0x42, 0x5a, 0xa5, 0xff, false));
    assert_eq!(peek_word(&m, 0xfffe), 0xefa0);
}

const DAY: LocalTime = LocalTime {
    year: 2026,
    month: 12,
    day: 31,
    hour: 23,
    minute: 59,
    second: 58,
};

fn read_clock(m: &mut Computer) -> [u8; 7] {
    [0, 1, 2, 3, 4, 5, 6].map(|i| m.load(RTC_YEAR_L + i))
}

#[test]
fn the_clock_is_captured_by_a_store() {
    let mut m = machine();
    let now = Rc::new(Cell::new(DAY));
    let source = Rc::clone(&now);
    m.cpu.bus.set_now(move || source.get());
    assert_eq!(read_clock(&mut m), [0; 7]);
    m.store(RTC_SNAP, 1);
    let later = LocalTime {
        year: 2027,
        month: 1,
        ..DAY
    };
    now.set(later);
    m.store(RTC_HOUR, 0x17); // read-only
    assert_eq!(read_clock(&mut m), [0xea, 0x07, 12, 31, 23, 59, 58]);
    assert_eq!(m.load(RTC_SNAP), 0);
    m.store(RTC_SNAP, 1);
    assert_eq!(read_clock(&mut m)[..3], [0xeb, 0x07, 1]);
}

#[test]
fn the_clock_is_the_host_s_by_default() {
    let mut m = machine();
    let before = LocalTime::now();
    m.store(RTC_SNAP, 0);
    let got = read_clock(&mut m);
    let after = LocalTime::now();
    let bytes = |t: LocalTime| {
        let [low, high] = t.year.to_le_bytes();
        [low, high, t.month, t.day, t.hour, t.minute, t.second]
    };
    let order = |b: [u8; 7]| [b[1], b[0], b[2], b[3], b[4], b[5], b[6]];
    assert!(order(bytes(before)) <= order(got) && order(got) <= order(bytes(after)));
    assert!(before.year >= 2026 && (1..=12).contains(&before.month));
    assert!(is_device(RTC_SEC));
}

/// Redirected standard I/O that keeps what it gets.
#[derive(Clone, Default)]
struct FakeStd(Rc<RefCell<FakeState>>);

#[derive(Default)]
struct FakeState {
    output: bool,
    input: bool,
    put: Vec<u8>,
    feed: Vec<u8>,
}

impl StdIo for FakeStd {
    fn redirects(&self) -> (bool, bool) {
        let s = self.0.borrow();
        (s.output, s.input)
    }

    fn put(&mut self, b: u8) {
        self.0.borrow_mut().put.push(b);
    }

    fn get(&mut self) -> u8 {
        self.0.borrow_mut().feed.pop().unwrap_or(0x04)
    }
}

fn redirected(output: bool, input: bool, feed: &[u8]) -> (Computer, FakeStd) {
    let fake = FakeStd::default();
    {
        let mut s = fake.0.borrow_mut();
        (s.output, s.input) = (output, input);
        s.feed = feed.iter().rev().copied().collect();
    }
    let mut m = machine();
    m.cpu.bus.set_std_io(Some(Box::new(fake.clone())));
    (m, fake)
}

#[test]
fn an_unwired_port_reads_zero() {
    let mut m = machine();
    m.store(STD_STAT, STD_HOLD);
    m.store(STD_PUT, b'x');
    m.cpu.bus.set_hold(true);
    assert_eq!([STD_STAT, STD_PUT, STD_GET].map(|a| m.load(a)), [0; 3]);
    assert_eq!((m.cpu.bus.std_status(), peek(&m, 0x08a1)), (0, 0));
}

#[test]
fn port_status_and_hold() {
    let (mut m, fake) = redirected(true, true, b"");
    assert_eq!(m.load(STD_STAT), STD_OUT | STD_IN);
    m.store(STD_STAT, 0xff);
    assert_eq!(m.load(STD_STAT), STD_HOLD);
    m.cpu.bus.set_hold(false);
    fake.0.borrow_mut().output = false;
    assert_eq!((m.load(STD_STAT), m.cpu.bus.std_status()), (STD_IN, STD_IN));
    m.cpu.bus.set_std_io(None);
    assert_eq!(m.load(STD_STAT), 0);
}

#[test]
fn port_put_and_get() {
    let (mut m, fake) = redirected(true, true, b"a");
    m.store(STD_PUT, b'h');
    m.store(STD_GET, b'z');
    assert_eq!(fake.0.borrow().put, b"h");
    assert_eq!(
        [STD_GET, STD_GET, STD_PUT].map(|a| m.load(a)),
        [b'a', 0x04, 0]
    );
}

const CHROUT: u16 = 0xffd2;
const COUT: u16 = 0xfded;

#[test]
fn kernal_output_goes_to_the_port() {
    let (mut m, fake) = redirected(true, false, b"");
    let before = banks(&m);
    call(&mut m, CHROUT, b'h', 0, 0);
    for b in [b'i', 0x0d, 0x08] {
        call(&mut m, COUT, b, 0, 0);
    }
    assert_eq!(fake.0.borrow().put, b"hi\r\x08");
    assert_eq!((m.cpu.core.a, peek_word(&m, 0x24)), (0x08, 0));
    assert!(banks(&m) == before);
    // Hold reaches the screen.
    m.store(STD_STAT, STD_HOLD);
    call(&mut m, COUT, b'x', 0, 0);
    assert_eq!((fake.0.borrow().put.len(), glyph_at(&m, 0, 0)), (4, b'x'));
}

#[test]
fn kernal_input_comes_from_the_port() {
    let (mut m, _) = redirected(false, true, b"a");
    m.cpu.core.memory[KEY_LATCH] = 0x80 | b'k';
    call(&mut m, RDKEY, 0, 1, 0);
    assert_eq!((m.cpu.core.a, m.cpu.core.x), (b'a', 0));
    call(&mut m, RDKEY, 0, 0, 0);
    assert_eq!(m.cpu.core.a, 0x04);
    assert_eq!(m.cpu.core.memory[KEY_LATCH], 0x80 | b'k');
    m.store(STD_STAT, STD_HOLD);
    call(&mut m, RDKEY, 0, 0, 0);
    assert_eq!(m.cpu.core.a, b'k');
}
