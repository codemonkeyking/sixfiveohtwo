//! The host's side of dbx (ADR 0191), with /bin/dbx in front of it.
mod common;

use std::fs::{self, File};
use std::path::Path;

use common::*;
use six_cc::Compiler;
use six_monitor::Options;
use six_testroot::{install_compiler, repository};

const ADDS: &str = "#include <stdio.h>
int add(int a, int b)
{
    return a + b;
}
int main(int argc, char* argv[])
{
    int n = add(1, argc);

    printf(\"%s %d\\n\", argv[argc - 1], n);
    return 7;
}
";

/// The image of dbx. Under coverage it takes seconds to build, so the first test
/// that needs it does that, and the others wait for it, also in other processes.
fn dbx_image() -> Result<Vec<u8>, String> {
    let kept = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dbx");
    fs::create_dir_all(&kept).unwrap();
    let lock = File::create(kept.join("lock")).unwrap();
    lock.lock().unwrap();
    // The cache looks at all that the build reads.
    let compiler = Compiler {
        root: repository().join("examples"),
        include: Some(repository().join("include")),
        cache: Some(kept),
    };
    compiler.compile(&compiler.root.join("bin/dbx.c"))
}

/// A shell with the compiler and dbx.
fn shell(files: &[(&str, &str)], options: Options) -> Session {
    let root = root_with(files);
    install_compiler(&root);
    for file in ["bin/dbx.c", "lib/dbx/host.asm"] {
        root.copy(&format!("examples/{file}"), file);
    }
    let mut fs = mount(root.path());
    let compiler = Compiler {
        root: root.path().to_owned(),
        include: fs.include_dir.clone(),
        cache: None,
    };
    let names = compiler.clone();
    fs.compile = Some(Box::new(move |source| {
        if source.ends_with("bin/dbx.c") {
            return dbx_image();
        }
        compiler.compile(source)
    }));
    fs.assembly = Some(Box::new(move |source, lines| {
        assert!(lines);
        names.assembly_with_lines(source)
    }));
    let options = Options {
        fs: Some(fs),
        start: Some(six_monitor::SHELL),
        ..options
    };
    boot(root, options)
}

fn dbx(source: &str) -> Session {
    let mut s = shell(&[("p.c", source)], Options::default());
    has(&mut s, "dbx p.c", &["building p.c\n(dbx) "]);
    s
}

#[track_caller]
fn has(s: &mut Session, line: &str, wants: &[&str]) {
    let got = s.enter(line);
    for want in wants {
        assert!(got.contains(want), "{line}: no {want:?} in {got}");
    }
}

#[test]
fn a_program_stops_and_goes_on() {
    let mut s = dbx(ADDS);
    has(
        &mut s,
        "stop in add",
        &["[1] stop in add, at \"p.c\":4\n(dbx) "],
    );
    has(
        &mut s,
        "run a b",
        &["stopped in add at line 4 in \"p.c\"\n    4      return a + b;\n(dbx) "],
    );
    has(
        &mut s,
        "where",
        &[
            "add(a = 1, b = 3), line 4 in \"p.c\"\nmain(argc = 3, argv = $",
            "), line 8 in \"p.c\"\n(dbx) ",
        ],
    );
    has(&mut s, "next", &["stopped in add at line 5"]);
    has(&mut s, "step", &["stopped in main at line 10"]);
    has(
        &mut s,
        "cont",
        &["b 4\nexecution completed, exit status is 7\n(dbx) "],
    );
    has(&mut s, "cont", &["the program is not running\n(dbx) "]);
    has(&mut s, "status", &["[1] stop in add"]);
    has(&mut s, "delete 1", &["delete 1\n(dbx) "]);
    has(&mut s, "run", &["p.c 2\nexecution completed"]);
    s.want("quit", "");
    s.want("ls p.c", "p.c\n");
    for made in ["p.asm", "p.img", ".p.asm", ".six"] {
        assert!(!s.root.exists(made), "{made}");
    }
}

/// What a program prints when the shell runs it, and when dbx does, which stops
/// it at each start of `at` first.
fn same_output(files: &[(&str, &str)], at: &str, stops: usize) {
    let mut s = shell(files, Options::default());
    let plain = s.enter("./p.c");
    let plain = plain
        .strip_prefix("./p.c\n")
        .unwrap()
        .strip_suffix("/$ ")
        .unwrap();
    s.enter("dbx p.c");
    has(&mut s, at, &["[1] "]);
    let mut got = String::new();
    for n in 0..=stops {
        let said = s.enter(if n == 0 { "run" } else { "cont" });
        let body = said.split_once('\n').unwrap().1;
        let end = body.find(if n == stops {
            "execution completed"
        } else {
            "stopped in "
        });
        let end = end.unwrap_or_else(|| panic!("{n}: {said}"));
        // dbx starts a row of its own when the program is in the middle of one.
        let cut = body[..end].trim_end_matches('\n');
        got += cut;
        if plain.starts_with(&format!("{got}\n")) {
            got.push('\n');
        }
        s.enter("where");
    }
    assert_eq!(got.trim_end(), plain.trim_end());
}

#[test]
fn a_program_may_fill_the_memory() {
    let source = "#include <stdio.h>
#include <stdlib.h>
static unsigned char big[40000];
unsigned sum(void)
{
    unsigned i, n = 0;
    for (i = 0; i < 40000; i += 7) n += big[i];
    return n;
}
int main(void)
{
    unsigned i;
    for (i = 0; i < 40000; ++i) big[i] = (unsigned char)(i ^ (i >> 8));
    printf(\"%u\", sum());
    printf(\" %u\\n\", sum());
    return 0;
}
";
    same_output(&[("p.c", source)], "stop in sum", 2);
}

#[test]
fn segments_files_and_the_timer_go_on() {
    let source = "#include <stdio.h>
#include <irq.h>
#pragma resident
static unsigned char ticks;
static void tick(void) { ++ticks; }
#pragma paged
int far(int n)
{
    return n * 2;
}
#pragma paged
int other(FILE* f, int n)
{
    fprintf(f, \"%d\\n\", far(n));
    return far(n + 1);
}
#pragma resident
int main(void)
{
    char s[20];
    FILE* f = fopen(\"out\", \"w\");
    irq_every(3000, tick);
    printf(\"%d\\n\", other(f, 4));
    fclose(f);
    f = fopen(\"out\", \"r\");
    printf(\"%s\", fgets(s, 20, f));
    while (ticks < 9) { }
    irq_stop();
    return 0;
}
";
    same_output(&[("p.c", source)], "stop in far", 2);
    let mut s = dbx(source);
    s.enter("stop in far");
    s.enter("run");
    let calls = [
        "far(",
        "line 9 in",
        "other(",
        "line 14 in",
        "main(",
        "line 23 in",
    ];
    has(&mut s, "where", &calls);
}

/// The timer of a program that is stopped stands still, whatever dbx does.
#[test]
fn time_stands_still_at_a_stop() {
    let source = "#include <stdio.h>
#define TICKS (*(volatile unsigned char*)0x0894)
#define PERIOD (*(volatile unsigned*)0x0892)
#define TIMER (*(volatile unsigned char*)0x0890)
int main(void)
{
    unsigned char a, b;
    PERIOD = 20000;
    TIMER = 1;
    a = TICKS;
    b = TICKS;
    printf(\"%d\\n\", b - a);
    return 0;
}
";
    let mut s = dbx(source);
    s.enter("stop at 11");
    s.enter("run");
    let before = s.h.computer.cpu.core.cycles;
    for _ in 0..5 {
        s.enter("help");
    }
    assert!(s.h.computer.cpu.core.cycles > before + 40000);
    has(&mut s, "cont", &["cont\n0\nexecution"]);
}

#[test]
fn a_picture_makes_room_for_the_prompt() {
    let source = "#include <six.h>
int main(void)
{
    k_hgr();
    k_wait();
    k_text();
    return 0;
}
";
    let source = source.replace(
        "    k_wait();\n",
        "    *(unsigned char*)0x28 = 1;\n    *(unsigned char*)0x28 = 1;\n",
    );
    let source = source
        .replace("    k_hgr();\n", "")
        .replace("    k_text();\n", "    *(unsigned char*)0x28 = 0;\n");
    let mut s = dbx(&source);
    s.enter("stop at 5");
    has(&mut s, "run", &["stopped in main at line 5"]);
    assert_eq!(s.memory(0x28), 0);
    let picture = s.h.computer.cpu.bus.picture();
    s.enter("stop at 6");
    has(&mut s, "cont", &["stopped in main at line 6"]);
    assert!(s.h.computer.cpu.bus.picture() > picture);
}

#[test]
fn keys_go_to_the_program_that_runs() {
    let source = "#include <stdio.h>
#include <six.h>
int main(void)
{
    char c = k_rdkey();
    c -= 0x20;
    printf(\"got %c\\n\", c);
    return 0;
}
";
    let mut s = dbx(source);
    s.enter("stop at 7");
    let asked = s.enter("run");
    assert!(!asked.contains("(dbx)"), "{asked}");
    let got = s.keys("w");
    assert!(got.contains("stopped in main at line 7"), "{got}");
    has(&mut s, "cont", &["got W\n"]);
}

#[test]
fn a_crash_and_an_interrupt_show_the_line() {
    let source = "int n;
int main(int argc, char* argv[])
{
    if (argc > 1)
        *(unsigned char*)0x0900 = 0;
    if (argc > 1)
        (*(void (*)(void))0x03F0)();
    while (1)
        ++n;
    return 0;
}
";
    let counts = Counts::default();
    let mut s = shell(&[("p.c", source)], counts.options());
    s.enter("dbx p.c");
    counts.break_after(3);
    has(&mut s, "run", &["interrupted in main at line ", "(dbx) "]);
    has(&mut s, "where", &["main("]);
    counts.break_after(2);
    has(&mut s, "cont", &["interrupted in main at line "]);
    has(&mut s, "quit", &["/$ "]);
    s.want("ls p.c", "p.c\n");

    let crash = "int main(void)\n{\n    *(unsigned char*)0x0380 = 0x02;\n    (*(void (*)(void))0x0380)();\n    return 0;\n}\n";
    let mut s = dbx(crash);
    has(
        &mut s,
        "run",
        &["stopped at $0380 (unknown) in main at line 4"],
    );
    has(&mut s, "where", &["line 4"]);
    has(
        &mut s,
        "run",
        &["stopped at $0380 (unknown) in main at line 4"],
    );
}

#[test]
fn run_starts_again_from_the_beginning() {
    let source = "#include <stdio.h>
int n = 5, m;
int main(void)
{
    ++n;
    ++m;
    printf(\"%d %d\\n\", n, m);
    return 0;
}
";
    let mut s = dbx(source);
    s.enter("stop at 7");
    for _ in 0..3 {
        has(&mut s, "run", &["stopped in main at line 7"]);
    }
    has(
        &mut s,
        "cont",
        &["cont\n6 1\nexecution completed, exit status is 0"],
    );
}

#[test]
fn what_dbx_refuses() {
    let files = [
        ("p.c", "int main(void)\n{\n    return x;\n}\n"),
        ("d/x", ""),
        ("q", "xx"),
    ];
    let mut s = shell(&files, Options::default());
    s.want("dbx", "usage: dbx file.c|file.asm\n");
    s.want("dbx p.c", "building p.c\np.c:3: undeclared: x\n");
    s.want("dbx none.c", "building none.c\nnone.c: no such file\n");
    s.want("dbx q", "building q\nnot a .c or .asm file\n");
    s.want("dbx d", "building d\nd: error 21\n");
    s.enter("dbx q");
    has(&mut s, "ls $?", &["ls: 1"]);
    let mut s = dbx(ADDS);
    for (line, want) in [
        ("stop at 40", "no code at line 40 or below"),
        ("stop at \"x.c\":4", "no file x.c in this program"),
        ("stop in sub", "no function sub"),
        ("stop", "usage: stop at line"),
        ("stop at \"x", "usage: stop at line"),
        ("delete 4", "no stop 4"),
        ("where", "the program is not running"),
        ("step", "the program is not running"),
        ("jump 4", "unknown command: jump 4 (try help)"),
        ("list x", "usage: list"),
    ] {
        has(&mut s, line, &[&format!("{line}\n{want}")]);
    }
    has(&mut s, "", &["\n(dbx) "]);
}

#[test]
fn list_shows_lines() {
    let mut s = dbx(ADDS);
    has(
        &mut s,
        "list 2,3",
        &["list 2,3\n    2  int add(int a, int b)\n    3  {\n(dbx) "],
    );
    has(
        &mut s,
        "list",
        &["list\n    4      return a + b;", "\n   12  }\n(dbx) "],
    );
    has(
        &mut s,
        "stop at 1",
        &["[1] stop at \"p.c\":4 (the next line with code)"],
    );
}

/// Lines of a header count, and it is the file at hand while it is stopped there.
#[test]
fn stops_in_another_file() {
    let main = "#include \"sub/own.h\"\nint main(void)\n{\n    return one(2);\n}\n";
    let own = "int one(int n)\n{\n    return n - 1;\n}\n";
    let mut s = shell(&[("p.c", main), ("sub/own.h", own)], Options::default());
    s.enter("dbx p.c");
    has(
        &mut s,
        "stop at \"own.h\":3",
        &["[1] stop at \"sub/own.h\":3"],
    );
    has(
        &mut s,
        "run",
        &["in one at line 3 in \"sub/own.h\"\n    3      return n - 1;"],
    );
    has(&mut s, "list 1,1", &["    1  int one(int n)\n"]);
    has(&mut s, "stop at 4", &["[2] stop at \"sub/own.h\":4"]);
}

#[test]
fn a_program_in_assembly() {
    let source = "* = $0A00\nmain:\n  LDX #2\nagain: JSR sub\n  DEX\n  BNE again\n  RTS\nsub:\n  INY\n  RTS\n";
    let mut s = shell(&[("p.asm", source)], Options::default());
    s.enter("dbx p.asm");
    has(&mut s, "stop in sub", &["[1] stop in sub, at \"p.asm\":9"]);
    has(&mut s, "run", &["stopped in sub at line 9", "    9    INY"]);
    has(
        &mut s,
        "where",
        &["sub(), line 9 in \"p.asm\"\nmain(), line 4"],
    );
    has(&mut s, "cont", &["stopped in sub"]);
    has(&mut s, "cont", &["execution completed"]);
}

#[test]
fn commands_from_a_file() {
    let mut s = shell(
        &[("p.c", ADDS), ("cmds", "stop in add\nrun\nwhere\n")],
        Options::default(),
    );
    let got = s.enter("dbx p.c < cmds");
    for want in [
        "(dbx) stop in add\n[1]",
        "(dbx) run\nstopped in add",
        "add(a = 1, b = 1), line 4 in \"p.c\"\nmain(argc = 1, ",
        "(dbx) \n/$ ",
    ] {
        assert!(got.contains(want), "no {want:?} in {got}");
    }
}

/// A program that draws frames has the same ones, and the pace of the clock.
#[test]
fn frames_are_paced_as_in_the_shell() {
    let source = "* = $0A00\nmain:\n  LDX #5\nnext: BRK\n  DEX\n  BNE next\n  RTS\n";
    let counts = Counts::default();
    let mut s = shell(&[("p.asm", source)], counts.options());
    let mut run = |line: &str| {
        let before = (counts.syncs(), counts.dones());
        s.enter(line);
        for _ in 0..9 {
            s.h.keys(b"");
        }
        (counts.syncs() - before.0, counts.dones() - before.1)
    };
    assert_eq!(run("./p.asm").0, 5);
    assert_eq!(run("dbx p.asm").0, 0);
    assert_eq!(run("run"), (5, 0));
    assert_eq!(run("quit"), (0, 1));
}

#[test]
fn print_shows_values() {
    let mut s = dbx(ADDS);
    has(
        &mut s,
        "print n",
        &["print n\nthe program is not running\n(dbx) "],
    );
    s.enter("stop at 10");
    s.enter("run x");
    has(&mut s, "print n", &["print n\nn = 3\n(dbx) "]);
    has(&mut s, "print argv[1]", &["argv[1] = $", " \"x\"\n(dbx) "]);
    has(&mut s, "print zz", &["no variable zz here\n"]);
    has(&mut s, "print", &["print\na name is missing\n"]);
    has(&mut s, "cont", &["x 3\nexecution completed"]);
}
