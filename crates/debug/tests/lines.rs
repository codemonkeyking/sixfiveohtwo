//! Stops, steps and calls, without a session (ADR 0191).
mod common;

use common::*;
use six_debug::Go;

const ADDS: &str = "/* adds */
int add(int a, int b)
{
    int sum = a + b;

    return sum;
}

int main(void)
{
    int i;
    int n = 0;

    for (i = 0; i < 3; ++i) {
        /* a comment */
        n = add(n, i);
    }
    return n;
}
";

#[test]
fn it_stops_at_a_line_and_says_which() {
    let mut run = Run::c(ADDS);
    let stop = run.debug.stop_at(run.main(), 16).unwrap();
    assert_eq!(stop.line, 16);
    for _ in 0..3 {
        assert_eq!(run.go(Go::On), "main:16");
    }
    assert_eq!(run.go(Go::On), "end");
    // Another run stops again.
    run.restart();
    assert_eq!(run.go(Go::On), "main:16");
}

#[test]
fn a_line_without_code_gives_the_next() {
    let mut run = Run::c(ADDS);
    let file = run.main();
    let lines = [1, 5, 13, 15].map(|n| run.debug.stop_at(file, n).unwrap().line);
    assert_eq!(lines, [4, 6, 14, 16]);
    let none = run.debug.stop_at(file, 20).unwrap_err();
    assert!(none.contains("20"), "{none}");
}

#[test]
fn it_stops_in_a_function() {
    let mut run = Run::c(ADDS);
    assert_eq!(run.debug.stop_in("add").unwrap().line, 4);
    assert_eq!(run.go(Go::On), "add:4 main:16");
    let none = run.debug.stop_in("sub").unwrap_err();
    assert!(none.contains("sub"), "{none}");
    let id = run.debug.stops()[0].id;
    assert!(run.debug.delete(id) && !run.debug.delete(id));
    assert_eq!(run.go(Go::On), "end");
}

#[test]
fn steps_go_into_calls_and_next_over_them() {
    let mut run = Run::c(ADDS);
    run.debug.stop_in("main").unwrap();
    assert_eq!(run.go(Go::On), "main:12");
    let steps = ["main:14", "main:16", "add:4 main:16", "add:6 main:16"];
    for want in steps {
        assert_eq!(run.go(Go::Step), want);
    }
    assert_eq!(run.go(Go::Step), "add:7 main:16");
    assert_eq!(run.go(Go::Step), "main:14");
    assert_eq!(run.go(Go::Next), "main:16");
    assert_eq!(run.go(Go::Next), "main:14");
    run.debug.stop_in("add").unwrap();
    assert_eq!(run.go(Go::Next), "main:16");
    assert_eq!(run.go(Go::Next), "add:4 main:16");
    assert_eq!(run.go(Go::Out), "main:16");
    assert_eq!(run.go(Go::Next), "main:14");
}

#[test]
fn next_stays_in_its_own_call() {
    let source = "int down(int n)
{
    if (n > 0)
        down(n - 1);
    return n;
}
int main(void)
{
    down(3);
    return 0;
}
";
    let mut run = Run::c(source);
    run.debug.stop_in("down").unwrap();
    assert_eq!(run.go(Go::On), "down:3 main:9");
    assert_eq!(run.go(Go::On), "down:3 down:4 main:9");
    let id = run.debug.stops()[0].id;
    run.debug.delete(id);
    assert_eq!(run.go(Go::Next), "down:4 down:4 main:9");
    assert_eq!(run.go(Go::Next), "down:5 down:4 main:9");
}

/// A loop on one line stops each time round, and the library never.
#[test]
fn one_line_loops_and_the_library() {
    let source = "#include <string.h>
int main(void)
{
    char s[9];
    int i = 0;
    while (i < 3) ++i;
    strcpy(s, \"abc\");
    return strlen(s);
}
";
    let mut run = Run::c(source);
    run.debug.stop_at(run.main(), 6).unwrap();
    assert_eq!(run.go(Go::On), "main:6");
    for _ in 0..3 {
        assert_eq!(run.go(Go::Step), "main:6"); // the test, the last time too
    }
    assert_eq!(run.go(Go::Step), "main:7");
    assert_eq!(run.go(Go::Step), "main:8");
}

#[test]
fn calls_through_pointers_and_from_interrupts() {
    let source = "#include <irq.h>
static unsigned char ticks;
static void tick(void)
{
    ++ticks;
}
static int twice(int n)
{
    return n + n;
}
int main(void)
{
    int (*f)(int) = twice;
    int i = f(4);

    irq_every(5000, tick);
    while (ticks < 3) {
        ++i;
    }
    irq_stop();
    return i;
}
";
    let mut run = Run::c(source);
    run.debug.stop_at(run.main(), 9).unwrap();
    assert_eq!(run.go(Go::On), "twice:9 main:14");
    run.debug.stop_in("tick").unwrap();
    let got = run.go(Go::On);
    assert!(got.starts_with("tick:5 main:1"), "{got}");
    assert_eq!(run.go(Go::Next), "tick:6 ".to_owned() + &got[7..]);
    let ids: Vec<_> = run.debug.stops().iter().map(|stop| stop.id).collect();
    for id in ids {
        run.debug.delete(id);
    }
    run.debug.stop_at(run.main(), 21).unwrap();
    assert_eq!(run.go(Go::On), "main:21");
}

#[test]
fn exit_ends_a_program_anywhere() {
    let source = "#include <stdlib.h>
void leave(void)
{
    exit(3);
}
int main(void)
{
    leave();
    return 0;
}
";
    let mut run = Run::c(source);
    run.debug.stop_in("leave").unwrap();
    assert_eq!(run.go(Go::On), "leave:4 main:8");
    assert_eq!(run.go(Go::Next), "end");
    run.restart();
    assert_eq!(run.go(Go::On), "leave:4 main:8");
}

#[test]
fn assembly_has_lines_and_calls_too() {
    let source = "* = $0A00
main:
  LDX #2
again: JSR sub
  DEX
  BNE again
  RTS
sub:
  INY
  RTS
";
    let mut run = Run::asm(source);
    run.debug.stop_at(run.main(), 9).unwrap();
    assert_eq!(run.go(Go::Entry), "main:3");
    assert_eq!(run.go(Go::Step), "main:4");
    assert_eq!(run.go(Go::Step), "sub:9 main:4");
    assert_eq!(run.go(Go::Out), "main:5");
    assert_eq!(run.go(Go::Next), "main:6");
    assert_eq!(run.go(Go::Next), "main:4");
    assert_eq!(run.go(Go::On), "sub:9 main:4");
    assert_eq!(run.go(Go::On), "end");
    assert_eq!(run.debug.stop_in("sub").unwrap().line, 9);
}

/// Two functions at the same address, of which the number at MCOVCUR says which
/// is there.
#[test]
fn segments_share_addresses() {
    let source = "* = $0A00
  JMP F_main
MCOVCUR:
.byte 1
;@1 p.c
F_main:
  INC $C2
;@2 p.c
  JSR $7800
;@3 p.c
  INC MCOVCUR
;@4 p.c
  JSR $7800
;@5 p.c
  NOP
E_main:
  RTS
.overlay 1
;@7 p.c
F_one:
  INC $C2
;@8 p.c
  NOP
E_one:
  DEC $C2
  RTS
.overlay 2
;@11 p.c
F_two:
  INC $C2
;@12 p.c
  NOP
E_two:
  DEC $C2
  RTS
;@0
.overlay
";
    let mut run = Run::made(source);
    run.debug.stop_in("two").unwrap();
    assert_eq!(run.go(Go::On), "two:12 main:4");
}
