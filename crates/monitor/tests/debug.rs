//! Breakpoints, steps and names in the monitor (ADR 0187).

mod common;

use common::*;

const ADDS: &str = "* = $0A00
main:
  LDA #1
  JSR add
  STA $10
  RTS
add:
  CLC
  ADC #4
  RTS
";

fn debug(source: &str) -> Session {
    let mut s = os(&[("p.asm", source)]);
    s.enter("mon p.asm");
    s
}

#[track_caller]
fn has(s: &mut Session, line: &str, wants: &[&str]) {
    let got = s.enter(line);
    for want in wants {
        assert!(got.contains(want), "{line}: no {want:?} in {got}");
    }
}

#[track_caller]
fn refused(s: &mut Session, line: &str) {
    has(s, line, &[&format!("invalid command: {line}\n")]);
}

#[test]
fn a_step_shows_the_registers_and_what_comes_next() {
    let mut s = debug(ADDS);
    assert_eq!(
        s.enter("S @main"),
        "S @main\nA=$01 N=0 Z=0 PC=$0A02 CYC=2\nX=$00 Y=$00 S=$FD V=0 D=0 I=0 C=0\nmain+2:\n\
         $0A02: 20 08 0A  JSR $0A08 ; add\n* "
    );
    has(&mut s, "s", &["PC=$0A08", "S=$FB", "\nadd:\n$0A08: 18"]);
    has(&mut s, "S", &["PC=$0A09", "add+1:"]);
    has(&mut s, "S", &["A=$05"]);
    has(&mut s, "S", &["PC=$0A05", "main+5:", "S=$FD"]);
    has(&mut s, "S", &["PC=$0A07"]);
    assert_eq!(s.memory(0x10), 5);
    // The program returns, and there is nothing to go on with.
    let end = s.enter("S");
    assert!(!end.contains("X=$"), "{end}");
    for line in ["S", "N", "G"] {
        refused(&mut s, line);
    }
}

#[test]
fn next_runs_a_call_to_its_return() {
    let mut s = debug(ADDS);
    s.enter("S A00");
    has(&mut s, "N", &["A=$05", "PC=$0A05", "main+5:"]);
    has(&mut s, "N", &["PC=$0A07"]);
    // In a routine that calls itself it is the return of this call.
    let mut s = debug("* = $0A00\n  LDX #3\nf: DEX\n  BEQ out\n  JSR f\n  INY\nout: RTS\n");
    s.enter("BP A05");
    has(&mut s, "G A00", &["break", "PC=$0A05", "X=$02"]);
    s.enter("BP A05");
    has(&mut s, "N", &["PC=$0A08", "X=$00", "Y=$01", "S=$FD"]);
}

#[test]
fn a_breakpoint_stops_each_time_and_g_goes_on() {
    let mut s = debug("* = $0A00\n  LDX #2\nloop: DEX\n  BNE loop\n  RTS\n");
    has(&mut s, "BP @loop", &["$0A02 loop\n"]);
    has(&mut s, "BP a05", &["$0A02 loop\n$0A05 loop+3\n"]);
    has(&mut s, "G A00", &["\nbreak\n", "PC=$0A02", "X=$02"]);
    has(&mut s, "G", &["\nbreak\n", "PC=$0A02", "X=$01"]);
    has(&mut s, "BP A02", &["BP A02\n$0A05 loop+3\n* "]);
    has(&mut s, "G", &["PC=$0A05", "X=$00"]);
    has(&mut s, "BP 0A05", &["BP 0A05\n* "]);
    assert!(!s.enter("G").contains("break"));
    assert_eq!(s.enter("BP"), "BP\n* ");
    // One at the start stops before anything ran.
    s.enter("BP A00");
    has(&mut s, "A00G", &["break", "PC=$0A00"]);
    assert!(!s.enter("G").contains("break"));
}

#[test]
fn there_are_eight_breakpoints() {
    let mut s = monitor();
    for n in 0..8 {
        s.enter(&format!("BP {n}00"));
    }
    has(&mut s, "BP 900", &["8 breakpoints at most"]);
    let list = s.enter("BP");
    assert!(list.contains("$0700") && !list.contains("$0900"), "{list}");
}

#[test]
fn lines_that_only_look_like_these() {
    let mut s = monitor();
    for line in [
        "BP zz", "BP 1 2", "S zz", "S 1 2", "N 1 2", "SX", "BPX", "@main", "D @",
    ] {
        refused(&mut s, line);
    }
    has(&mut s, "B", &["$000B: "]);
    s.enter("A00: BPL A00");
    assert_eq!(s.bytes(0x0a00, 2), [0x10, 0xfe]);
}

/// The monitor uses parts of the zero page, the stack and the line buffer.
#[test]
fn a_program_that_goes_on_finds_its_memory() {
    let program = "* = $0A00
  LDX #0
fill: TXA
  STA $0200,X
  CPX #$20
  BCC skip
  CPX #$24
  BCC keep
  CPX #$27
  BCC skip
keep: STA $00,X
skip: INX
  BNE fill
  PHA
  LDA #$77
  PHA
here: PLA
  CMP #$77
  BNE bad
  PLA
  LDX #0
test: TXA
  CMP $0200,X
  BNE bad
  CPX #$28
  BCC next
  CMP $00,X
  BNE bad
next: INX
  BNE test
  LDA #$AA
  RTS
bad: LDA #$EE
  RTS
";
    let mut s = debug(program);
    s.enter("BP @here");
    has(&mut s, "G @fill", &["break"]);
    for line in ["D @fill.@bad", "0.3FF", "BP", "0: 00"] {
        s.enter(line);
    }
    has(&mut s, "G", &["A=$AA"]);
}

#[test]
fn a_timer_and_the_ram_under_the_rom_wait_with_the_program() {
    let program = "* = $0A00
  LDA #<tick
  STA $0898
  LDA #>tick
  STA $0899
  LDA #$F4
  STA $0892
  LDA #$01
  STA $0893
  LDA #3
  STA $0890
  CLI
  STA $080B
  STA $D123
  STA $0809
here: LDA $D123
  STA $0808
  STA $080A
  LDX COUNT
wait: CPX COUNT
  BEQ wait
  SEI
  RTS
tick: INC COUNT
  STA $0891
  RTI
COUNT = $11
";
    let mut s = debug(program);
    s.enter("BP @here");
    has(&mut s, "G A00", &["break"]);
    let ticks = s.memory(0x11);
    s.enter("D F000.F7FF");
    assert_eq!(s.memory(0x11), ticks);
    s.enter("BP @here");
    let end = s.enter("G");
    assert!(end.contains("A=$03") && !end.contains("break"), "{end}");
    assert_eq!(s.memory(0x11), ticks + 1);
}

#[test]
fn a_program_that_waits_for_a_key_gets_the_next_one() {
    let mut s = debug("* = $0A00\nmain: JSR $FD0C\n  STA $10\n  RTS\n");
    assert!(s.keys("G @main\rk").contains("A=$6B"));
    assert_eq!(s.memory(0x10), 0x6b);
    // Without one it stops there, and goes on when there is.
    has(&mut s, "G @main", &["break", "PC=$FD11"]);
    assert!(s.keys("G\rq").contains("A=$71"));
}

#[test]
fn brk_and_the_limit_stop_and_g_goes_on() {
    let mut s = monitor();
    s.enter("A00: 00 A9 07 60");
    has(&mut s, "G A00", &["BRK stopped execution", "PC=$0A01"]);
    has(&mut s, "G", &["A=$07"]);
    s.enter("A00: 4C 00 0A");
    has(&mut s, "G A00", &["\nbreak\n"]);
    has(&mut s, "G", &["\nbreak\n"]);
    // A new start leaves the old one, with its stack.
    s.enter("A10: 60");
    let end = s.enter("G A10");
    assert!(!end.contains("break"), "{end}");
    assert_eq!(s.h.registers().s, 0xff);
}

#[test]
fn listings_have_names() {
    let mut s = debug(ADDS);
    has(
        &mut s,
        "D @main.@add",
        &[
            "main:\n$0A00: A9 01",
            "JSR $0A08 ; add\n",
            "add:\n$0A08: 18",
        ],
    );
    s.enter("@add: LDA #9");
    s.enter("");
    assert_eq!(s.bytes(0x0a08, 2), [0xa9, 9]);
    has(&mut s, "@add", &["$0A08: A9"]);
    // Constants name addresses outside the program.
    let mut s = debug("KCOUT = $FDED\nTEN = $0A\n* = $0A00\n  JSR KCOUT\n  BNE up\nup: RTS\n");
    has(&mut s, "D A00.A05", &["$FDED ; KCOUT\n", "$0A05 ; up\n"]);
    // Another program has other names, and no breakpoints.
    s.enter("BP A00");
    s.enter("X");
    s.root.write("q.asm", "* = $0A00\n  JSR $FDED\n");
    s.enter("mon q.asm");
    assert!(!s.enter("D A00").contains("KCOUT"));
    assert_eq!(s.enter("BP"), "BP\n* ");
}
