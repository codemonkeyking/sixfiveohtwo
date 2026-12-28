//! The shell and its commands.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::*;
use six_computer::Computer;
use six_monitor::*;
use six_testroot::{program, repository};

#[test]
fn boot() {
    let s = os::<&str>(&[]);
    assert_eq!(s.output(), "/$ ");
    assert!(!s.h.full_screen());
    assert_eq!(s.row(0), "/$");
}

#[test]
fn cd() {
    let mut s = os(&[("bin/", ""), ("a.txt", "x")]);
    s.want_at("/bin", "cd bin", "");
    s.want_at("/bin", "cd nope", "cd: nope: No such file or directory\n");
    s.want_at("/bin", "cd ../a.txt", "cd: ../a.txt: Not a directory\n");
    s.want("cd ../../..", "");
    s.want_at("/bin", "cd bin", "");
    s.want("cd", "");
}

#[test]
fn mkdir() {
    let mut s = os(&[("a.txt", "x")]);
    s.want("mkdir src", "");
    s.want("ls", "a.txt  bin/   src/\n");
    s.want("mkdir src", "mkdir: src: File exists\n");
    s.want("mkdir x/y", "mkdir: x/y: No such file or directory\n");
    s.want("mkdir", "mkdir: missing operand\n");
    assert!(s.root.join("src").is_dir());
}

#[test]
fn ls() {
    let mut s = os(&[
        ("a.txt", "12345"),
        ("bin/", ""),
        ("d/sh", ""),
        ("d/vi", "xx"),
    ]);
    s.want("ls -l d", "-        0 sh\n-        2 vi\n");
    std::fs::remove_dir_all(s.root.join("d")).unwrap();
    s.want("ls -l", "-        5 a.txt\nd        - bin/\n");
    s.want("ls -l a.txt", "-        5 a.txt\n");
    s.want("ls nope", "ls: nope: No such file or directory\n");
    s.want("ls -x", "a.txt  bin/\n");
    s.root.write("a.txt", "a".repeat(1_234_567));
    s.want("ls -l", "-  1234567 a.txt\nd        - bin/\n");
}

#[test]
fn cat() {
    let big = "x".repeat(300) + "\n";
    let mut s = os(&[("a", "1\n"), ("b", "2\n"), ("big", &big)]);
    s.want("cat a b", "1\n2\n");
    s.want("cat nope a", "cat: nope: No such file or directory\n1\n");
    s.want("cat bin", "cat: bin: Is a directory\n");
    s.want("cat big", &big);
}

#[test]
fn cat_to_a_file() {
    let mut s = os(&[("a", "xyz")]);
    s.want("cat a > b", "");
    assert_eq!(s.root.read("b"), "xyz");
    s.enter("cat > n.txt");
    assert!(s.keys("hello\rworld\r\x04").ends_with("world\n/$ "));
    assert_eq!(s.root.read("n.txt"), "hello\nworld\n");
    s.want("cat >", "missing file after >\n");
    s.want("cat a > bin", "bin: Is a directory\n");
}

#[test]
fn line_editing() {
    let mut s = os::<&str>(&[]);
    assert!(s.keys("lx\x7f\x08\x08ls\x01\r").ends_with("bin/\n/$ "));
    assert!(s.keys("\r   \r\x04").ends_with("/$ "));
}

/// Prints HI.
const HI: &str = ".include \"@INC@/kernal.asm\"\n* = $A000\n  LDA #$48\n  JSR KCOUT\n  LDA #$49\n  JSR KCOUT\n  LDA #$0D\n  JMP KCOUT\n";

#[test]
fn programs_of_bin() {
    let mut s = os(&[
        ("bin/hello.asm", HI.as_bytes()),
        ("bin/hi", b"\x00\xb0\xa9\x5a\x8d\x00\x30\x60"),
        ("bin/bad.asm", b"* = $F000\nRTS\n"),
        ("bin/oops.asm", b"* = $A000\nLDQ #1\n"),
    ]);
    s.want("hello", "HI\n");
    s.want("hi", "");
    assert_eq!(s.memory(0x3000), 0x5a);
    s.want("frob", "frob: command not found\n");
    s.want("bad", "bad: writes firmware at $F000\n");
    s.want("oops", "oops: unknown mnemonic: LDQ\n");
}

/// Options that record titles.
fn titled() -> (Options, Rc<RefCell<Vec<String>>>) {
    let titles = Rc::new(RefCell::new(Vec::new()));
    let log = titles.clone();
    let options = Options {
        title: Some(Box::new(move |name| log.borrow_mut().push(name.to_owned()))),
        ..Options::default()
    };
    (options, titles)
}

#[test]
fn programs_by_path() {
    let (options, titles) = titled();
    let echo = binary_of("examples/bin/echo.asm");
    let files = [
        ("games/hi.asm", HI.as_bytes()),
        ("tools/echo", &echo),
        ("bin/hi.asm", b"* = $A000\nRTS\n"),
        ("bad.asm", b"* = $F000\nRTS\n"),
        ("lone.asm", b"* = $A000\nRTS\n"),
    ];
    let mut s = os_with(&files, options);
    s.want_at("/games", "cd games", "");
    s.want_at("/games", "./hi.asm", "HI\n");
    s.want_at("/games", "/tools/echo one two", "one two\n");
    s.want("cd ..", "");
    s.want("x/hi", "x/hi: No such file or directory\n");
    s.want("./bin", "./bin: Is a directory\n");
    s.want("./bad.asm", "./bad.asm: writes firmware at $F000\n");
    s.want("lone.asm", "lone.asm: command not found\n");
    s.want("hi.asm", "");
    assert_ne!(s.memory(0xf000), 0x60);
    assert_eq!(*titles.borrow(), ["hi", "echo", "hi"]);
    s.enter("mon lone.asm");
    assert_eq!(titles.borrow().last().unwrap(), "lone");
}

#[test]
fn frames_until_a_key() {
    let mut s = os(&[("bin/frames.asm", FRAMES)]);
    assert_eq!(s.enter("frames"), "frames\n");
    assert_eq!(s.memory(0x3000), 1);
    assert_eq!(s.keys("x"), "/$ ");
    assert_eq!((s.memory(0x3000), s.memory(0x27)), (2, 0));
    s.want("ls", "bin/\n");
}

#[test]
fn ctrl_c_and_a_crash() {
    let mut s = os(&[
        ("bin/frames.asm", FRAMES.as_bytes()),
        ("bin/crash", b"\x00\xa0\xea\x02"),
    ]);
    s.enter("frames");
    assert_eq!(s.keys("\x03"), "frames: interrupted\n/$ ");
    s.want("crash", "crash: stopped at $A001 (unknown)\n");
    s.want("ls", "bin/\n");
}

/// The shell on examples/.
fn examples(options: Options) -> (Host, Rc<RefCell<Vec<u8>>>) {
    let out = output();
    let options = Options {
        fs: Some(mount(&repository().join("examples"))),
        start: Some(SHELL),
        ..options
    };
    let mut h = Host::new(Computer::new(), out.clone(), options);
    h.keys(b"");
    (h, out)
}

#[test]
fn life_runs_until_a_key() {
    let (mut h, out) = examples(Options::default());
    h.type_line("./life.asm");
    assert_eq!(text_of(&out), "/$ ./life.asm\n");
    h.keys(b"q");
    assert!(text_of(&out).ends_with("/$ "));
}

#[test]
fn the_examples_are_a_root() {
    let (options, titles) = titled();
    let (mut h, out) = examples(options);
    h.type_line("echo one  two");
    assert!(text_of(&out).ends_with("echo one  two\none  two\n/$ "));
    h.type_line("vi hello.asm");
    assert!(h.full_screen() && row(&h.computer, 23).starts_with("hello.asm"));
    h.keys(b":q\r");
    assert!(!h.full_screen());
    assert_eq!(*titles.borrow(), ["echo", "vi"]);
}

#[test]
fn a_program_can_have_the_full_screen() {
    let screen = FakeScreen::default();
    let files = [("bin/full", b"\x00\xa0\xa9\x01\x20\x1b\xd9\x4c\x0c\xfd")];
    let mut s = os_with(&files, screen.options());
    s.enter("full");
    assert!(s.h.full_screen());
    s.keys("x");
    assert!(!s.h.full_screen());
    assert_eq!(*screen.calls.borrow(), ["enter", "paint", "leave"]);
}

#[test]
fn mon_loads_a_file() {
    let mut s = os(&[
        ("hi.asm", &b"* = $A100\nLDA #$42\nRTS\n"[..]),
        ("img", b"\x00\xb0\xa9\x07\x60"),
        ("bad.asm", b"* = $F000\nRTS\n"),
        ("bin/x.asm", b"* = $A000\nRTS\n"),
        ("games/g.asm", b"* = $A200\nRTS\n"),
    ]);
    assert!(s.enter("mon hi.asm").ends_with("mon hi.asm\n$A100\n* "));
    assert_eq!(s.bytes(0xa100, 3), [0xa9, 0x42, 0x60]);
    s.enter("X");
    assert!(s.enter("mon img").ends_with("$B000\n* "));
    assert_eq!(s.memory(0xb000), 0xa9);
    s.enter("X");
    s.want_at("/games", "cd games", "");
    assert!(s.enter("mon ../games/g.asm").ends_with("$A200\n* "));
    s.enter("X");
    for (line, want) in [
        ("mon nope.asm", "mon: nope.asm: No such file or directory\n"),
        ("mon x.asm", "mon: x.asm: No such file or directory\n"),
        (
            "mon ../bad.asm",
            "mon: ../bad.asm: writes firmware at $F000\n",
        ),
        ("mon ..", "mon: ..: Is a directory\n"),
    ] {
        s.want_at("/games", line, want);
    }
}

#[test]
fn mon_and_exit() {
    let mut s = os::<&str>(&[]);
    for end in ["X", "Q"] {
        assert!(s.enter("mon").ends_with("* "));
        assert!(s.enter(end).ends_with("/$ "));
    }
    s.want("mkdir d", "");
    s.enter("exit");
    assert!(s.h.closed());
    assert_eq!(s.enter("ls"), "");
}

#[test]
fn clear() {
    let mut s = os(&[("alpha", "x"), ("beta", "y")]);
    s.enter("ls");
    let listed = s.row(1);
    assert_ne!(listed, "");
    // Off the screen it does nothing.
    for line in ["clear > out.txt", "clear | cat > out.txt"] {
        s.enter(line);
        assert_eq!(
            (s.root.read("out.txt"), s.row(1)),
            ("".into(), listed.clone())
        );
    }
    s.enter("clear");
    assert_eq!(s.row(0), "/$");
    assert!((1..24).all(|r| s.row(r).is_empty()));
    s.want("cd /", "");
}

fn set_slot(s: &mut Session, slot: usize, color: [u8; 4]) {
    let text = s.h.computer.cpu.bus.text_mut();
    text[0x1300 + slot * 4..][..4].copy_from_slice(&color);
}

fn slot(s: &Session, slot: usize) -> &[u8] {
    &s.text_bank()[0x1300 + slot * 4..][..4]
}

#[test]
fn clear_resets_the_colors() {
    let mut s = os::<&str>(&[]);
    for (slot, color) in [
        (0, [9, 9, 9, 255]),
        (15, [1, 2, 3, 255]),
        (7, [4, 5, 6, 255]),
        (16, [1, 1, 1, 0]),
        (200, [9, 8, 7, 128]),
        (255, [0, 0, 0, 255]),
    ] {
        set_slot(&mut s, slot, color);
    }
    s.enter("clear > out.txt");
    assert_eq!(
        (slot(&s, 0), slot(&s, 200)),
        (&[9, 9, 9, 255][..], &[9, 8, 7, 128][..])
    );
    assert_eq!(s.text_bank()[0x0b80], 0x70);
    s.enter("clear");
    for (n, gray) in [
        (0, 0),
        (15, 255),
        (7, 170),
        (16, 16),
        (200, 200),
        (255, 255),
    ] {
        assert_eq!(slot(&s, n), [gray, gray, gray, 255], "slot {n}");
    }
    assert_eq!(s.text_bank()[0x0b80], 0xf0);
    s.enter("cd");
    s.enter("");
    assert_ne!(s.text_bank()[0x0b80 + 80], 0xf0);
}

const NAMES: &str = ".include \"@INC@/kernal.asm\"\n.include \"@INC@/os.asm\"\n";

#[test]
fn the_remove_call() {
    // The shell owns $0300-$033F.
    let source = format!(
        "{NAMES}* = $0A00\n  LDA #<gone\n  STA PATHPTR\n  LDA #>gone\n  STA PATHPTRH\n  JSR SYSREMOVE\n  LDA $A6\n  STA $0380\n  RTS\ngone:\n  .text \"gone.txt\"\n  .byte 0\n"
    );
    let mut s = os(&[("gone.txt", "x"), ("bin/req.asm", &source)]);
    s.want("req", "");
    assert_eq!((s.root.exists("gone.txt"), s.memory(0x0380)), (false, 0));
}

#[test]
fn the_rename_call() {
    let source = format!(
        "{NAMES}* = $A000\n  LDX #0\ncopy:\n  LDA dest,X\n  STA IOBUF,X\n  BEQ go\n  INX\n  BNE copy\ngo:\n  LDA #<src\n  STA PATHPTR\n  LDA #>src\n  STA PATHPTRH\n  JSR SYSRENAME\n  LDA #'K'\n  BCC say\n  LDA $A6\n  CLC\n  ADC #'0'\nsay:\n  JSR KCOUT\n  LDA #$0D\n  JMP KCOUT\nsrc:\n  .text \"a.txt\"\n  .byte 0\ndest:\n  .text \"b.txt\"\n  .byte 0\n"
    );
    let mut s = os(&[("a.txt", "hi"), ("bin/ren.asm", &source)]);
    s.want("ren", "K\n");
    assert_eq!(s.root.read("b.txt"), "hi");
    s.want("ren", "2\n");
}

#[test]
fn an_unknown_request_is_enosys() {
    let source = "* = $0A00\n  LDA #0\n  STA $A6\n  LDA #99\n  STA $93\n  JSR $F7F0\n  LDA $A6\n  STA $0380\n  RTS\n";
    let mut s = os(&[("bin/unk.asm", source)]);
    s.want("unk", "");
    assert_eq!(s.memory(0x0380), 38);
}

#[test]
fn rm() {
    let mut s = os(&[("a.txt", "x"), ("b.txt", "y")]);
    s.want(
        "rm a.txt nope b.txt",
        "rm: nope: No such file or directory\n",
    );
    assert!(!s.root.exists("a.txt") && !s.root.exists("b.txt"));
    s.want("rm bin", "rm: bin: Is a directory\n");
    s.want("rm", "rm: missing operand\n");
}

#[test]
fn mv() {
    let mut s = os(&[("a.txt", "x"), ("docs/", "")]);
    s.want("mv a.txt b.txt", "");
    s.want("ls", "b.txt  bin/   docs/\n");
    s.want("mv b.txt docs", "");
    s.want("ls docs", "b.txt\n");
    s.want("mv nope b.txt", "mv: nope: No such file or directory\n");
    s.want("mv docs docs/sub", "mv: docs: Permission denied\n");
    s.want("mv a.txt", "mv: missing operand\n");
    s.want("mv", "mv: missing operand\n");
    s.want("mv a b c", "mv: too many operands\n");
    assert_eq!(s.root.read("docs/b.txt"), "x");
}

fn numbered(n: u32) -> String {
    (1..=n).map(|i| format!("{i}\n")).collect()
}

#[test]
fn more_pages() {
    let mut s = os(&[("long.txt", numbered(40))]);
    let got = s.enter("more long.txt");
    assert!(
        got.ends_with("23\n--More--") && !got.contains("24"),
        "{got:?}"
    );
    let got = s.keys("x\r");
    assert!(got.ends_with("        24\n--More--"), "{got:?}");
    let got = s.keys(" ");
    assert!(got.ends_with("40\n/$ "), "{got:?}");
    s.enter("more long.txt");
    let got = s.keys("q");
    assert!(
        got.ends_with("        /$ ") && !got.contains("24"),
        "{got:?}"
    );
    s.want("more nope", "more: nope: No such file or directory\n");
}

#[test]
fn redirects_and_pipes() {
    let mut s = os(&[("a", "xyz"), ("long.txt", &numbered(30))]);
    s.want("ls a long.txt > list.txt", "");
    assert_eq!(s.root.read("list.txt"), "a\nlong.txt\n");
    s.want("cat < a > b", "");
    assert_eq!(s.root.read("b"), "xyz");
    s.want("cat < nope.txt", "nope.txt: No such file or directory\n");
    s.want("cat a | cat | cat > c", "");
    assert_eq!(s.root.read("c"), "xyz");
    assert!(s.enter("cat long.txt | more").ends_with("23\n--More--"));
    s.keys("q");
    s.want("ls |", "missing command near |\n");
    s.want("ls > x | more", "misplaced redirect\n");
    s.want("nope | more", "nope: command not found\n");
    s.want("cat a | rm", "rm: missing operand\n");
    s.want(
        "ls",
        "a         b         bin/      c         list.txt  long.txt\n",
    );
}

#[test]
fn block_prints_are_shown_once() {
    let source = format!(
        "{NAMES}* = $A000\n  LDA #<one\n  STA TXTPTR\n  LDA #>one\n  STA TXTPTRH\n  JSR KPRINT\n  LDA #<two\n  STA TXTPTR\n  LDA #>two\n  STA TXTPTRH\n  LDA #5\n  STA LINLEN\n  LDA #0\n  STA LINLENH\n  JSR KPRINTN\n  LDA #$0D\n  JMP KCOUT\none:\n  .text \"one\"\n  .byte 10\n  .text \"two\"\n  .byte 13, 0\ntwo:\n  .text \"three!\"\n"
    );
    let mut s = os(&[("bin/say.asm", source)]);
    s.want("say", "one\ntwo\nthree\n");
    s.want("say > f.txt", "");
    assert_eq!(s.root.read("f.txt"), "one\ntwo\nthree\n");
}

/// A program that queues each line with SYSQUEUE, then runs `tail`.
fn queue(lines: &[&str], tail: &str) -> String {
    let mut code = format!("{NAMES}* = $A000\n");
    let mut texts = String::new();
    for (i, line) in lines.iter().enumerate() {
        code +=
            &format!("  LDA #<l{i}\n  STA PATHPTR\n  LDA #>l{i}\n  STA PATHPTRH\n  JSR SYSQUEUE\n");
        texts += &format!("l{i}:\n  .text \"{line}\"\n  .byte 0\n");
    }
    format!("{code}{tail}  RTS\n{texts}")
}

/// A shell with a queueing program and echo.
fn queued(program: &str) -> Session {
    let echo = binary_of("examples/bin/echo.asm");
    os(&[("q.asm", program.as_bytes()), ("bin/echo", &echo)])
}

#[test]
fn queued_lines_run_in_order() {
    let mut s = queued(&queue(&["echo one", "echo two"], ""));
    // The queue's slots wrap around.
    for _ in 0..10 {
        s.want("./q.asm", "echo one\none\necho two\ntwo\n");
    }
}

#[test]
fn a_failure_stops_the_queue() {
    let mut s = queued(&queue(
        &["echo one", "echo two"],
        "  LDA #1\n  STA EXITST\n",
    ));
    s.want("./q.asm", "");
    s.want("echo ok", "ok\n");
    let got = queued(&queue(&["nosuch", "echo two"], "")).enter("./q.asm");
    assert!(
        got.contains("nosuch: command not found") && !got.contains("two\n"),
        "{got:?}"
    );
}

#[test]
fn the_queue_refuses_too_many_and_too_long_lines() {
    let tail = "  LDA #17\n  STA $3000\nmore:\n  LDA #<lz\n  STA PATHPTR\n  LDA #>lz\n  STA PATHPTRH\n  JSR SYSQUEUE\n  DEC $3000\n  BNE more\n  BCC done\n  LDA #$46\n  JSR KCOUT\ndone:\n";
    let program = queue(&[], tail) + "lz:\n  .text \"echo x\"\n  .byte 0\n";
    let got = queued(&program).enter("./q.asm");
    assert!(got.starts_with("./q.asm\nF"), "{got:?}");
    assert_eq!(got.matches("echo x\nx\n").count(), 16);
    let tail = "  BCC done\n  LDA #$46\n  JSR KCOUT\ndone:\n";
    queued(&queue(&[&"x".repeat(80)], tail)).want("./q.asm", "F\n");
}

/// A directory d with these names, for `ls d`.
fn listed(names: &[&str]) -> Session {
    let mut paths = vec!["d/".to_owned()];
    paths.extend(names.iter().map(|name| format!("d/{name}")));
    let files: Vec<_> = paths.iter().map(|path| (path.as_str(), "")).collect();
    os(&files)
}

fn numbers(prefix: &str, n: u32) -> Vec<String> {
    (1..=n).map(|i| format!("{prefix}{i:03}")).collect()
}

fn strs(names: &[String]) -> Vec<&str> {
    names.iter().map(String::as_str).collect()
}

/// The names down so many rows.
fn columns(names: &[&str], rows: usize) -> String {
    let row = |r| {
        names
            .iter()
            .skip(r)
            .step_by(rows)
            .copied()
            .collect::<Vec<_>>()
    };
    (0..rows).map(|r| row(r).join("  ") + "\n").collect()
}

#[test]
fn ls_prints_columns() {
    let (a, b) = ("a".repeat(37), "b".repeat(25));
    let (a1, a2, slash) = (format!("{a}1"), format!("{a}2"), format!("{a}/"));
    let [b1, b2, b3] = ["1", "2", "3"].map(|n| format!("{b}{n}"));
    listed(&["a.txt", "bin/", "src/"]).want("ls d", "a.txt  bin/   src/\n");
    listed(&["a"]).want("ls d", "a\n");
    listed(&[]).want("ls d", "");
    listed(&[&a1, &a2]).want("ls d", &format!("{a1}  {a2}\n"));
    listed(&[&slash, "z"]).want("ls d", &format!("{slash}  z\n"));
    listed(&[&b1, &b2, &b3]).want("ls d", &format!("{b1}  {b3}\n{b2}\n"));
    let names: Vec<_> = (1..=30).map(|i| format!("file{i:02}")).collect();
    let names = strs(&names);
    listed(&names).want("ls d", &columns(&names, 3));
    // The most names that fit the slots.
    let names = numbers("f", 255);
    listed(&strs(&names)).want("ls d", &columns(&strs(&names), 20));
}

/// The names wait in bank 1, so ls needs no main memory but its own.
#[test]
fn ls_keeps_the_memory_above_it() {
    let mut s = listed(&strs(&numbers("n", 40)));
    let fill: Vec<u8> = (0x1000..0xbb00).map(|at: u32| (at * 7) as u8).collect();
    s.poke(0x1000, &fill);
    assert!(s.enter("ls d").contains("n001  n00"));
    assert!(s.bytes(0x1000, fill.len()) == fill);
}

#[test]
fn ls_falls_back_to_one_name_a_line() {
    let long = "m".repeat(39);
    let dir = format!("{}/", &long[1..]);
    let longest = "m".repeat(255) + "/";
    let many = numbers("f", 256);
    for names in [
        &["a", &long, "z"][..],
        &["a", &dir, "z"],
        &["a", &longest, "z"],
        &strs(&many),
    ] {
        listed(names).want("ls d", &(names.join("\n") + "\n"));
    }
}

#[test]
fn ls_off_the_screen() {
    let mut s = os(&[("d/a", "12345"), ("d/b", ""), ("d/bin/", "")]);
    s.want("ls d > list.txt", "");
    assert_eq!(s.root.read("list.txt"), "a\nb\nbin/\n");
    s.want("ls d | cat", "a\nb\nbin/\n");
    s.want("ls -l d", "-        5 a\n-        0 b\nd        - bin/\n");
    s.want("ls d/a", "d/a\n");
}

#[test]
fn ls_hides_dot_files() {
    let files = [
        ("d/.x", "1"),
        ("d/a", "22"),
        ("d/.git/", ""),
        ("d/b", ""),
        ("e/.only", ""),
    ];
    let mut s = os(&files);
    let all = "d        - .git/\n-        1 .x\n-        2 a\n-        0 b\n";
    for (line, want) in [
        ("ls d", "a  b\n"),
        ("ls -a d", ".git/  .x     a      b\n"),
        ("ls d -a", ".git/  .x     a      b\n"),
        ("ls -l d", "-        2 a\n-        0 b\n"),
        ("ls -la d", all),
        ("ls -al d", all),
        ("ls -a -l e", "-        0 .only\n"),
        ("ls d | cat", "a\nb\n"),
        ("ls -a d | cat", ".git/\n.x\na\nb\n"),
        ("ls e", ""),
        ("ls d/.x", "d/.x\n"), // named, so not hidden
        ("ls d e", "d:\na  b\ne:\n"),
        ("ls -a e d/a", "d/a\ne:\n.only\n"),
        // The next ls hides them again, and wildcards still find them.
        ("ls d", "a  b\n"),
        ("ls d/.x*", "d/.x\n"),
    ] {
        s.want(line, want);
    }
    // A hidden name does not count for the columns.
    listed(&["a", "b", &format!(".{}", "h".repeat(60))]).want("ls d", "a  b\n");
}

/// echo, and empty files; a name that ends in / is a directory.
fn with_echo(names: &[&str]) -> Session {
    let files: Vec<_> = names.iter().map(|&name| (name, "")).collect();
    with_files(&files)
}

/// The same, with a text in each file.
fn with_files(files: &[(&str, &str)]) -> Session {
    let echo = format!(
        "{NAMES}* = $0A00\n  LDY #0\nnext:\n  LDA (ARGPTR),Y\n  BEQ done\n  CMP #ARGSP\n  BNE show\n  LDA #$20\nshow:\n  JSR $FDED\n  INY\n  BNE next\ndone:\n  LDA #$0D\n  JMP $FDED\n"
    );
    let mut all = vec![("bin/echo.asm", echo.as_str())];
    all.extend(files);
    os(&all)
}

fn count(s: &Session, dir: &str) -> usize {
    s.root.join(dir).read_dir().unwrap().count()
}

#[test]
fn a_line_can_have_many_words() {
    let names: Vec<_> = (0..10).map(|i| format!("f{i}")).collect();
    let mut s = with_echo(&strs(&names));
    s.want(&format!("rm {}", names.join(" ")), "");
    assert_eq!(count(&s, "."), 1);
    // 126 words after a name of three letters fill the 254 characters.
    let missing = |name| format!("cat: {name}: No such file or directory\n");
    s.want(
        &format!("cat{} y", " x".repeat(124)),
        &(missing("x").repeat(124) + &missing("y")),
    );
}

/// The loader uses $0700, so the shell's words must not be there.
#[test]
fn words_survive_the_loader() {
    let say = b"\x00\x0a\xa0\x00\xb1\xae\xf0\x06\x20\xed\xfd\xc8\xd0\xf6\x60";
    os(&[("bin/say", say)]).want("say one two", "one two\n");
}

#[test]
fn wildcards_match() {
    for (names, pattern, want) in [
        ("a b c", "*", "a b c"),
        ("a.asm b.asm c.txt", "*.asm", "a.asm b.asm"),
        ("ab ac ba", "a*", "ab ac"),
        ("abc axbyc ab xabc", "a*b*c", "abc axbyc"),
        ("a b", "**", "a b"),
        ("a b ab", "?", "a b"),
        ("a1 a2 a10 a", "a?", "a1 a2"),
        ("a ab", "*?", "a ab"),
        ("a ab", "?*?", "ab"),
        ("a ab", "ab?*", ""),
        ("aab.ab ab.abc", "*ab", "aab.ab"),
        ("mississippi", "m*iss*ppi", "mississippi"),
        ("a b", "x*", ""),
        (".hidden a", "*", "a"),
        (".hidden .x a", ".*", ".hidden .x"),
        ("< > | <a", "*", "< <a > |"),
    ] {
        let paths: Vec<_> = names.split(' ').map(|name| format!("d/{name}")).collect();
        let want = match want {
            "" => format!("d/{pattern}\n"),
            want => format!("d/{}\n", want.replace(' ', " d/")),
        };
        with_echo(&strs(&paths)).want(&format!("echo d/{pattern}"), &want);
    }
}

#[test]
fn wildcards_in_paths() {
    let mut s = with_echo(&["a.c", "b.c", "src/x.c", "src/sub/", "z"]);
    for (line, want) in [
        ("echo *", "a.c b.c bin src z\n"),
        ("echo *.c z *.c", "a.c b.c z a.c b.c\n"),
        ("echo /*.c", "/a.c /b.c\n"),
        ("echo /src/*", "/src/sub /src/x.c\n"),
        ("echo ./*.c", "./a.c ./b.c\n"),
        ("echo src/*.c a*", "src/x.c a.c\n"),
        ("echo */x.c", "*/x.c\n"),
        ("echo s*/*", "s*/*\n"),
        ("echo none/*", "none/*\n"),
        ("echo z/*", "z/*\n"),
        ("ech? hi", "ech?: command not found\n"),
        ("/bin/ech*.asm a?c", "a.c\n"),
        ("echo no  wildcards", "no  wildcards\n"),
    ] {
        s.want(line, want);
    }
    s.want_at("/src", "cd src", "");
    s.want_at("/src", "echo * ../*.c", "sub x.c ../a.c ../b.c\n");
}

#[test]
fn wildcards_take_names_with_a_space() {
    let mut s = with_echo(&["d/a b", "d/a", "d/c", "e e/x y", "e e/z"]);
    s.want("echo d/*", "d/a d/a b d/c\n");
    s.want("echo 'e e'/x* \"e e/\"*", "e e/x y e e/x y e e/z\n");
    s.want("echo 'd/*' d/'a '?", "d/* d/a b\n");
    s.want("rm d/*", "");
    assert_eq!(count(&s, "d"), 0);
    s.want("rm d/*.o", "rm: d/*.o: No such file or directory\n");
}

#[test]
fn wildcards_in_pipelines() {
    let mut s = os(&[("a.txt", "1\n"), ("b.txt", "2\n")]);
    s.want("cat *.txt | cat > all.txt", "");
    assert_eq!(s.root.read("all.txt"), "1\n2\n");
    s.want("cat < a.txt | cat b*.txt", "2\n");
}

/// 20 files in d, so that "rm d/* pad" is exactly `size` characters.
fn fits(size: usize) -> (Session, String) {
    let names: Vec<_> = (0..20).map(|i| format!("file{i:02}")).collect();
    let pad = "p".repeat(size - "rm".len() - 20 * " d/file00".len() - 1);
    (listed(&strs(&names)), format!("rm d/* {pad}"))
}

#[test]
fn wildcards_that_do_not_fit_run_nothing() {
    let (mut s, line) = fits(254);
    assert!(!s.enter(&line).contains("too many"));
    assert_eq!(count(&s, "d"), 0);
    for after in ["", " > out", " | cat > out"] {
        let (mut s, line) = fits(255 - after.len());
        s.want(&format!("{line}{after}"), "too many arguments\n");
        assert!(count(&s, "d") == 20 && !s.root.exists("out"), "{after}");
    }
    // In a later stage it stops the first one too.
    let (mut s, line) = fits(254);
    s.want(&format!("rm d/file00 | {line}"), "too many arguments\n");
    assert_eq!(count(&s, "d"), 20);
}

#[test]
fn wildcards_that_do_not_fit_drop_the_queue() {
    let mut s = queued(&queue(&["rm d/*", "mkdir made"], ""));
    for i in 0..60 {
        s.root.write(&format!("d/file{i:04}"), "");
    }
    assert!(s.enter("./q.asm").contains("too many arguments"));
    assert!(!s.root.exists("made") && count(&s, "d") == 60);
}

/// The command waits beside the queue, so it may be longer than a line of that.
#[test]
fn a_long_line_builds_its_program() {
    let mut s = building(root_with(&[("p.asm", "  RTS\n")]));
    let long = format!("./p.asm {}", "x".repeat(200));
    let stages = "run -l /p.asm\n1/1 asm p.asm 1 bytes\n";
    s.want(&long, &format!("{stages}{long}\n"));
}

/// The names of the kernal and the OS for a program that the machine builds.
const FEW: &str = "KCOUT = $FDED\nPATHPTR = $A0\nPATHPTRH = $A1\nEXITST = $AD\nSYSQUEUE = $D933\n";

/// A shell that builds, with programs that print a letter, one that fails, one
/// that does not build, and a program q that queues these lines.
fn building_queue(lines: &[&str]) -> Session {
    let say = |letter: char| {
        format!("{FEW}* = $0A00\n  LDA #'{letter}'\n  JSR KCOUT\n  LDA #$0D\n  JMP KCOUT\n")
    };
    let q = queue(lines, "").replace(NAMES, FEW);
    let (a, b) = (say('A'), say('B'));
    let s = building(root_with(&[
        ("a.asm", &*a),
        ("b.asm", &b),
        ("bad.asm", "  LDA (\n"),
        (
            "fails.asm",
            &format!("{FEW}* = $0A00\n  LDA #3\n  STA EXITST\n  RTS\n"),
        ),
        ("q.asm", &q),
    ]));
    s.root.write("bin/echo", binary_of("examples/bin/echo.asm"));
    s
}

/// What the lines print, without what is echoed and what the build says.
fn printed(got: &str) -> String {
    got.lines()
        .filter(|line| ["A", "B", "one", "two", "0", "1", "3"].contains(line))
        .collect::<Vec<_>>()
        .join(" ")
}

/// What follows a command waits for its build, in the line and in the queue.
#[test]
fn a_queue_waits_for_a_build() {
    for (lines, want) in [
        (&["./a.asm ; echo one"][..], "A one"),
        (&["./a.asm", "echo one"], "A one"),
        (
            &["./a.asm && ./b.asm && echo one", "echo two"],
            "A B one two",
        ),
        (&["echo one ; ./a.asm ; echo two", "./b.asm"], "one A two B"),
        // A build that fails is a command that fails.
        (&["./bad.asm ; echo one", "echo two"], "one two"),
        (&["./bad.asm || echo one", "echo two"], "one two"),
        (&["./bad.asm && echo one", "echo two"], ""),
        (&["./bad.asm", "echo two"], ""),
        (&["./fails.asm ; echo $?"], "3"),
    ] {
        let got = building_queue(lines).enter("./q.asm");
        assert_eq!(printed(&got), want, "{lines:?}: {got}");
    }
}

/// The build does not change the status that the command sees.
#[test]
fn a_built_command_sees_the_status_before_it() {
    let echo = program("echo");
    for line in [
        "./fails.asm ; ./say.asm $?",
        "./fails.asm || ./say.asm $?",
        "./fails.asm ; echo x | ./say.asm $?",
    ] {
        let mut s = building_queue(&[]);
        s.root.write("say.asm", &*echo);
        let got = s.enter(line);
        assert_eq!(printed(&got), "3", "{line}: {got}");
    }
    let mut s = building_queue(&["./fails.asm ; ./say.asm $?"]);
    s.root.write("say.asm", &*echo);
    let got = s.enter("./q.asm");
    assert_eq!(printed(&got), "3", "{got}");
}

/// 13 lines and the three of a build are as many as the queue has.
#[test]
fn a_build_needs_room_in_the_queue() {
    for (after, want) in [(13, true), (14, false)] {
        let mut lines = vec!["./a.asm"];
        lines.extend(vec!["echo one"; after]);
        let got = building_queue(&lines).enter("./q.asm");
        assert_eq!(got.contains("too many commands"), !want, "{got}");
        assert_eq!(got.matches("\none\n").count(), if want { after } else { 0 });
    }
}

/// Ctrl+C in a build ends the line and the queue with it.
#[test]
fn a_stopped_build_ends_the_queue() {
    let mut s = building_queue(&["./frames.asm ; echo one", "echo two"]);
    s.root.write("frames.asm", FRAMES);
    s.enter("./q.asm");
    let got = s.keys("\x03");
    assert_eq!(printed(&got), "", "{got}");
    s.want("echo ok", "ok\n");
}

/// After the build it runs as it was typed, and its arguments are not expanded
/// or split again (ADR 0156, ADR 0165).
#[test]
fn a_line_that_builds_keeps_its_arguments() {
    let echo = program("echo");
    let root = root_with(&[("p.asm", &*echo), ("q r.asm", &*echo), ("a", "")]);
    let mut s = building(root);
    s.enter("X='$Y  *'");
    for (line, want) in [
        ("./p.asm '*' \"it's\" '$X' ? c", "* it's $X a c"),
        ("./p.asm $X '|' ';'", "$Y  * | ;"),
        ("'./q r.asm' 1", "1"),
    ] {
        for image in ["p.img", "q r.img"] {
            let _ = std::fs::remove_file(s.root.join(image));
        }
        let got = s.enter(line);
        assert!(got.contains("run -l "), "{got}");
        assert!(got.ends_with(&format!("\n{want}\n/$ ")), "{got}");
    }
}

/// A shell that builds sources in the machine.
fn building(root: six_testroot::Root) -> Session {
    for name in ["run", "cc", "asm"] {
        root.copy(&format!("examples/bin/{name}"), &format!("bin/{name}"));
    }
    let mut fs = mount(root.path());
    fs.native_build = true;
    let out = output();
    let options = Options {
        fs: Some(fs),
        start: Some(SHELL),
        ..Options::default()
    };
    let h = Host::new(Computer::new(), out.clone(), options);
    let mut s = Session { h, out, root };
    s.keys("");
    s
}

#[test]
fn a_redirect_takes_no_wildcard() {
    let mut s = os(&[("a", "1")]);
    let programs = count(&s, "bin");
    for line in ["ls > *.txt", "cat < ?", "cat a | cat > *", "ls > bin/?"] {
        s.want(line, "misplaced wildcard\n");
    }
    assert_eq!((count(&s, "."), count(&s, "bin")), (2, programs));
}

#[test]
fn ls_takes_several_paths() {
    let long = "n".repeat(39);
    let mut s = os(&[
        ("a.asm", "1"),
        ("b.asm", "22"),
        ("z", ""),
        ("d/x", ""),
        ("d/y", ""),
        ("e/", ""),
        (&long, ""),
    ]);
    for (line, want) in [
        ("ls *.asm", "a.asm  b.asm\n"),
        ("ls d z", "z\nd:\nx  y\n"),
        (
            "ls d nope z e",
            "z\nd:\nx  y\nls: nope: No such file or directory\ne:\n",
        ),
        (
            "ls nope d",
            "ls: nope: No such file or directory\nd:\nx  y\n",
        ),
        ("ls -l a.asm b.asm", "-        1 a.asm\n-        2 b.asm\n"),
        (
            "ls a.asm -l d",
            "-        1 a.asm\nd:\n-        0 x\n-        0 y\n",
        ),
        ("ls *.asm | cat", "a.asm\nb.asm\n"),
        ("ls a.asm d | cat", "a.asm\nd:\nx\ny\n"),
        (
            &format!("ls a.asm {long} d"),
            &format!("a.asm\n{long}\nd:\nx  y\n"),
        ),
        ("ls d d d d d d", &"d:\nx  y\n".repeat(6)),
    ] {
        s.want(line, want);
    }
}

#[test]
fn cat_refuses_its_own_output() {
    let b = "abcdefg\n".repeat(1250);
    let mut s = os(&[("a", "1\n"), ("b", &b)]);
    s.want("cat b a > a", "");
    assert_eq!(s.root.read("a"), b + "cat: a: File is the output\n");
    s.want("cat a | rm b", "");
}

/// Writes every byte of $C800-$CFFF, where the second part of the shell runs.
const FILLS: &str = "\
* = $0A00
  LDX #0
  LDA #2
page:
  STA $C800,X
  INX
  BNE page
  INC page+2
  LDY page+2
  CPY #$D0
  BNE page
";

#[test]
fn the_shell_survives_a_program_that_uses_its_second_part() {
    let mut s = os(&[
        ("a.asm", "x"),
        ("b.txt", "x"),
        ("bin/fill.asm", &format!("{FILLS}  RTS\n")),
        ("bin/crash.asm", &format!("{FILLS}  .byte 2\n")),
    ]);
    let part = s.bytes(0xc800, 0x800).to_vec();
    assert!(part == s.text_bank()[0x1700..0x1f00], "stashed at boot");
    s.want("fill", "");
    assert!(part == s.bytes(0xc800, 0x800), "back at the prompt");
    s.want("ls *.asm", "a.asm\n");
    assert!(s.enter("crash").contains("(unknown)"));
    s.want("ls *.txt", "b.txt\n");
    s.want("fill | ls *.txt", "b.txt\n");
    s.want("rm b.txt", "");
    s.want("mkdir d", "");
    s.want("mv a.asm d", "");
    s.want("ls d", "a.asm\n");
}

/// The row of the cursor, which is the line that is being typed.
fn typed(s: &Session) -> String {
    s.row(usize::from(s.memory(0x25)))
}

const LEFT: &str = "\x1b[D";
const RIGHT: &str = "\x1b[C";
const UP: &str = "\x1b[A";
const DOWN: &str = "\x1b[B";
const HOME: &str = "\x1b[H";
const END: &str = "\x1b[F";

#[test]
fn tab_completes_names() {
    let mut s = os(&[
        ("notes.txt", "n\n"),
        ("src/asm/a.asm", "x"),
        (".hidden", "h"),
        ("two words", "w"),
        ("bin/snake.c", "x"),
        ("bin/sound.wav", "x"),
        ("bin/data", "\x00\x0a\x60"),
        ("same", "x"),
        ("same.c", "x"),
    ]);
    for (keys, want) in [
        ("cat no\t", "/$ cat notes.txt"),
        ("cat s\tr\t\t\t", "/$ cat src/asm/a.asm"),
        ("cat ./src/a\t", "/$ cat ./src/asm/"),
        ("cat /bin/sn\t", "/$ cat /bin/snake.c"),
        ("cat .h\t", "/$ cat .hidden"),
        ("cat tw\tx", "/$ cat twx"),
        ("cat zz\tx", "/$ cat zzx"),
        ("cat nope/\tx", "/$ cat nope/x"),
        ("cat notes.txt/\tx", "/$ cat notes.txt/x"),
        ("sn\tx", "/$ snake x"),
        ("mk\tx", "/$ mkdir x"),
        ("da\tx", "/$ data x"),
        ("so\tx", "/$ sox"),
        ("\tx", "/$ x"),
        ("ls | sn\tx", "/$ ls | snake x"),
        ("sa\tx", "/$ sax"),
        ("./sa\tx", "/$ ./samex"),
    ] {
        s.keys(keys);
        assert_eq!(typed(&s), want, "{keys:?}");
        s.keys("\x7f".repeat(40).as_str());
        assert_eq!(typed(&s), "/$");
    }
    s.keys("cat not/x");
    s.keys(&format!("{LEFT}{LEFT}\t"));
    assert_eq!(typed(&s), "/$ cat notes.txt /x");
    s.keys("\r");
    assert!(s.keys("cat no\t\r").ends_with("n\n/$ "));
}

#[test]
fn tab_shows_the_choices() {
    let long = "a-name-of-more-than-thirty-eight-characters";
    let mut s = os(&[("a1", "x"), ("a2/", ""), (long, "x"), ("bin/sleep", "x")]);
    let got = s.keys("cat a\t");
    let cut = &long[..38];
    assert!(got.contains("a1"), "{got:?}");
    assert!(got.contains("a2/"), "{got:?}");
    assert!(got.contains(cut) && !got.contains(long), "{got:?}");
    assert!(got.ends_with("\n/$ cat a"), "{got:?}");
    assert_eq!(typed(&s), "/$ cat a");
    s.keys("1\r");
    let got = s.keys("s\t");
    assert_eq!(got.matches("sh").count(), 1, "{got:?}");
    assert!(got.contains("sleep"), "{got:?}");
    // The cursor stays inside the line.
    s.keys(&format!("\x7fcat a zz{LEFT}{LEFT}{LEFT}\t1"));
    assert_eq!(typed(&s), "/$ cat a1 zz");
}

#[test]
fn append() {
    let mut s = os(&[("a", "1\n"), ("b", "2\n")]);
    s.want("cat a >> n", "");
    s.want("cat b >> n", "");
    assert_eq!(s.root.read("n"), "1\n2\n");
    s.want("cat a | cat >> n", "");
    assert_eq!(s.root.read("n"), "1\n2\n1\n");
    s.want("cat b > n", "");
    assert_eq!(s.root.read("n"), "2\n");
    s.want("cat >>", "missing file after >\n");
    s.want("cat a >> n > n", "too many redirects\n");
    s.want("cat a >> n | cat", "misplaced redirect\n");
    s.want("cat a >> bin", "bin: Is a directory\n");
    s.want("cat a >> n*", "misplaced wildcard\n");
    s.want("cat a>>n", "cat: a>>n: No such file or directory\n");
}

#[test]
fn variables() {
    let mut s = with_echo(&["d/a.txt", "d/b.txt"]);
    s.want("D=d", "");
    s.want("echo $D/x $D.$D $D_ 5$ $ $$ $NONE.", "d/x d.d  5$ $ $$ .\n");
    s.want("ls $D/*.txt", "d/a.txt  d/b.txt\n");
    s.want("E=$D/a.txt", "");
    s.want("echo $E", "d/a.txt\n");
    s.want("D=other_1", "");
    s.want("echo $D $E", "other_1 d/a.txt\n");
    s.want("  _x9=y  ", "");
    s.want("echo $_x9", "y\n");
    s.want("D=", "");
    s.want("echo $D.$E", ".d/a.txt\n");
    s.want("1x=2", "1x=2: command not found\n");
    s.want("a=b c", "a=b: command not found\n");
    s.want("echo a=b", "a=b\n");
    s.want("O=out", "");
    s.want("echo hi > $O", "");
    assert_eq!(s.root.read("out"), "hi\n");
}

#[test]
fn variables_that_do_not_fit() {
    let mut s = with_echo(&[]);
    let value = "v".repeat(120);
    s.want(&format!("A={value}"), "");
    s.want("Z=1", "");
    s.want(&format!("B={value}"), "");
    s.want(&format!("C={value}"), "no room for variables\n");
    s.want("echo $Z$C.", "1.\n");
    s.want("echo $B", &format!("{value}\n"));
    s.want("echo $A $A $A", "too many arguments\n");
    s.want("A=", "");
    s.want(&format!("C={value}"), "");
    s.want("echo $A$C", &format!("{value}\n"));
}

#[test]
fn scripts() {
    let mut s = os(&[
        (
            "go",
            "# a test\nmkdir d\r\n\n  cat nope # no\ncd d # there\ncat ../a",
        ),
        ("a", "1#1 #\n"),
        ("quit", "cat a\nexit\ncat a\n"),
        ("twice", "sh quit\ncat a > b\nsh quit"),
        ("loop", "sh loop\ncat a\n"),
        ("empty", ""),
        ("var", "X=a\ncat $X*\n"),
        ("d2/", ""),
    ]);
    let one = "1#1 #\n";
    s.want("sh quit", one);
    s.want("sh twice", &format!("{one}{one}"));
    assert_eq!(s.root.read("b"), one);
    s.want("sh empty", "");
    s.want("sh var", one);
    s.want("cat $X", one);
    s.want("sh", "sh: missing operand\n");
    s.want("sh nope", "sh: nope: No such file or directory\n");
    s.want("sh bin", "sh: bin: Is a directory\n");
    let end = one.repeat(4);
    s.want("sh loop", &format!("sh: loop: Too many open files\n{end}"));
    s.want_at(
        "/d",
        "sh go",
        &format!("cat: nope: No such file or directory\n{one}"),
    );
    s.want_at("/d", "sh ../quit", "cat: a: No such file or directory\n");
}

/// Sets the exit status to 3.
const FAILS: &str = "* = $A000\n  LDA #3\n  STA $AD\n  RTS\n";

#[test]
fn the_exit_status() {
    let mut s = with_files(&[
        ("bin/fails.asm", FAILS),
        ("bin/bad.asm", "* = $F000\nRTS\n"),
        ("a", "x\n"),
    ]);
    s.want("echo $?", "0\n");
    s.want("fails", "");
    s.want("", "");
    s.want("   ", "");
    s.want("echo $? a$?b", "3 a3b\n");
    s.want("echo $?", "0\n");
    for (line, status) in [
        ("nosuch", 127),
        ("./nosuch", 127),
        ("bad", 126),
        ("./bin", 126),
        ("cd nope", 1),
        ("cd /", 0),
        ("cat nope", 1),
        ("cat >", 1),
        ("cat < nope", 1),
        ("cat a > n*", 1),
        ("fails | cat", 0),
        ("cat a | fails", 3),
        ("nosuch | cat", 127),
        ("sh", 1),
        ("sh nope", 1),
        ("mon nope", 1),
    ] {
        s.enter(line);
        s.want("echo $?", &format!("{status}\n"));
        s.enter("fails");
        s.enter(line);
        s.want("echo $?", &format!("{status}\n"));
    }
    s.enter("fails");
    s.want("X=$?", "");
    s.want("echo $X $?", "3 0\n");
    s.want(&format!("V={}", "v".repeat(230)), "");
    s.want(&format!("W={}", "v".repeat(230)), "no room for variables\n");
    s.want("echo $?", "1\n");
}

#[test]
fn the_exit_status_in_decimal() {
    let mut s = with_echo(&[]);
    for status in [1, 9, 10, 99, 100, 109, 200, 255] {
        let program = FAILS.replace("#3", &format!("#{status}"));
        s.root.write("bin/fails.asm", program);
        s.enter("fails");
        s.want("echo $?", &format!("{status}\n"));
    }
}

#[test]
fn a_stopped_program_has_a_status() {
    let mut s = with_files(&[("bin/frames.asm", FRAMES)]);
    s.root.write("bin/crash", b"\x00\xa0\xea\x02");
    s.enter("frames");
    s.keys("\x03");
    s.want("echo $?", "130\n");
    s.enter("crash");
    s.want("echo $?", "132\n");
}

#[test]
fn a_stopped_program_ends_the_queue() {
    let q = queue(&["frames", "echo two"], "");
    let r = queue(&["crash", "echo two"], "");
    let mut s = with_files(&[("bin/frames.asm", FRAMES), ("q.asm", &q), ("r.asm", &r)]);
    s.root.write("bin/crash", b"\x00\xa0\xea\x02");
    s.enter("./q.asm");
    s.keys("\x03");
    s.want("echo ok", "ok\n");
    s.enter("./r.asm");
    s.want("echo ok", "ok\n");
}

#[test]
fn the_exit_status_of_scripts_and_queues() {
    let long = format!("echo {}\n", "x".repeat(255));
    let q = queue(&["echo one", "nosuch", "echo two"], "");
    let mut s = with_files(&[
        ("bin/fails.asm", FAILS),
        ("last", "echo $?\nfails\n\n# end\n"),
        ("quit", "nosuch\nexit\necho no\n"),
        ("both", "sh last\necho $?\n"),
        ("gone", "rm gone\n"),
        ("empty", ""),
        ("long", &long),
        ("q.asm", &q),
    ]);
    s.enter("nosuch");
    s.want("sh last", "0\n");
    s.want("echo $?", "3\n");
    s.enter("sh quit");
    s.want("echo $?", "127\n");
    s.want("sh both", "0\n3\n");
    s.enter("fails");
    s.want("sh empty", "");
    s.want("echo $?", "0\n");
    s.want("sh long", "line too long\n");
    s.want("echo $?", "1\n");
    s.enter("sh gone");
    s.want("echo $?", "1\n");
    s.enter("./q.asm");
    s.want("echo $?", "127\n");
}

#[test]
fn the_arguments_of_a_script() {
    let mut s = with_files(&[
        ("go", "echo $0 $# $2 $1 $3. $* $10\n"),
        ("all", "echo $#:$@\necho $9$8.\n"),
        ("count", "echo $#\n"),
        ("d/a.txt", ""),
        ("d/b.txt", ""),
        ("one", "cat $1\ncat < $1 > $2\n"),
        ("text", "t\n"),
    ]);
    s.want("sh go a b", "go 2 b a . a b a0\n");
    s.want("sh ./go", "./go 0   .  0\n");
    s.want(
        "sh all  1 2   3 4 5 6 7 8 9 ten ",
        "10:1 2 3 4 5 6 7 8 9 ten\n98.\n",
    );
    s.want("sh count d/*.txt", "2\n");
    s.want("sh one text out", "t\n");
    assert_eq!(s.root.read("out"), "t\n");
    s.want(&format!("sh count{}", " a".repeat(122)), "122\n");
    s.want("echo $0 $#$1$*$@$9.", "sh 0.\n");
}

#[test]
fn each_script_has_its_own_arguments() {
    let mut s = with_files(&[
        ("a", "sh b $1 2\necho $0 $*\n"),
        ("b", "sh c $* 3\necho $0 $*\n"),
        ("c", "sh d $* 4\necho $0 $*\n"),
        ("d", "echo $0 $*\n"),
    ]);
    s.want("sh a 1", "d 1 2 3 4\nc 1 2 3\nb 1 2\na 1\n");
    s.want("echo $0$1", "sh\n");
}

#[test]
fn the_last_word() {
    let q = queue(&["echo one"], "");
    let mut s = with_files(&[
        ("a.txt", "1\n"),
        ("b.txt", "2\n"),
        ("bin/q.asm", &q),
        ("go", "echo $_\necho $1 z\necho $_\n"),
    ]);
    s.want("echo $_.", ".\n");
    s.want("cat a.txt", "1\n");
    s.want("", "");
    s.want("X=5", "");
    s.want("cat $_ $_", "1\n1\n");
    s.want("cat *.txt > all", "");
    s.want("echo $_", "b.txt\n");
    s.want("cat a.txt | cat", "1\n");
    s.want("echo $_", "cat\n");
    s.want("q x", "echo one\none\n");
    s.want("echo $_", "x\n");
    s.want("nosuch y", "nosuch: command not found\n");
    s.want("echo $_", "y\n");
    s.want("_x9=v", "");
    s.want("echo $_x9 $_.", "v y.\n");
    s.want("sh go w", "w\nw z\nz\n");
}

#[test]
fn no_background_job_and_plain_dollars() {
    let mut s = with_echo(&[]);
    s.want("echo a$!b $!.", "ab .\n");
    s.want("echo $$ $. $- $% $", "$$ $. $- $% $\n");
}

#[test]
fn a_script_of_many_lines_runs_programs() {
    let mut lines: String = (0..100).map(|n| format!("echo line {n}\n")).collect();
    lines += &format!("echo {}\n", "x".repeat(240));
    let want = lines.replace("echo ", "");
    let mut s = with_echo(&[]);
    s.root.write("go", &lines);
    s.want("sh go", &want);
    s.root.write(
        "long",
        format!("echo a\necho {}\necho b\n", "x".repeat(250)),
    );
    s.want("sh long", "a\nline too long\n");
}

#[test]
fn a_stopped_program_ends_the_scripts() {
    let mut s = os(&[
        ("bin/frames.asm", FRAMES),
        ("a", "1\n"),
        ("in", "frames\ncat a\n"),
        ("out", "sh in\ncat a\n"),
    ]);
    s.enter("sh out");
    assert_eq!(s.keys("\x03"), "frames: interrupted\n/$ ");
    s.want("cat a", "1\n");
}

#[test]
fn editing_inside_the_line() {
    let mut s = with_echo(&[]);
    for (keys, want) in [
        (format!("echo ac{LEFT}b\r"), "abc\n"),
        (format!("cho x{HOME}e{END}y\r"), "xy\n"),
        (format!("echo abc{LEFT}\x7f\r"), "ac\n"),
        (
            format!("echo ab{LEFT}{LEFT}{RIGHT}{RIGHT}{RIGHT}c\r"),
            "abc\n",
        ),
        (format!("{LEFT}\x7fecho a{HOME}{LEFT}\x7f\r"), "a\n"),
        ("echo a\x01\x05b\r".into(), "ab\n"),
    ] {
        let got = s.keys(&keys);
        assert!(got.ends_with(&format!("\n{want}/$ ")), "{keys:?} {got:?}");
    }
    // Over the edge of the row, and at the bottom of the screen.
    let x = "x".repeat(100);
    let got = s.keys(&format!("echo {x}{}ab\x7f\r", LEFT.repeat(60)));
    assert!(got.ends_with(&format!("\n{}a{}\n/$ ", &x[..40], &x[..60])));
    s.keys(&format!("echo {x}{}ab", LEFT.repeat(60)));
    let row = usize::from(s.memory(0x25));
    let shown = s.row(row - 1) + &s.row(row);
    let line = format!("/$ echo {}ab{}", &x[..40], &x[..60]);
    assert!(shown == line || s.row(row) + &s.row(row + 1) == line);
    s.keys("\r");
    // 254 characters is all a line holds.
    s.keys(&"y".repeat(260));
    s.keys(&format!("{HOME}z\x7f\x7f"));
    assert_eq!(s.memory(0x02fd), b'y');
}

#[test]
fn history() {
    let mut s = with_echo(&[]);
    s.enter("echo a");
    s.enter("echo bcd");
    s.enter("echo bcd");
    s.enter("");
    s.keys("dra");
    for (key, want) in [
        (UP, "/$ echo bcd"),
        (UP, "/$ echo a"),
        (UP, "/$ echo a"),
        (DOWN, "/$ echo bcd"),
        (DOWN, "/$ dra"),
        (DOWN, "/$ dra"),
    ] {
        s.keys(key);
        assert_eq!(typed(&s), want);
    }
    assert!(s.keys(&format!("{UP}{UP}x\r")).ends_with("\nax\n/$ "));
    for n in 0..9 {
        s.enter(&format!("echo {n}"));
    }
    s.keys(&UP.repeat(12));
    assert_eq!(typed(&s), "/$ echo 1");
    s.keys("\r");
    let long = format!("echo {}", "l".repeat(123));
    s.enter(&long);
    s.keys(UP);
    assert_eq!(typed(&s), "/$ echo 1");
    s.keys("\r");
    s.enter(&long[..127]);
    s.keys(UP);
    assert!(s.keys("\r").ends_with(&format!("\n{}\n/$ ", &long[5..127])));
}

#[test]
fn typed_text_has_no_history() {
    let mut s = os::<&str>(&[]);
    s.enter("cat > n");
    s.keys(&format!("ab{LEFT}{UP}{DOWN}x\r\ty\r\x04"));
    assert_eq!(s.root.read("n"), "axb\n    y\n");
    s.keys(UP);
    assert_eq!(typed(&s), "/$ cat > n");
}

#[test]
fn quotes() {
    let mut s = with_files(&[
        ("a b", "1\n"),
        ("c", "2\n"),
        ("d d/x y", "3\n"),
        ("r s.asm", "* = $A000\n  LDA #$52\n  JMP $FDED\n"),
    ]);
    for (line, want) in [
        ("cat 'a b'", "1\n"),
        ("cat \"a b\" c", "1\n2\n"),
        ("c'a't a' 'b", "1\n"),
        (
            "echo '$X *' \"<\" 'say \"hi\"' \"it's\"",
            "$X * < say \"hi\" it's\n",
        ),
        ("echo 'a  b'  c", "a  b  c\n"),
        ("echo '|' \"&&\" ';' '||' '>' '>>' x", "| && ; || > >> x\n"),
        ("echo ''", "\n"),
        ("echo a'' ''b", "a b\n"),
        ("cat < 'a b' > 'o t'", ""),
        ("cat 'o t' | cat", "1\n"),
        ("./'r s.asm'", "R\n"),
        ("nosuch' 'x", "nosuch x: command not found\n"),
        ("cat 'n n'", "cat: n n: No such file or directory\n"),
        ("echo it's", "missing '\n"),
        ("echo $?", "1\n"),
        ("echo \"it's", "missing \"\n"),
        ("ls > '*'", ""),
        ("rm '*' 'o t'", ""),
    ] {
        s.want(line, want);
    }
    assert!(s.root.exists("a b") && !s.root.exists("o t") && !s.root.exists("*"));
    s.want_at("/d d", "cd 'd d'", "");
    s.want_at("/d d", "echo \"$?\" *", "0 x y\n");
    s.want("cd ..", "");
    s.want("cat 'a b'", "1\n");
    s.want("cat \"$_\" $_", "1\n1\n");
    // 254 characters, with and without quotes.
    let x = "x".repeat(247);
    s.want(&format!("echo '{x}'"), &format!("{x}\n"));
}

#[test]
fn quotes_and_variables() {
    let mut s = with_echo(&["a", "a b"]);
    for (line, want) in [
        ("X='p  q'", ""),
        ("echo $X \"$X.\" '$X'", "p  q p  q. $X\n"),
        ("X=*", ""),
        ("echo \"$X\"", "*\n"),
        ("echo $X", "a a b bin\n"),
        ("X='*'", ""),
        ("echo $X", "*\n"),
        ("F='a b'", ""),
        ("cat $F", ""),
        ("echo 5\"$\" \"$ $$ $%\" \"$NONE\".", "5$ $ $$ $% .\n"),
        ("Y=\"$F c\"", ""),
        ("echo $Y", "a b c\n"),
        ("Z=a 'b'", "Z=a: command not found\n"),
    ] {
        s.want(line, want);
    }
}

#[test]
fn quotes_in_scripts() {
    let mut s = with_files(&[
        ("go", "echo $# $1 \"$2\" # it's\necho 'a # b' \"#\" c#d\n"),
        (
            "on",
            "sh n \"$@\"\nsh n \"$*\"\nsh n $*\nsh n $@\nsh n '$@'\n",
        ),
        ("n", "echo $#:$1\n"),
        ("s s", "echo $0\n"),
        ("bad", "echo it's\necho on\n"),
        ("a b", "1\n"),
        ("show", "cat \"$1\"\ncat $1\n"),
    ]);
    s.want("sh go 'x y' z", "2 x y z\na # b # c#d\n");
    s.want("sh on 'a b' c", "2:a b\n1:a b c\n2:a b\n2:a b\n1:$@\n");
    s.want("sh on '*' '$X'", "2:*\n1:* $X\n2:*\n2:*\n1:$@\n");
    s.want("sh 's s'", "s s\n");
    s.want("sh bad", "missing '\non\n");
    s.want("sh show 'a b'", "1\n1\n");
    s.want("echo # it", "# it\n");
}

#[test]
fn quotes_in_queued_lines() {
    let mut s = queued(&queue(&["echo 'a  *'", "echo it's", "echo no"], ""));
    s.want("./q.asm", "echo 'a  *'\na  *\necho it's\nmissing '\n");
}

const MISSING: &str = "nosuch: command not found\n";

#[test]
fn lists() {
    let mut s = with_files(&[("a", "1\n"), ("d/x", ""), ("bin/fails.asm", FAILS)]);
    for (line, want) in [
        ("cat a && echo y", "1\ny\n"),
        ("nosuch && echo y", MISSING),
        ("nosuch || echo y", &format!("{MISSING}y\n")),
        ("nosuch && echo a || echo b", &format!("{MISSING}b\n")),
        ("cat a || echo a && echo b", "1\nb\n"),
        ("cat a || echo a || echo b", "1\n"),
        ("fails && echo a && echo b ; echo $?", "3\n"),
        ("fails || fails || echo $?", "3\n"),
        ("echo a ; echo b;c ;", "a\nb;c\n"),
        ("echo a & b &&& c", "a & b &&& c\n"),
        ("echo a ; echo $_", "a\na\n"),
        ("A=1 ; echo $A && A=2 && echo $A", "1\n2\n"),
        ("cat a | cat > o && cat < o | cat", "1\n"),
        ("cat a | fails || echo c", "c\n"),
        (
            "cd nope || echo d",
            "cd: nope: No such file or directory\nd\n",
        ),
        ("echo '&&' \";\" && echo '||'", "&& ;\n||\n"),
        ("X='a && b' ; echo $X", "a && b\n"),
        ("&& a", "missing command near &&\n"),
        ("echo a &&", "missing command near &&\n"),
        ("echo a ||  ", "missing command near ||\n"),
        ("; echo a", "missing command near ;\n"),
        ("echo a ; ; echo b", "a\nmissing command near ;\n"),
        ("echo a && || b", "a\nmissing command near ||\n"),
        ("echo $?", "1\n"),
        ("ls | && a", "missing command near |\n"),
        ("ls > ; echo b", "missing file after >\nb\n"),
        ("echo a | ; echo b", "missing command near |\nb\n"),
    ] {
        s.want(line, want);
    }
    s.want_at("/d", "cd d ; echo *", "x\n");
    let long = "y".repeat(240);
    s.want(&format!("echo {long} ; cd .."), &format!("{long}\n"));
}

#[test]
fn lists_and_scripts() {
    let mut s = with_files(&[
        (
            "in",
            "echo in ; nosuch || echo or\nexit ; echo no\necho no\n",
        ),
        (
            "out",
            "sh in && echo a\nsh in ; echo b ; sh last || echo $?\n",
        ),
        ("last", "fails\n"),
        ("bin/fails.asm", FAILS),
        ("bin/frames.asm", FRAMES),
        ("stop", "frames ; echo no\necho no\n"),
        ("bad", "echo it's ; echo no\necho on\n"),
        ("empty", ""),
    ]);
    let inner = format!("in\n{MISSING}or\n");
    s.want("sh in ; echo after", &format!("{inner}after\n"));
    s.want("sh out && echo c", &format!("{inner}a\n{inner}b\n3\nc\n"));
    s.want("sh bad && echo z", "missing '\non\nz\n");
    s.want("sh empty ; echo z", "z\n");
    s.want(
        "sh nope || echo z",
        "sh: nope: No such file or directory\nz\n",
    );
    s.enter("sh stop ; echo no");
    assert_eq!(s.keys("\x03"), "frames: interrupted\n/$ ");
    s.want("echo ok", "ok\n");
    s.enter("frames ; echo no");
    assert_eq!(s.keys("\x03"), "frames: interrupted\n/$ ");
    s.want("", "");
}

#[test]
fn lists_and_the_queue() {
    let run = |lines: &[&str], line: &str| queued(&queue(lines, "")).enter(line);
    let after = |got: String, line: &str| got.strip_prefix(line).unwrap().to_owned();
    for (lines, line, want) in [
        (&["echo a"][..], "./q.asm && echo z", "echo a\na\nz\n"),
        (
            &["nosuch"],
            "./q.asm && echo z || echo y",
            "nosuch\nnosuch: command not found\ny\n",
        ),
        (
            &["nosuch || echo b && echo c", "echo d"],
            "./q.asm ; echo z",
            "nosuch || echo b && echo c\nnosuch: command not found\nb\nc\necho d\nd\nz\n",
        ),
        (
            &["nosuch && echo b", "echo d"],
            "./q.asm ; echo z",
            "nosuch && echo b\nnosuch: command not found\nz\n",
        ),
        (
            &["echo a || echo b", "echo d"],
            "./q.asm",
            "echo a || echo b\na\necho d\nd\n",
        ),
    ] {
        assert_eq!(after(run(lines, line), line), format!("\n{want}/$ "));
    }
}

/// A program may use $C800 to $CFFF, where the shell's second part is.
#[test]
fn a_list_survives_its_programs() {
    let fill = "* = $0A00\n  LDX #0\n  LDA #$02\nl:\n  STA $0300,X\n  STA $0700,X\n  STA $C800,X\n  STA $C900,X\n  STA $CA00,X\n  STA $CB00,X\n  STA $CC00,X\n  STA $CD00,X\n  STA $CE00,X\n  STA $CF00,X\n  INX\n  BNE l\n  RTS\n";
    let mut s = with_files(&[
        ("bin/fill.asm", fill),
        ("go", "fill && echo a ; fill ; echo 'b  c'\n"),
    ]);
    s.want("fill ; echo a && fill && echo b", "a\nb\n");
    s.want("sh go || echo no ; echo d", "a\nb  c\nd\n");
}

#[test]
fn tab_keeps_the_memory_of_programs() {
    let mut s = os(&[("notes.txt", "n\n")]);
    let left: Vec<u8> = (0..0x300).map(|n| (n * 7) as u8).collect();
    s.poke(0xb800, &left);
    s.keys("cat no\t");
    assert_eq!(typed(&s), "/$ cat notes.txt");
    assert_eq!(s.bytes(0xb800, 0x300), left);
}

#[test]
fn a_command_keeps_the_memory_of_programs() {
    let mut s = with_blocks(&[]);
    let left: Vec<u8> = (0..0x700).map(|n| (n * 7) as u8).collect();
    s.poke(0xb400, &left);
    s.want("if works ; then works ; fi", "");
    assert_eq!(s.bytes(0xb400, 0x700), left);
}

/// `fails` ends with 3, and `works` with 0.
fn with_blocks(files: &[(&str, &str)]) -> Session {
    let mut all = vec![
        ("bin/fails.asm", FAILS),
        ("bin/works.asm", "* = $0A00\n  RTS\n"),
    ];
    all.extend(files);
    with_files(&all)
}

#[test]
fn if_takes_one_branch() {
    let choose = "if $1 ; then\n  echo a\nelif $2 ; then echo b\nelse\n  if $3 ; then echo c ; else echo d ; fi\nfi\necho end\n";
    let mut s = with_blocks(&[("go", choose)]);
    for (args, want) in [
        ("works works works", "a"),
        ("works fails fails", "a"),
        ("fails works fails", "b"),
        ("fails fails works", "c"),
        ("fails fails fails", "d"),
    ] {
        s.want(&format!("sh go {args}"), &format!("{want}\nend\n"));
    }
}

#[test]
fn if_on_one_line() {
    let mut s = with_blocks(&[]);
    s.want(
        "if works ; then echo a ; else echo b ; fi ; echo c",
        "a\nc\n",
    );
    s.want(
        "if fails ; then echo a ; else echo b ; fi ; echo c",
        "b\nc\n",
    );
    s.want("if works && fails ; then echo a ; fi", "");
    s.want("echo $?", "0\n");
    s.want("if works && works ; then fails ; fi", "");
    s.want("echo $?", "3\n");
    s.want("if fails || works ; then echo a | cat ; fi", "a\n");
    s.want("if fails ; works ; then echo a ; fi", "a\n");
    s.want("echo if ; echo then fi", "if\nthen fi\n");
    s.want("iffy", "iffy: command not found\n");
}

/// What is passed over is not run, and its blocks are counted.
#[test]
fn a_branch_that_is_not_taken_does_nothing() {
    let body = "if fails ; then\n  if works ; then echo 1 ; else echo 2 ; fi\n  for f in a b ; do\n    echo $f\n  done\n  X=1\n  echo $nosuch > out\n  exit\nelse if works ; then echo 3 ; fi ; fi\necho $X.\n";
    let mut s = with_blocks(&[("go", body)]);
    s.want("sh go", "3\n.\n");
    assert!(!s.root.join("out").exists());
}

#[test]
fn for_goes_through_words() {
    let mut s = with_blocks(&[
        ("d/a.txt", ""),
        ("d/b.txt", ""),
        ("d/c d.txt", ""),
        ("all", "for f in $@ ; do\n  echo -$f-\ndone\necho $f\n"),
        ("quoted", "for f in \"$@\" 'x  y' ; do echo -$f- ; done\n"),
        (
            "two",
            "for a in 1 2\ndo\n  for b in x y ; do echo $a$b\n  done\ndone\n",
        ),
        ("none", "for f in $@ ; do\n  echo no\ndone\necho $?\n"),
    ]);
    s.want("for f in a b ; do echo $f ; done ; echo end", "a\nb\nend\n");
    s.want(
        "for f in d/*.txt ; do echo $f ; done",
        "d/a.txt\nd/b.txt\nd/c d.txt\n",
    );
    s.want("sh all 1 2 3", "-1-\n-2-\n-3-\n3\n");
    s.want("sh quoted 'a b' c", "-a b-\n-c-\n-x  y-\n");
    s.want("sh two", "1x\n1y\n2x\n2y\n");
    s.want("sh none", "0\n");
    s.want("for f in a b ; do fails ; done", "");
    s.want("echo $?", "3\n");
}

#[test]
fn blocks_in_blocks_and_scripts() {
    let mut s = with_blocks(&[
        (
            "out",
            "for a in 1 2 ; do\n  if works ; then\n    sh in $a\n  fi\n  echo out $a\ndone\n",
        ),
        (
            "in",
            "for b in x y ; do\n  if fails ; then echo no ; else echo $1$b ; fi\n  if works ; then exit ; fi\ndone\necho no\n",
        ),
    ]);
    s.want("sh out", "1x\nout 1\n2x\nout 2\n");
    s.want("sh out", "1x\nout 1\n2x\nout 2\n");
    s.want(
        "for a in 1 2 ; do for b in 3 4 ; do for c in 5 ; do echo $a$b$c ; done ; done ; done",
        "135\n145\n235\n245\n",
    );
}

/// The program is built first, by lines of the queue.
#[test]
fn a_program_in_a_loop_overwrites_the_shell() {
    let fill = "* = $0A00\n  LDX #0\n  LDA #$02\nl:\n  STA $0300,X\n  STA $0600,X\n  STA $0700,X\n  STA $B500,X\n  STA $B600,X\n  STA $B700,X\n  STA $CF00,X\n  INX\n  BNE l\n  RTS\n";
    let mut s = with_blocks(&[
        ("bin/fill.asm", fill),
        (
            "go",
            "for f in a b ; do\n  if fill ; then echo $f ; fi\ndone\n",
        ),
    ]);
    s.want("sh go", "a\nb\n");
    s.want("for f in a b ; do fill ; echo $f ; done", "a\nb\n");
}

#[test]
fn what_is_wrong_with_a_block() {
    let mut s = with_blocks(&[
        ("open", "if works ; then\n  echo a\n"),
        ("loop", "for f in a b ; do\n  echo $f\n"),
        ("call", "sh open\necho no\n"),
        ("nodo", "for f in a b\necho $f\ndone\necho no\n"),
    ]);
    for (line, want) in [
        ("fi", "misplaced fi\n"),
        ("then echo a", "misplaced then\n"),
        ("if works ; echo a ; fi ; echo b", "a\nmisplaced fi\n"),
        (
            "if works ; then echo a ; done ; echo b",
            "a\nmisplaced done\n",
        ),
        ("for f in a ; do echo a ; fi", "a\nmisplaced fi\n"),
        ("if works ; then echo a ; fi echo b", "a\nmisplaced fi\n"),
        ("for 1 in a ; do echo a ; done", "misplaced for\n"),
        ("for f a b ; do echo a ; done", "misplaced for\n"),
        ("if works ; then echo a", "a\nmissing fi\n"),
        ("for f in a b ; do echo $f", "a\nmissing done\n"),
        ("sh open", "a\nmissing fi\n"),
        ("sh loop", "a\nmissing done\n"),
        ("sh call", "a\nmissing fi\n"),
        ("sh nodo", "missing do\n"),
    ] {
        s.want(line, want);
        s.want("echo $? ; echo ok", "1\nok\n");
    }
    let deep = format!("{}echo a", "if works ; then ".repeat(9));
    s.want(&deep, "too many commands\n");
    let deep = format!("{}echo a", "for f in a ; do ".repeat(4));
    s.want(&deep, "too many commands\n");
    s.want("echo ok", "ok\n");
}

#[test]
fn ctrl_c_ends_a_loop() {
    let mut s = with_blocks(&[
        ("bin/frames.asm", FRAMES),
        (
            "go",
            "for f in a b ; do\n  if works ; then frames ; fi\ndone\n",
        ),
    ]);
    for line in ["sh go", "for f in a b ; do frames ; done"] {
        s.enter(line);
        assert_eq!(s.keys("\x03"), "frames: interrupted\n/$ ");
        s.want("echo ok", "ok\n");
        s.want("fi", "misplaced fi\n");
    }
}
