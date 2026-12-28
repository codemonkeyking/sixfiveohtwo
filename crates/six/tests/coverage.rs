//! Which lines of a program ran (ADR 0190).
mod common;

use common::*;
use six_testroot::{Root, install_compiler};

/// Line 13 never runs, the branch of line 5 always goes, and that of line 9
/// goes both ways.
const PROGRAM: &str = "* = $0A00
; a comment
  LDX #2
  LDA #0
  BEQ go
  INX
  INX
go: DEX
  BNE go
  RTS
data:
.byte 1
  NOP
";

/// The table, without what the program shows.
fn table(out: &str) -> Vec<String> {
    let mut lines = out.lines().skip_while(|line| !line.contains("lines  file"));
    lines.next().unwrap_or_else(|| panic!("no table in {out}"));
    lines.map(str::to_owned).collect()
}

#[test]
fn the_lines_of_a_file_that_did_not_run() {
    let root = program(PROGRAM);
    let world = World::default();
    let path = at(&root, "p.asm");
    world
        .run(&["-headless", "-coverage", &path, &path])
        .unwrap();
    let got = table(&world.output());
    assert!(
        got[0].starts_with(" 66.6%     6 of 9 ") && got[0].ends_with("p.asm"),
        "{got:?}"
    );
    assert_eq!(got[1], "        never: 6-7, 13");
    assert_eq!(got[2], "        one way only: 5");
    assert_eq!(got[3], " 66.6%     6 of 9      total");
    assert!(!world.slept.get());
}

/// All tests of a session are added up, and only their own runs count. Lines
/// of a test itself are not of interest.
#[test]
fn the_runs_of_several_tests_add_up() {
    let test = |call: &str| {
        format!("* = $0A00\n  JMP main\n.include \"../lib/part.asm\"\nmain:\n  JMP {call}\n")
    };
    let root = Root::with_shell(&[
        (
            "lib/part.asm",
            "one:\n  RTS\ntwo:\n  NOP\n  RTS\nthree:\n  RTS\n".to_owned(),
        ),
        ("test/a_test.asm", test("one")),
        ("test/b_test.asm", test("two")),
        ("c.asm", test("three").replace("..", ".")),
    ]);
    let world = World::typing("test/a_test.asm\ntest/b_test.asm\n./c.asm\n");
    let list = format!(
        "{},{}",
        at(&root, "test/a_test.asm"),
        at(&root, "test/b_test.asm")
    );
    let dir = text(root.path());
    world
        .run(&["-headless", "-root", dir, "-coverage", &list])
        .unwrap();
    assert_eq!(
        table(&world.output()),
        [
            " 75.0%     3 of 4      lib/part.asm",
            "        never: 7",
            " 75.0%     3 of 4      total"
        ]
    );
}

/// The first function is in main memory, and the others in two segments with the
/// same addresses.
#[test]
fn the_lines_of_a_c_program_with_segments() {
    let source = "#include \"part.h\"
int main(void)
{
    int i;

    for (i = 0; i < 3; ++i) {
        if (i == 5)
            first(i);
    }
    return second(i) != 4;
}
";
    let part = "int second(int n);
#pragma paged
int first(int n)
{
    return second(n) + 1;
}
#pragma paged
int second(int n)
{
    if (n > 9) return 0;
    return n + 1;
}
#pragma resident
";
    let root = Root::with_shell(&[("p.c", source), ("part.h", part)]);
    install_compiler(&root);
    let mut world = World::typing("./p.c\n");
    world.env.push(("SIX_CACHE", root.join("cache").into()));
    let (dir, path) = (text(root.path()), at(&root, "p.c"));
    world
        .run(&["-headless", "-root", dir, "-coverage", &path])
        .unwrap();
    let got = table(&world.output());
    let row = |name: &str| {
        let found = got.iter().position(|line| line.ends_with(name));
        let found = found.unwrap_or_else(|| panic!("no {name} in {got:?}"));
        got[found..found + 3].to_vec()
    };
    let main = row(" p.c");
    assert!(main[0].contains(" 5 of 6 "), "{main:?}");
    assert_eq!(main[1], "        never: 8");
    let part = row(" part.h");
    assert!(part[0].contains(" 4 of 7 "), "{part:?}");
    assert_eq!(part[1], "        never: 4-6");
}

#[test]
fn what_coverage_refuses() {
    let root = program(PROGRAM);
    let (path, none) = (at(&root, "p.asm"), at(&root, "none.asm"));
    let error = |list: &str| {
        let ran = World::default().run(&["-headless", "-coverage", list, &path]);
        ran.err().unwrap()
    };
    let err = error(&none);
    assert!(
        err.starts_with("-coverage: ") && err.contains("none.asm"),
        "{err}"
    );
    assert_eq!(error("p.c"), "-coverage: a C program needs -root: p.c");
    assert_eq!(
        error(&format!("{path},{path}")),
        "-coverage: two programs with the name p"
    );
    assert_eq!(
        parse(&["-coverage", "a.asm", "-profile", "a.asm", "a.asm"]).unwrap_err(),
        "-coverage cannot be combined with -profile"
    );
}
