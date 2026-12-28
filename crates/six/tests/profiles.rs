//! Cycles for each routine, and pictures at chosen ticks.
mod common;

use common::*;
use six_testroot::{Root, install_compiler};

/// `work` takes 2 + 10 * 5 - 1 + 6 cycles, and `twice` calls it two times.
const CALLS: &str = "* = $A000
start:
  JSR twice
  JSR work
  RTS
twice:
  JSR work
  JMP work
work:
  LDX #10
work_loop:
  DEX
  BNE work_loop
  RTS
unused:
  JSR unused
";

/// The numbers of the row of a routine: cycles, percent, with calls, calls.
fn row(out: &str, name: &str) -> Vec<String> {
    let mut rows = out
        .lines()
        .filter(|line| line.ends_with(&format!(" {name}")));
    let row = rows.next().unwrap_or_else(|| panic!("no {name} in {out}"));
    assert_eq!(rows.next(), None);
    let words = row.split_whitespace().map(str::to_owned);
    let mut words: Vec<_> = words.collect();
    words.pop();
    words
}

#[test]
fn a_profile_counts_the_cycles_of_each_routine() {
    let root = program(CALLS);
    let world = World::default();
    let path = at(&root, "p.asm");
    world.run(&["-headless", "-profile", &path, &path]).unwrap();
    let out = world.output();
    // Three times 57, of 198 with 6 + 3 of twice and 6 + 6 + 6 of start.
    assert_eq!(row(&out, "work"), ["171", "86.4%", "171", "3"]);
    assert_eq!(row(&out, "twice"), ["9", "4.5%", "123", "1"]);
    assert_eq!(row(&out, "start"), ["18", "9.1%", "198", "1"]);
    assert_eq!(row(&out, "total"), ["198"]);
    assert!(
        !out.contains("unused") && !out.contains("work_loop"),
        "{out}"
    );
}

#[test]
fn a_profile_counts_recursion_once_and_the_rom_apart() {
    let source = "* = $A000\nstart:\n  LDX #3\n  JSR down\n  LDA #65\n  JSR $FFD2\n  RTS\ndown:\n  DEX\n  BEQ up\n  JSR down\nup:\n  RTS\n";
    let root = program(source);
    let world = World::default();
    let path = at(&root, "p.asm");
    world.run(&["-headless", "-profile", &path, &path]).unwrap();
    let out = world.output();
    // 2 + 2 + 6 + 6 twice, then 2 + 3 + 6.
    assert_eq!(row(&out, "down")[..1], ["43"]);
    assert_eq!(row(&out, "down")[2..], ["43", "3"]);
    assert_eq!(row(&out, "(ROM)").len(), 2);
}

#[test]
fn a_profile_ends_with_a_bounded_run() {
    let root = program("* = $A000\nstart:\n  JSR spin\nspin:\n  JMP spin\n");
    let world = World::default();
    let path = at(&root, "p.asm");
    let args = ["-headless", "-cycles", "50000", "-profile", &path, &path];
    let cycles = world.run(&args).unwrap().cpu.core.cycles;
    let spin = row(&world.output(), "spin");
    assert_eq!(spin[0], (cycles - 6).to_string());
    assert_eq!(spin[3], "1");
}

#[test]
fn a_profile_of_a_program_of_the_shell() {
    let root = Root::with_shell(&[
        ("bin/p.asm", CALLS.replace("$A000", "$0A00")),
        ("bin/q.asm", "* = $0A00\n  LDX #1\n  RTS\n".into()),
    ]);
    let world = World::typing("q\np\nq\np\n");
    let path = at(&root, "bin/p.asm");
    let dir = text(root.path());
    world
        .run(&["-headless", "-root", dir, "-profile", &path])
        .unwrap();
    let out = world.output();
    assert_eq!(row(&out, "work"), ["342", "86.4%", "342", "6"]);
    assert_eq!(row(&out, "total"), ["396"]);
}

#[test]
fn a_profile_of_a_c_program() {
    let source = "int twice(int n) { return n + n; }\nint main() { int i; for (i = 0; i < 9; i++) twice(i); return 0; }\n";
    let root = Root::with_shell(&[("p.c", source)]);
    install_compiler(&root);
    let mut world = World::typing("./p.c\n");
    world.env.push(("SIX_CACHE", root.join("cache").into()));
    let (dir, path) = (text(root.path()), at(&root, "p.c"));
    world
        .run(&["-headless", "-root", dir, "-profile", &path])
        .unwrap();
    let out = world.output();
    assert_eq!(row(&out, "twice")[3], "9");
    assert_eq!(row(&out, "main")[3], "1");
}

#[test]
fn a_profile_needs_a_source_that_can_be_read() {
    let root = program("* = $A000\nRTS\n");
    let (path, none) = (at(&root, "p.asm"), at(&root, "none.asm"));
    let err = World::default().run(&["-headless", "-profile", &none, &path]);
    let err = err.err().unwrap();
    assert!(
        err.starts_with("-profile: ") && err.contains("none.asm"),
        "{err}"
    );
    let err = World::default().run(&["-headless", "-profile", "p.c", &path]);
    assert_eq!(err.err().unwrap(), "-profile: a C program needs -root: p.c");
}

/// Prints a letter for each tick.
const LETTERS: &str = "* = $A000
  LDA #$17
  STA $26
  LDX #65
next:
  TXA
  JSR $FFD2
  LDA #1
  JSR $FCA8
  INX
  JMP next
";

#[test]
fn pictures_at_ticks() {
    let root = program(LETTERS);
    let shot = at(&root, "s.png");
    let args = ["-headless", "-cycles", "400000", "-screenshot", &shot];
    let more = ["-ticks", "12,3", &at(&root, "p.asm")];
    let world = World::default();
    world.run(&[&args[..], &more].concat()).unwrap();
    assert!(!world.slept.get());
    let read = |name: &str| std::fs::read(root.join(name)).unwrap();
    let pictures = ["s-3.png", "s-12.png", "s.png"].map(read);
    assert!(pictures[0] != pictures[1] && pictures[1] != pictures[2]);
}

#[test]
fn pictures_at_ticks_of_a_session() {
    let root = Root::with_shell(&[("a.txt", "hi\n")]);
    let shot = at(&root, "s.png");
    let args = ["-headless", "-root", text(root.path()), "-nobeep"];
    let more = ["-screenshot", &shot, "-ticks", "1"];
    let all = [&args[..], &more].concat();
    World::typing("cat a.txt\ncat a.txt\n").run(&all).unwrap();
    let read = |name: &str| std::fs::read(root.join(name)).unwrap();
    assert!(read("s-1.png") != read("s.png"));
}

#[test]
fn a_run_that_ends_before_its_ticks_says_so() {
    let root = program(PRINT_A);
    let shot = at(&root, "s.png");
    let args = ["-headless", "-screenshot", &shot, "-ticks", "500"];
    let err = World::default().run(&[&args[..], &[&at(&root, "p.asm")]].concat());
    assert_eq!(err.err().unwrap(), "-ticks: the run ended before tick 500");
    assert!(root.join("s.png").exists());
}

#[test]
fn ticks_are_numbers_and_need_a_screenshot() {
    let err = parse(&["-ticks", "5", "a.asm"]).unwrap_err();
    assert_eq!(err, "-ticks needs -screenshot");
    for bad in ["x", "0", "5,", "-3"] {
        let err = parse(&["-screenshot", "a.png", "-ticks", bad, "a.asm"]).unwrap_err();
        let want = format!("-ticks must be numbers from 1 with commas between, got {bad:?}");
        assert_eq!(err, want);
    }
}
