//! The editor, examples/bin/vi.asm.

mod common;

use std::fs;
use std::ops::{Deref, DerefMut};
use std::sync::LazyLock;

use common::*;
use six_computer::pad::MOU_LEFT;
use six_monitor::Options;

/// The size of the gap buffer.
const BUFFER: usize = 0x8000;

static VI: LazyLock<Vec<u8>> = LazyLock::new(|| binary_of("examples/bin/vi.asm"));

/// A shell with vi, and with t.asm if there is content.
fn session(content: Option<&[u8]>, options: Options) -> Session {
    let mut files = vec![("bin/vi", &VI[..])];
    files.extend(content.map(|content| ("t.asm", content)));
    os_with(&files, options)
}

/// A session in which vi has t.asm open.
struct Vi(Session);

impl Deref for Vi {
    type Target = Session;

    fn deref(&self) -> &Session {
        &self.0
    }
}

impl DerefMut for Vi {
    fn deref_mut(&mut self) -> &mut Session {
        &mut self.0
    }
}

fn open(content: impl AsRef<[u8]>) -> Vi {
    let mut s = session(Some(content.as_ref()), Options::default());
    s.enter("vi t.asm");
    assert!(s.h.full_screen(), "{:?}", s.output());
    Vi(s)
}

fn open_new() -> Vi {
    let mut s = session(None, Options::default());
    s.enter("vi t.asm");
    Vi(s)
}

/// Lines of different lengths, which end with their numbers.
fn lines(n: usize) -> String {
    (1..=n)
        .map(|i| format!("L{}{i}\n", "x".repeat(i % 7)))
        .collect()
}

impl Vi {
    fn word(&self, addr: usize) -> usize {
        usize::from(self.memory(addr)) | usize::from(self.memory(addr + 1)) << 8
    }

    fn text(&self) -> String {
        let [start, end] = [0x60, 0x62].map(|addr| self.word(addr) - 0x2000);
        let buffer = &self.bank(3)[..BUFFER];
        String::from_utf8([&buffer[..start], &buffer[end..]].concat()).unwrap()
    }

    fn mode(&self) -> u8 {
        self.memory(0x6e)
    }

    fn status(&self) -> String {
        self.row(23)
    }

    /// Types keys and checks the cursor's line and column, from 0.
    #[track_caller]
    fn at(&mut self, keys: &str, line: usize, column: u8) {
        self.keys(keys);
        assert_eq!(
            (self.word(0x68), self.memory(0x6d)),
            (line, column),
            "after {keys:?}"
        );
    }

    /// Types keys and checks the buffer.
    #[track_caller]
    fn gives(&mut self, keys: &str, want: &str) {
        self.keys(keys);
        assert_eq!(self.text(), want, "after {keys:?}");
    }

    /// Types keys and checks the status row.
    #[track_caller]
    fn says(&mut self, keys: &str, want: &str) {
        self.keys(keys);
        assert!(
            self.status().contains(want),
            "{:?}, want {want:?}",
            self.status()
        );
    }

    /// Checks the register: 1 has lines, 2 a part of a line.
    #[track_caller]
    fn register(&self, kind: u8, want: &str) {
        let n = usize::from(self.memory(0x72));
        let got = str::from_utf8(self.bytes(0x0300, n)).unwrap();
        assert_eq!((self.memory(0x73), got), (kind, want));
    }
}

#[test]
fn a_file_is_shown() {
    let mut s = open("LDA #1\nRTS\n");
    assert_eq!([0, 1, 2].map(|r| s.row(r)), ["LDA #1", "RTS", ""]);
    let status = s.status();
    assert!(
        status.starts_with("t.asm") && status.contains("line 1"),
        "{status:?}"
    );
    assert!(!status.contains("[+]"), "{status:?}");
    s.at("", 0, 0);
    assert_eq!(s.mode(), 0);
    // PACKCOL is black on black after a reset; the editor has its own colors.
    let colors = &s.text_bank()[0x0b80..0x1300];
    assert_eq!((colors[0], colors[1], colors[0x77f]), (0x07, 0x70, 0x70));
}

#[test]
fn a_new_file() {
    let mut s = open_new();
    s.says("", "t.asm [new]");
    assert!(!s.root.exists("t.asm"));
    s.gives("", "");
    s.keys(":w\r");
    assert_eq!(s.root.read("t.asm"), "");
    assert!(!s.status().contains("[new]"));
}

#[test]
fn what_does_not_open() {
    let mut s = session(Some(&[b'A'; 40000]), Options::default());
    let got = s.enter("vi t.asm");
    assert!(got.contains("40000") && got.ends_with("/$ "), "{got:?}");
    assert_eq!((s.bank(3)[0x7fff], s.h.computer.load(0x0813)), (0, 0));
    assert!(s.enter("vi bin").contains("vi: bin: Is a directory"));
    assert!(s.enter("vi").contains("vi: missing operand"));
    assert!(!s.h.full_screen());
}

#[test]
fn motions_stay_in_the_text() {
    let mut s = open("LDA #1\nRTS\n");
    for (keys, line, column) in [
        ("$", 0, 5),
        ("j", 1, 2),
        ("j", 1, 2),
        ("k", 0, 2),
        ("0", 0, 0),
        ("h", 0, 0),
        ("lll", 0, 3),
        ("llllllll", 0, 5),
        ("0\x1b[C\x1b[C\x1b[B", 1, 2),
        ("\x1b[D\x1b[A", 0, 1),
    ] {
        s.at(keys, line, column);
    }
}

#[test]
fn jumps_to_lines() {
    let mut s = open(lines(50));
    for (keys, line) in [
        ("G", 49),
        ("gg", 0),
        ("ll:30\r", 29),
        (":999\r", 49),
        (":1\r", 0),
        ("gx", 0),
        (":$\r", 49),
        (":0\r", 0),
        (":$x\r", 0),
    ] {
        s.at(keys, line, 0);
    }
    s.says("", "unknown command");
    let mut s = open(lines(300));
    for (keys, line) in [(":280\r", 279), (":256\r", 255), (":3\r", 2)] {
        s.at(keys, line, 0);
    }
}

#[test]
fn scrolling_down_and_up() {
    let mut s = open(lines(50));
    s.keys(":23\r");
    assert_eq!(s.row(0), "Lx1");
    s.says("j", "line 24");
    assert_eq!((s.row(0).as_str(), s.row(22).as_str()), ("Lxx2", "Lxxx24"));
    s.keys("G");
    assert_eq!(s.row(22), "Lx50");
    s.keys("gg");
    assert_eq!(s.row(0), "Lx1");
}

#[test]
fn scrolling_sideways() {
    let long = "0123456789".repeat(10);
    let mut s = open(format!("{long}\nRTS\n"));
    assert_eq!(s.row(0), long[..80]);
    s.at("$", 0, 99);
    assert_eq!((s.row(0).as_str(), s.row(1).as_str()), (&long[20..], ""));
    s.keys("0");
    assert_eq!(s.row(0), long[..80]);
}

#[test]
fn control_bytes_are_dots() {
    let mut s = open("NOP\r\nA\tB\r\n");
    assert_eq!((s.row(0).as_str(), s.row(1).as_str()), ("NOP", "A.B"));
    s.keys(":w\r");
    assert_eq!(s.root.read("t.asm"), "NOP\nA\tB\n");
}

#[test]
fn ways_to_insert() {
    let mut s = open("NOP\nRTS\n");
    s.gives("o", "NOP\n\nRTS");
    s.at("", 1, 0);
    s.says("", "-- INSERT --");
    assert_eq!(s.mode(), 1);
    s.gives("CLC\x1b", "NOP\nCLC\nRTS");
    s.at("", 1, 2);
    s.gives("O;x\x1b", "NOP\n;x\nCLC\nRTS");
    s.at("", 1, 1);
    s.gives("jIa\x1b", "NOP\n;x\naCLC\nRTS");
    s.gives("Az\x1b", "NOP\n;x\naCLCz\nRTS");
    s.at("", 2, 4);
    s.gives("0ab\x1b", "NOP\n;x\nabCLCz\nRTS");
    s.gives("0iq\x1b", "NOP\n;x\nqabCLCz\nRTS");
    let mut s = open_new();
    s.gives("iRTS\x1b", "RTS");
    s.at("", 0, 2);
    s.says("", "[+]");
    assert_eq!(s.mode(), 0);
}

#[test]
fn return_backspace_and_arrows_in_insert() {
    let mut s = open("NOPRTS\n");
    s.gives("llli\r", "NOP\nRTS");
    s.at("", 1, 0);
    s.gives("\x7f", "NOPRTS");
    s.at("", 0, 3);
    s.gives("\x08\x08", "NRTS");
    s.at("\x1b", 0, 0);
    let mut s = open("AB\nCD\n");
    s.at("i\x1b[C\x1b[C\x1b[B", 1, 2);
    s.at("\x1b[A\x1b[D", 0, 1);
    s.gives("\x0bx\x1b", "AxB\nCD");
}

#[test]
fn deletes() {
    let mut s = open("NOP\nRTS\n");
    s.gives("x", "OP\nRTS");
    s.gives("$x", "O\nRTS");
    s.at("", 0, 0);
    for (keys, want) in [("xx", "\nRTS"), ("dd", "RTS"), ("dd", ""), ("ddx", "")] {
        s.gives(keys, want);
    }
    let mut s = open("NOP\nRTS\n");
    s.gives("jldd", "NOP");
    s.at("", 0, 0);
    s.gives("P", "RTS\nNOP");
    s.at("", 0, 0);
}

#[test]
fn yank_and_put() {
    let mut s = open("NOP\n");
    s.gives("p", "NOP");
    s.at("lyy", 0, 1);
    s.gives("p", "NOP\nNOP");
    s.at("", 1, 0);
    s.gives("ddkP", "NOP\nNOP");
    s.at("", 0, 0);
    s.gives("dy", "NOP\nNOP");
}

#[test]
fn a_full_buffer() {
    let full = "A".repeat(BUFFER);
    let mut s = open(&full);
    for keys in ["iA", "\x1byyp"] {
        s.says(keys, "buffer full");
        assert!(s.text() == full);
    }
    s.keys("0Rbc");
    assert!(s.text() == format!("bc{}", &full[2..]));
}

#[test]
fn writes() {
    let mut s = open("RTS\n");
    s.says("ONOP\x1b:w\r", "written");
    assert_eq!(s.root.read("t.asm"), "NOP\nRTS\n");
    assert!(!s.status().contains("[+]"));
    s.at("", 0, 2);
    s.gives("", "NOP\nRTS");
    s.keys("x:w u.asm\r");
    assert_eq!(
        (s.root.read("u.asm"), s.root.read("t.asm")),
        ("NO\nRTS\n".into(), "NOP\nRTS\n".into())
    );
    assert!(s.status().starts_with("u.asm"));
    s.says("x:w t.asm/nope.asm\r", "Not a directory");
    s.says("", "[+]");
    s.keys(":wq\r");
    assert!(s.h.full_screen(), "it quit after a failed write");
}

#[test]
fn quits() {
    let mut s = open("RTS\n");
    s.says("x:q\r", "unsaved changes");
    assert!(s.h.full_screen());
    assert!(s.keys(":q!\r").ends_with("/$ "));
    assert!(!s.h.full_screen());
    assert_eq!(
        (s.root.read("t.asm"), s.row(0)),
        ("RTS\n".into(), "/$".into())
    );
    let mut s = open("RTS\n");
    s.keys(":q\r");
    assert!(!s.h.full_screen() && s.enter("ls").contains("bin/"));
    let mut s = open("RTS\n");
    s.keys("ONOP\x1b:wq\r");
    assert!(!s.h.full_screen());
    assert_eq!(s.root.read("t.asm"), "NOP\nRTS\n");
}

#[test]
fn the_command_line() {
    let mut s = open("RTS\n");
    s.keys(":zz");
    assert_eq!(s.status(), ":zz");
    s.says("\r", "unknown command");
    for keys in [
        ":qq\r",
        ":q?\r",
        ":wx\r",
        ":x\r",
        ":w\x7f\x7f",
        ":ab\x1b",
        ":\r",
        ":\x01\r",
    ] {
        s.keys(keys);
    }
    s.gives("", "RTS");
    assert!(s.h.full_screen());
}

#[test]
fn main_memory_is_kept() {
    let mut s = session(Some(b"RTS\n"), Options::default());
    s.poke(0x3000, &[0xa9, 0x42, 0x60]);
    s.enter("vi t.asm");
    s.keys("ONOP\x1bdd:q!\r");
    assert_eq!(s.bytes(0x3000, 3), [0xa9, 0x42, 0x60]);
    assert_eq!([0x0813, 0x0814].map(|addr| s.h.computer.load(addr)), [0, 0]);
}

#[test]
fn the_screen_is_painted_at_each_key() {
    let screen = FakeScreen::default();
    let mut s = session(None, screen.options());
    s.enter("vi t.asm");
    let mut shown = s.output();
    for key in ["j", ":", "q", "\r"] {
        shown += &s.keys(key);
    }
    let calls = screen.calls.borrow();
    assert!(calls.starts_with(&["enter", "paint", "paint"]), "{calls:?}");
    assert_eq!(calls.last(), Some(&"leave"));
    assert!(!shown.contains("line"), "{shown:?}");
}

#[test]
fn pages() {
    let mut s = open(lines(100));
    for (keys, line, top) in [
        ("l\x06", 21, "Lx22"),
        ("\x06", 42, "Lx43"),
        ("\x02", 43, "Lx22"),
        ("\x02", 22, "Lx1"),
        ("\x02", 0, "Lx1"),
        ("\x1b[6~", 21, "Lx22"),
        ("\x1b[5~", 22, "Lx1"),
    ] {
        s.at(keys, line, 0);
        assert_eq!(s.row(0), top, "after {keys:?}");
    }
    let mut s = open(lines(30));
    for line in [21, 29, 29] {
        s.at("\x06", line, 0);
        assert_eq!(s.row(0), "Lx22");
    }
    let mut s = open("NOP\nRTS\n");
    s.at("\x06", 1, 0);
    s.at("\x02", 0, 0);
    s.at("L", 1, 0);
    let mut s = open(lines(50));
    s.at("L", 22, 0);
    assert_eq!(s.row(0), "Lx1");
    s.at("jH", 1, 0);
    assert_eq!(s.row(0), "Lxx2");
}

#[test]
fn words() {
    let mut s = open("LDA #$20\n  STA $0400,X ; hi_there\nRTS\n");
    let stops = [
        (0, 0),
        (0, 4),
        (0, 6),
        (1, 2),
        (1, 6),
        (1, 7),
        (1, 11),
        (1, 12),
        (1, 14),
        (1, 16),
        (2, 0),
    ];
    for (line, column) in &stops[1..] {
        s.at("w", *line, *column);
    }
    s.at("w", 2, 2);
    for (line, column) in stops.iter().rev() {
        s.at("b", *line, *column);
    }
    s.at("b", 0, 0);
}

#[test]
fn replace_mode() {
    let mut s = open("LDA #1\nRTS\n");
    s.says("$R", "-- REPLACE --");
    assert_eq!(s.mode(), 2);
    s.gives("42\x1b", "LDA #42\nRTS");
    s.at("", 0, 6);
    s.says("", "[+]");
    assert_eq!(s.mode(), 0);
    s.gives("0RST\x1b", "STA #42\nRTS");
    s.at("", 0, 1);
    let mut s = open("ABCD\n");
    s.gives("lRxy\x7f\x7f\x7f\x7f\x7f", "AxyD");
    s.at("", 0, 0);
    s.gives("\x1bRq\r\x1b", "q\nxyD");
    s.at("", 1, 0);
}

#[test]
fn the_insert_key_toggles() {
    let mut s = open("ABC\n");
    s.keys("\x0f");
    assert_eq!(s.mode(), 1);
    s.gives("\x0fX", "XBC");
    s.says("", "-- REPLACE --");
    assert_eq!(s.mode(), 2);
    s.gives("\x1b[2~Y\x1b", "XYBC");
    assert!(s.mode() == 0 && !s.status().contains("INSERT"));
}

#[test]
fn one_character_is_replaced() {
    let mut s = open("LDX #1\n\nRTS\n");
    s.gives("llrY", "LDY #1\n\nRTS");
    s.at("", 0, 2);
    s.says("", "[+]");
    assert_eq!(s.mode(), 0);
    s.gives("r\x1br\x01rr", "LDr #1\n\nRTS");
    s.gives("jrZ", "LDr #1\n\nRTS");
    s.at("", 1, 0);
}

#[test]
fn counts() {
    let mut s = open(lines(50));
    for (keys, line, column) in [
        ("10j", 10, 0),
        ("3k", 7, 0),
        ("2l", 7, 2),
        ("1h", 7, 1),
        ("0", 7, 0),
        ("25G", 24, 0),
        ("3gg", 2, 0),
        ("100G", 49, 0),
        ("G", 49, 0),
        ("2\x1bj", 49, 0),
        ("gg2\x1bj", 1, 0),
        ("3:$\r", 49, 0),
        ("j", 49, 0),
        (":20\r", 19, 0),
    ] {
        s.at(keys, line, column);
    }
    let mut s = open("LDA #$20 ; hi\n");
    s.at("3w", 0, 9);
    s.at("2b", 0, 4);
    s.gives("03x", " #$20 ; hi");
    s.gives("20x", "");
}

#[test]
fn lines_are_yanked_and_deleted_with_counts() {
    let mut s = open("A\nB\nC\nD\n");
    s.keys("j2Y");
    s.register(1, "B\nC");
    s.gives("GP", "A\nB\nC\nB\nC\nD");
    s.at("", 3, 0);
    s.gives("gg3yyGp", "A\nB\nC\nB\nC\nD\nA\nB\nC");
    s.at("", 6, 0);
    s.keys("9yy");
    s.register(1, "A\nB\nC");
    s.keys("ggY");
    s.register(1, "A");
    let mut s = open("A\nB\nC\n");
    s.gives("2dd", "C");
    s.register(1, "A\nB");
    s.gives("p", "C\nA\nB");
    s.at("", 1, 0);
    s.gives("5dd", "C");
    s.register(1, "A\nB");
}

#[test]
fn parts_of_lines_are_yanked() {
    let mut s = open("LDA #1\nRTS\n");
    s.at("yw", 0, 0);
    s.register(2, "LDA ");
    s.gives("$p", "LDA #1LDA \nRTS");
    s.at("", 0, 9);
    s.at("04yw", 0, 0);
    s.register(2, "LDA #1LDA ");
    s.keys("jyw");
    s.register(2, "RTS");
    let mut s = open("STA $0400\n\n");
    s.at("4ly$", 0, 4);
    s.register(2, "$0400");
    s.gives("0P", "$0400STA $0400\n");
    s.at("", 0, 4);
    s.gives("2p", "$0400$0400$0400STA $0400\n");
    s.keys("jy$");
    s.register(0, "");
    s.gives("p", "$0400$0400$0400STA $0400\n");
    s.at("", 1, 0);
}

#[test]
fn the_shell_and_vi_store_nothing_into_rom() {
    let mut s = session(Some(b"LDA #1\nRTS\n"), Options::default());
    for line in [
        "ls -l",
        "ls > l.txt",
        "cat < l.txt | more",
        "rm l.txt",
        "cd bin",
        "ls",
        "cd ..",
        "mkdir d",
        "cat > n.txt",
    ] {
        s.enter(line);
    }
    s.keys("hi\r\x04");
    for line in ["cat n.txt > m.txt", "cat m.txt nope", "frob", "vi t.asm"] {
        s.enter(line);
    }
    assert!(s.h.full_screen());
    s.keys("jddONOP\x1b:w\r:q\r");
    assert!(s.enter("mon").ends_with("* "));
    assert_eq!(fs::read_to_string(s.root.join("m.txt")).unwrap(), "hi\n");
    assert_eq!(s.h.computer.cpu.bus.lost_stores(), 0);
}

#[test]
fn undo() {
    let mut s = open("one\ntwo\nthree\n");
    s.says("u", "nothing to undo");
    s.gives("jdd", "one\nthree");
    s.gives("u", "one\ntwo\nthree");
    s.at("", 1, 0);
    s.gives("u", "one\nthree");
    s.gives("u", "one\ntwo\nthree");
    // Everything typed until Escape is one change, and so is a count.
    s.gives("ggihello\rx\x7fy\x1b", "hello\nyone\ntwo\nthree");
    s.gives("u", "one\ntwo\nthree");
    s.at("", 0, 0);
    s.gives("2x", "e\ntwo\nthree");
    s.gives("lllu", "one\ntwo\nthree");
    s.gives("rX", "Xne\ntwo\nthree");
    s.gives("u", "one\ntwo\nthree");
    s.gives("yyp", "one\none\ntwo\nthree");
    // Moving, copying and writing are not changes; nor is one that does nothing.
    s.gives("Gyy0r\x1b:w\r", "one\none\ntwo\nthree");
    s.gives("u", "one\ntwo\nthree");
    s.says("", "[+]");
    s.gives("ggd:", "one\ntwo\nthree");
    let mut s = open("a\n\n");
    s.gives("x", "\n");
    s.gives("jx", "\n");
    s.gives("u", "a\n");
}

#[test]
fn undo_of_a_whole_buffer() {
    let text = lines(3000);
    let mut s = open(&text);
    let whole = text.trim_end();
    s.keys("G255dd");
    s.gives("u", whole);
    s.at("", 2999, 0);
    s.keys("gg255dd255dd");
    let rest: Vec<&str> = whole.lines().skip(255).collect();
    s.gives("u", &rest.join("\n"));
}

#[test]
fn search() {
    let mut s = open("ab\ncab xab\nx\naab\n");
    s.at("/ab\r", 1, 1);
    s.at("n", 1, 5);
    s.at("n", 3, 1);
    s.at("n", 0, 0);
    s.at("N", 3, 1);
    s.at("2N", 1, 1);
    s.at("?x\r", 2, 0);
    s.at("gg?x\r", 2, 0);
    s.at("n", 1, 4);
    s.at("N", 2, 0);
    s.at("/\r", 1, 4);
    s.says("/zz\r", "not found");
    s.at("", 1, 4);
    s.at("/ca\x1b", 1, 4);
    s.at("/cab\x7f\r", 1, 0);
    // The only match is where the cursor is.
    s.at("/cab\r", 1, 0);
    assert!(!s.status().contains("not found"));
    assert_eq!(s.text(), "ab\ncab xab\nx\naab");
    // Not over the end of a line, and not over the end of the file.
    s.says("/bc\r", "not found");
    s.says("/abb\r", "not found");
    let mut s = open("");
    s.says("n", "not found");
    s.says("/a\r", "not found");
    s.says("?a\r", "not found");
    let mut s = open("aaa\n");
    s.at("/aa\r", 0, 1);
    s.at("n", 0, 0);
    s.at("N", 0, 1);
}

#[test]
fn substitutes() {
    let mut s = open("aa\nb\na\n");
    s.gives(":%s/a/xy/g\r", "xyxy\nb\nxy");
    s.at("", 2, 0);
    s.gives("u", "aa\nb\na");
    s.gives("gg:s/a/b\r", "ba\nb\na");
    s.gives(":%s/a//\r", "b\nb\n");
    s.at("", 2, 0);
    s.gives("u:%s,b,/,\r", "/a\n/\na");
    s.gives("gg:s/a/aa/g\r", "/aa\n/\na");
    s.gives(":%s/a/a/g\r", "/aa\n/\na");
    s.at("ggl:s/zz/y/\r", 0, 1);
    s.says("", "not found");
    // The pattern is shared with the search.
    s.at("gg/a\r", 0, 1);
    s.gives(":s//c/\r", "/ca\n/\na");
    s.gives(":s/c/d/\r", "/da\n/\na");
    s.says("n", "not found");
    for bad in [
        ":s\r",
        ":sa\r",
        ":%\r",
        ":%q\r",
        ":s/a/b/x\r",
        ":set\r",
        ":s/a\r",
    ] {
        s.says(bad, "unknown command");
    }
}

#[test]
fn a_substitution_that_does_not_fit_changes_nothing() {
    let text = "a\n".repeat(12_000);
    let mut s = open(&text);
    s.says(":%s/a/abc/\r", "buffer full");
    assert_eq!(s.text(), text.trim_end());
    s.at("", 0, 0);
    s.keys(":%s/a/b/\r");
    assert_eq!(s.text(), text.replace('a', "b").trim_end());
}

#[test]
fn deletes_and_changes_by_part() {
    let mut s = open("one two  three\nfour\nfive\n");
    s.gives("dw", "two  three\nfour\nfive");
    s.register(2, "one ");
    s.gives("2dw", "\nfour\nfive");
    s.gives("P", "two  three\nfour\nfive");
    s.gives("0wD", "two  \nfour\nfive");
    s.register(2, "three");
    s.gives("p0wd$", "two  \nfour\nfive");
    let mut s = open("one two  three\nfour\nfive\n");
    s.gives("cwsix\x1b", "six two  three\nfour\nfive");
    s.register(2, "one");
    s.at("", 0, 2);
    s.gives("u", "one two  three\nfour\nfive");
    s.gives("02cwx\x1b", "x  three\nfour\nfive");
    s.gives("lcwy\x1b", "xythree\nfour\nfive");
    s.gives("0Cab\x1b", "ab\nfour\nfive");
    s.gives("0lc$z\x1b", "az\nfour\nfive");
    s.gives("ccq\x1b", "q\nfour\nfive");
    s.register(1, "az");
    s.gives("j2ccr\x1b", "q\nr");
    s.register(1, "four\nfive");
    s.gives("u", "q\nfour\nfive");
    s.gives("Gddccnew\x1b", "q\nnew");
    // On an empty line there is nothing to delete.
    let mut s = open("\na\n");
    s.gives("dwDd$", "\na");
    s.gives("cwb\x1b", "b\na");
    s.gives("dx", "b\na");
    s.gives("cx", "b\na");
    assert_eq!(s.mode(), 0);
    let long = "w".repeat(300);
    let mut s = open(format!("{long}\nb\n"));
    s.gives("D", "\nb");
    s.register(2, &long[..255]);
}

#[test]
fn joins_lines() {
    let mut s = open("if x\n    y\n\nz \nq\n)\n");
    s.gives("J", "if x y\n\nz \nq\n)");
    s.at("", 0, 4);
    s.gives("J", "if x y\nz \nq\n)");
    s.gives("j3J", "if x y\nz q )");
    s.gives("J", "if x y\nz q )");
    s.gives("u", "if x y\nz \nq\n)");
    s.gives("ggO\x1bJ", "if x y\nz \nq\n)");
}

#[test]
fn motions_within_text() {
    let mut s = open("ab, cde  f\n\n  gh\nx");
    s.at("e", 0, 1);
    s.at("e", 0, 2);
    s.at("2e", 0, 9);
    s.at("e", 2, 3);
    s.at("e", 3, 0);
    s.at("e", 3, 0);
    let mut s = open("a.b.c.d\n\n.");
    s.at("f.", 0, 1);
    s.at("2f.", 0, 5);
    s.says("f.", "not found");
    s.at("", 0, 5);
    s.at("0tb", 0, 1);
    s.at("tb", 0, 1);
    s.at("03t.", 0, 4);
    s.says("j0f.", "not found");
    s.at("", 1, 0);
    s.at("Gf.", 2, 0);
}

#[test]
fn matching_brackets() {
    let mut s = open("f((a)+[b])\n{ x\n  { y }\n}\n) (\nq\n");
    s.at("%", 0, 9);
    s.at("%", 0, 1);
    s.at("l%", 0, 4);
    s.at("%", 0, 2);
    s.at("lll%", 0, 8);
    s.at("%", 0, 6);
    s.at("j0%", 3, 0);
    s.at("%", 1, 0);
    s.at("G", 5, 0);
    s.says("%", "not found");
    s.says("k%", "not found");
    s.at("", 4, 0);
    s.says("l%", "not found");
    s.at("", 4, 1);
}

#[test]
fn operators_take_motions() {
    // Characters.
    let mut s = open("one two(a b) end\nnext\n");
    s.gives("de", " two(a b) end\nnext");
    s.register(2, "one");
    s.gives("d2e", "a b) end\nnext");
    s.gives("u", " two(a b) end\nnext");
    s.gives("f(d%", " two end\nnext");
    s.register(2, "(a b)");
    s.gives("P", " two(a b) end\nnext");
    s.at("", 0, 8);
    s.gives("d%", " two end\nnext");
    s.gives("0dfw", "o end\nnext");
    s.gives("ld0", " end\nnext");
    s.gives("dte", "end\nnext");
    s.gives("ldh", "nd\nnext");
    s.gives("2dl", "\nnext");
    s.gives("uldl", "n\nnext");
    s.gives("jdb", "next");
    s.register(2, "n\n");
    s.gives("P", "n\nnext");
    s.at("", 0, 0);
    s.gives("ggd/x\r", "xt");
    s.at("", 0, 0);
    s.gives("$db", "t");
    let mut s = open("LDA (PTR),Y\nab ab\n");
    s.gives("fPct)SRC\x1b", "LDA (SRC),Y\nab ab");
    s.gives("0ceSTA\x1b", "STA (SRC),Y\nab ab");
    s.gives("j0/ab\rdN", "STA (SRC),Y\nab");
    // Copies leave the cursor at the start of the text.
    s.at("ggwyf)", 0, 4);
    s.register(2, "(SRC)");
    s.at("$yb", 0, 8);
    s.register(2, "),");
}

#[test]
fn operators_take_lines() {
    let text = "a\nbb\nccc\ndd\ne";
    let mut s = open(text);
    s.gives("jdj", "a\ndd\ne");
    s.register(1, "bb\nccc");
    s.gives("P", text);
    s.at("", 1, 0);
    s.gives("jdk", "a\ndd\ne");
    s.gives("udG", "a");
    s.at("", 0, 0);
    s.gives("u", text);
    s.gives("2jdgg", "e");
    s.gives("u", text);
    s.gives("ggjd3G", "a\ndd\ne");
    s.gives("ud2d", "a\ndd\ne");
    s.gives("u2d2d", "a");
    s.gives("ucjx\x1b", "a\nx\ndd\ne");
    s.register(1, "bb\nccc");
    s.gives("uGdj", text);
    s.gives("ggdk", text);
    // The column stays after a copy.
    s.at("jj$yk", 1, 1);
    s.register(1, "bb\nccc");
    s.at("yG", 1, 1);
    s.register(1, "bb\nccc\ndd\ne");
    s.at("2yj", 1, 1);
    s.at("yL", 1, 1);
    s.gives("dH", "ccc\ndd\ne");
    s.gives("dGp", "\nccc\ndd\ne");
}

#[test]
fn operators_that_cancel() {
    let mut s = open("abc\nd\n");
    for keys in [
        "cfx", "ctx", "c%", "c/zz\r", "ch", "c/\x1b", "cx", "c\x1b", "ck", "c:", "dn",
    ] {
        s.gives(keys, "abc\nd");
        assert_eq!(s.mode(), 0, "{keys:?}");
    }
    s.says("cfx", "not found");
    s.says("u", "nothing to undo");
}

#[test]
fn an_operator_takes_the_whole_buffer() {
    let text = lines(3000);
    let mut s = open(&text);
    s.gives("jdG", text.lines().next().unwrap());
    s.gives("u", text.trim_end());
    s.keys("Gdgg");
    assert_eq!(s.text(), "");
    s.gives("ix\x1b", "x");
}

#[test]
fn the_dot_repeats() {
    let mut s = open("one one one\n2\n3\n4\n5\n6\n7\n8\n");
    s.says(".", "nothing to repeat");
    s.gives("cwtwo\x1bw.", "two two one\n2\n3\n4\n5\n6\n7\n8");
    s.at("", 0, 6);
    assert_eq!(s.mode(), 0);
    s.gives("u", "two one one\n2\n3\n4\n5\n6\n7\n8");
    // Moving, searching and undo are not changes.
    s.gives("0/on\r.", "two two one\n2\n3\n4\n5\n6\n7\n8");
    s.gives("jdd", "two two one\n3\n4\n5\n6\n7\n8");
    s.gives("3.", "two two one\n6\n7\n8");
    s.gives("ggx.", "o two one\n6\n7\n8");
    s.gives("2x.", "o one\n6\n7\n8");
    s.gives("j2dd", "o one\n8");
    s.gives("u.", "o one\n8");
    let mut s = open("a\nb\nc\nd");
    s.gives("A;\x1bj.", "a;\nb;\nc\nd");
    s.gives("oq\rx\x7fr\x1b.", "a;\nb;\nq\nr\nq\nr\nc\nd");
    s.gives("ggd/b\r", "b;\nq\nr\nq\nr\nc\nd");
    s.gives("rXjj.", "X;\nq\nX\nq\nr\nc\nd");
    s.gives("RYZ\x1bk0.", "X;\nYZ\nYZ\nq\nr\nc\nd");
    // The command line is not repeated.
    s.gives(":s/Y/W/\rj0.", "X;\nWZ\nYZ\nq\nr\nc\nd");
    s.gives("yyp.", "X;\nWZ\nYZ\nYZ\nYZ\nq\nr\nc\nd");
    // One that fails in the middle ends there.
    let mut s = open("a.b\nab\n");
    s.gives("ct.x\x1bj0.", "x.b\nab");
    assert_eq!(s.mode(), 0);
    s.gives("l", "x.b\nab");
    s.at("", 1, 1);
}

#[test]
fn a_change_too_long_to_repeat() {
    let typed = "z".repeat(252);
    let mut s = open("");
    s.keys(&format!("i{typed}\x1b."));
    assert_eq!(s.text().len(), 504);
    s.keys("dd");
    s.says(&format!("iz{typed}\x1b."), "nothing to repeat");
    assert_eq!(s.text().len(), 253);
}

#[test]
fn a_name_with_a_space() {
    let mut s = Vi(session(None, Options::default()));
    s.enter("vi 'a b'");
    s.says("", "a b [new]");
    s.keys("ihi\x1b:wq\r");
    assert_eq!(s.root.read("a b"), "hi\n");
}

/// The row buffers are at $1F00.
#[test]
fn it_ends_below_its_row_buffers() {
    let end = usize::from(u16::from_le_bytes([VI[0], VI[1]])) + VI.len() - 2;
    println!("vi ends at ${end:04X}");
    assert!(end <= 0x1f00, "it ends at ${end:04X}");
}

impl Vi {
    /// Turns the wheel, down with more than 0, and clicks a cell if there is one.
    fn mouse(&mut self, rows: f64, cell: Option<(u8, u8)>) {
        let pad = self.h.computer.cpu.bus.pad();
        let (column, row) = cell.unwrap_or_default();
        let part = |n: u8, of: f64| (f64::from(n) + 0.5) / of;
        pad.point(Some((part(column, 80.0), part(row, 24.0))));
        let mut typed = pad.turn(rows);
        if cell.is_some() {
            typed |= pad.press_button(MOU_LEFT);
            pad.release_button(MOU_LEFT);
        }
        assert!(typed, "vi does not ask for the mouse");
        self.keys("\x1d");
    }

    fn top(&self) -> usize {
        self.word(0x6a)
    }
}

#[test]
fn a_click_places_the_cursor() {
    let mut s = open(lines(40));
    s.mouse(0.0, Some((2, 4)));
    s.at("", 4, 2);
    // Right of a line is its last character, or its end in insert mode.
    s.mouse(0.0, Some((70, 6)));
    s.at("", 6, 1);
    s.mouse(0.0, Some((0, 6)));
    s.at("", 6, 0);
    s.keys("i");
    s.mouse(0.0, Some((70, 1)));
    s.at("", 1, 4);
    s.keys("!\x1b");
    assert!(s.text().contains("\nLxx2!\n"));
    // The status row is no line, and below the text is the last one.
    s.mouse(0.0, Some((3, 23)));
    s.at("", 1, 4);
    s.at("G", 39, 0);
    s.mouse(0.0, Some((1, 22)));
    s.at("", 39, 1);
    let mut s = open("ab\ncd");
    s.mouse(0.0, Some((1, 9)));
    s.at("", 1, 1);
}

#[test]
fn a_click_counts_from_the_first_column_that_is_shown() {
    let mut s = open("x".repeat(120) + "\nshort\n");
    s.at("$", 0, 119);
    let left = s.memory(0x6c);
    assert!(left > 0);
    s.mouse(0.0, Some((50, 0)));
    s.at("", 0, left + 50);
}

#[test]
fn the_wheel_scrolls_and_takes_the_cursor_along() {
    let mut s = open(lines(60));
    s.at("10Gl", 9, 1);
    s.mouse(5.0, None);
    assert_eq!(s.top(), 5);
    s.at("", 9, 1);
    s.mouse(7.0, None);
    assert_eq!(s.top(), 12);
    s.at("", 12, 1);
    s.mouse(-4.0, None);
    assert_eq!(s.top(), 8);
    s.at("", 12, 1);
    s.at("30G", 29, 0);
    s.mouse(-3.0, None);
    assert_eq!(s.top(), 5);
    s.at("", 27, 0);
    s.mouse(-90.0, None);
    assert_eq!(s.top(), 0);
    s.at("", 22, 0);
    // The last line stays in sight.
    s.mouse(100.0, None);
    assert_eq!(s.top(), 59);
    s.at("", 59, 0);
    assert_eq!(s.row(0), "Lxxxx60");
}

#[test]
fn the_mouse_among_other_keys() {
    let mut s = open("abc\ndef\n");
    // In the middle of a command it does nothing but end it.
    s.keys("d");
    s.mouse(0.0, Some((1, 1)));
    s.at("", 0, 0);
    s.gives("x", "bc\ndef");
    s.mouse(0.0, Some((1, 1)));
    s.at("", 1, 1);
    // An insertion with a click in it cannot be repeated.
    s.keys("iX");
    s.mouse(0.0, Some((0, 0)));
    s.gives("Y\x1b", "Ybc\ndXef");
    s.says(".", "nothing to repeat");
    // Text of a colon line has no mouse in it.
    s.keys(":");
    s.mouse(0.0, Some((0, 0)));
    s.says("zz\r", "unknown command");
}

/// A click that comes too late does no harm to the shell.
#[test]
fn the_shell_ignores_the_mouse() {
    let mut s = open("a\n");
    s.keys(":q\r");
    assert_eq!(s.memory(0x6e), 0);
    let pad = s.h.computer.cpu.bus.pad();
    assert!(!pad.press_button(MOU_LEFT));
    assert_eq!(s.enter("\x1dcat t.asm"), "cat t.asm\na\n/$ ");
}
