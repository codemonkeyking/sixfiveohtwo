//! The commands of the shell that are programs of /bin (ADR 0151).

mod common;

use common::*;

/// Runs its arguments as a command and keeps the exit status at $BA00.
const STATUS: &str = r#"
* = $A000
  LDA $AE
  STA $A0
  LDA $AF
  STA $A1
  LDY #0
word:
  INY
  LDA ($A0),Y
  CMP #$20
  BNE word
  LDA #0
  STA ($A0),Y
  INY
  TYA
  CLC
  ADC $A0
  STA $AE
  JSR $D918
  BCC loaded
  LDA #$EE
  STA $BA00
  RTS
loaded:
  LDA #0
  STA $AD
  JSR go
  LDA $AD
  STA $BA00
  LDA #0
  STA $AD
  RTS
go:
  JMP ($00AB)
"#;

/// Prints a line that the shell's editor read.
const ASK: &str = r#"
.include "@INC@/os.asm"
* = $0A00
  JSR SHGETLN
  BCS end
  LDY #0
show:
  CPY SHLINEN
  BEQ end
  LDA SHLINE,Y
  JSR $FDED
  INY
  BNE show
end:
  RTS
"#;

#[test]
fn a_program_can_read_an_edited_line() {
    let mut s = os(&[("ask.asm", ASK)]);
    s.enter("./ask.asm");
    let got = s.keys("ac\x1b[Db\t.\r");
    assert!(got.ends_with("\nab  .c\n/$ "), "{got:?}");
    s.enter("./ask.asm");
    assert!(s.keys("\x04").ends_with("/$ "));
}

/// Overwrites the second part of the shell, as the stack of a C program may
/// (ADR 0144), then runs the lines after it.
const FILL: &str = r#"
.include "@INC@/os.asm"
* = $0A00
  LDX #0
  LDA #$02
fill:
  STA $C800,X
  STA $C900,X
  STA $CA00,X
  STA $CB00,X
  STA $CC00,X
  STA $CD00,X
  STA $CE00,X
  STA $CF00,X
  INX
  BNE fill
"#;

#[test]
fn a_program_has_error_texts_from_the_shell() {
    let show = |code: &str| {
        format!("{FILL}  LDA #{code}\n  JSR SHERRT\n  STA $0E\n  STX $0F\n  JMP $E400\n")
    };
    let mut s = os(&[("known.asm", show("2")), ("unknown.asm", show("99"))]);
    s.want("./known.asm", "No such file or directory\n");
    s.want("./unknown.asm", "I/O error\n");
}

#[test]
fn a_program_has_columns_from_the_shell() {
    let source = format!(
        r#"{FILL}
  STX $C0
  STX IOBUF+1
name:
  LDA $C0
  CLC
  ADC #$61
  STA IOBUF
  LDA $C0
  JSR SYSSLOT
  LDA #0
  STA $0887
  INC $C0
  LDA $C0
  CMP #3
  BNE name
  STA $50
  LDA #1
  STA $51
  JMP SHCOLS
"#
    );
    let mut s = os(&[("cols.asm", source)]);
    s.want("./cols.asm", "a  b  c\n");
}

#[test]
fn the_messages_of_the_shell_survive_a_program() {
    let long = "x".repeat(110);
    let mut s = os(&[("fill.asm", format!("{FILL}  RTS\n"))]);
    for (line, message) in [
        ("nosuch", "command not found\n"),
        ("ls >", "missing file after >\n"),
        ("ls |", "missing command near |\n"),
        ("> x", "missing command\n"),
        ("ls > a > b", "too many redirects\n"),
        ("ls | cat > a | cat", "misplaced redirect\n"),
        ("ls > *", "misplaced wildcard\n"),
        (&["ls"; 17].join(" | "), "too many commands\n"),
        (
            &format!("ls < {long} > {long}"),
            "redirect paths too long\n",
        ),
        (&format!("A={long}"), ""),
        ("echo $A $A $A", "too many arguments\n"),
    ] {
        s.want("./fill.asm", "");
        let got = s.enter(line);
        assert!(got.contains(message), "{line}: {got:?}");
    }
}

/// A program that loads a file gets the number of an error, whose text is the
/// shell's, or the host's own explanation (ADR 0154).
#[test]
fn a_load_that_fails_has_a_number() {
    let load = r#"
.include "@INC@/os.asm"
* = $A000
  LDA ARGPTR
  STA PATHPTR
  LDA ARGPTRH
  STA PATHPTRH
  JSR SYSLOAD
  STA $BA00
  LDA IOBUF
  STA $BA01
  RTS
"#;
    let mut s = os(&[
        ("load.asm", load),
        ("d/", ""),
        ("bad.asm", "  LDQ #1\n"),
        ("rom.asm", "* = $F000\n  RTS\n"),
    ]);
    for (path, want) in [
        ("x/hi", [2, 0]),
        ("d", [21, 0]),
        ("bad.asm/x", [20, 0]),
        ("bad.asm", [8, b'u']),
        ("rom.asm", [8, b'w']),
    ] {
        s.enter(&format!("./load.asm {path}"));
        assert_eq!(s.bytes(0xba00, 2), want, "{path}");
    }
}

/// The shell gives the text of a redirect that the host refuses, also when the
/// program of an earlier stage overwrote the code for it (ADR 0154).
#[test]
fn a_late_redirect_that_fails_has_its_text() {
    let mut s = os(&[
        ("fill.asm", format!("{FILL}  RTS\n")),
        ("d/", String::new()),
    ]);
    s.want("./fill.asm | cat > d", "d: Is a directory\n");
}

/// A space inside an argument is byte 1 at ARGPTR (ADR 0156).
#[test]
fn commands_take_names_with_spaces() {
    let mut s = os(&[
        ("a b", "one two\n"),
        ("c", "x\n"),
        (" l", "s\n"),
        ("d d/", ""),
    ]);
    for (line, want) in [
        ("cp 'a b' 'e  f'", ""),
        ("cat 'e  f' ' l'", "one two\ns\n"),
        ("grep 'e t' c 'a b'", "a b:one two\n"),
        ("mv 'e  f' 'd d'", ""),
        ("ls 'd d'", "e  f\n"),
        ("wc -l 'a b'", "       1 a b\n"),
        ("head -n 1 'a b'", "one two\n"),
        ("rm 'd d/e  f' ' l'", ""),
        ("mkdir 'm m'", ""),
        ("ls", "a b   bin/  c     d d/  m m/\n"),
    ] {
        s.want(line, want);
    }
}

#[test]
fn a_root_can_replace_a_command() {
    let mine = "* = $0A00\n  LDA #$4D\n  JMP $FDED\n";
    for name in ["ls", "cat", "more", "rm", "mv", "mkdir", "clear"] {
        let mut s = os(&[(&*format!("bin/{name}.asm"), mine)]);
        s.want(name, "M\n");
    }
}

#[test]
fn a_root_without_the_commands() {
    let mut s = os(&[("a", "x")]);
    std::fs::remove_file(s.root.join("bin/ls.asm")).unwrap();
    s.want("ls", "ls: command not found\n");
    s.want_at("/bin", "cd bin", "");
}

#[test]
fn a_failed_command_stops_the_queue() {
    let status = |line: &str| {
        let mut s = os(&[("st.asm", STATUS), ("a", "x\n"), ("d/", "")]);
        s.enter(&format!("./st.asm {line}"));
        s.memory(0xba00)
    };
    for line in [
        "rm nope",
        "mkdir d",
        "mv nope b",
        "cat nope a",
        "more nope",
        "ls nope",
        "cp nope b",
        "head nope",
        "wc nope",
    ] {
        assert_eq!(status(line), 1, "{line}");
    }
    for line in [
        "cat a", "ls d", "mv a b", "cp a b", "wc a", "head a", "grep x a",
    ] {
        assert_eq!(status(line), 0, "{line}");
    }
    assert_eq!(status("grep zzz a"), 1);
    assert_eq!(status("grep x nope a"), 2);
    assert_eq!(status("grep zzz nope"), 2);
    assert_eq!(status("grep -q x"), 2);
}

fn lines(prefix: &str, n: u32) -> String {
    (1..=n).map(|n| format!("{prefix}{n}\n")).collect()
}

#[test]
fn more_goes_on_to_the_next_file() {
    let (a, b) = (lines("a", 20), lines("b", 20));
    let mut s = os(&[("a", &a), ("b", &b)]);
    let got = s.enter("more a nope b");
    let missing = "more: nope: No such file or directory\n";
    let want = format!("{a}{missing}b1\nb2\nb3\n--More--");
    assert!(got.ends_with(&want), "{got:?}");
    assert!(s.keys(" ").ends_with("b19\nb20\n/$ "));
}

#[test]
fn cp_copies_every_byte() {
    let all: Vec<u8> = (0..=255).collect();
    let mut s = os(&[
        ("all", &all[..]),
        ("empty", b""),
        ("a.txt", b"a"),
        ("d/", b""),
    ]);
    s.root.write("more", [&all[..], b"\r"].concat());
    s.root.write("two", all.repeat(2));
    for name in ["all", "empty", "more", "two"] {
        s.want(&format!("cp {name} b"), "");
        let bytes = |name: &str| std::fs::read(s.root.join(name)).unwrap();
        assert_eq!(bytes("b"), bytes(name), "{name}");
    }
    s.want("cp a.txt d", "");
    s.want("cp /a.txt d/", "");
    s.want("cp d/a.txt d/c", "");
    s.want("cat d/a.txt d/c", "aa\n");
    s.want("cp a.txt ./a.txt", "");
    s.want("cp a.txt .", "");
    assert_eq!(s.root.read("a.txt"), "a");
    s.want("ls -a d", "a.txt  c\n");
    s.want("cp /a.txt /all d", "");
    s.want("ls -a d", "a.txt  all    c\n");
    assert!(!s.root.exists(".cp~"));
}

#[test]
fn cp_reports_what_it_cannot_copy() {
    let mut s = os(&[("a", "a"), ("b", "b"), ("c", "c"), ("d/a/", ""), ("e/", "")]);
    s.want("cp", "cp: missing operand\n");
    s.want("cp a", "cp: missing operand\n");
    s.want("cp a b c", "cp: c: Not a directory\n");
    s.want("cp a b nope", "cp: nope: Not a directory\n");
    s.want("cp nope b", "cp: nope: No such file or directory\n");
    s.want("cp d x", "cp: d: Is a directory\n");
    s.want("cp a d", "cp: a: Is a directory\n");
    s.want("cp a no/x", "cp: a: No such file or directory\n");
    s.want("cp nope b e", "cp: nope: No such file or directory\n");
    assert_eq!(
        (s.root.read("b"), s.root.read("c")),
        ("b".into(), "c".into())
    );
    assert_eq!(s.root.read("e/b"), "b");
    s.want("ls -a d e", "d:\na/\ne:\nb\n");
    let long = format!("cp a {}{}", "e/../".repeat(48), "e");
    s.want(&long, "");
    let long = format!("cp {}a {}e", "./".repeat(20), "e/../".repeat(40));
    s.want(&long, "");
}

#[test]
fn head_prints_the_first_lines() {
    let forty = lines("", 40);
    let mut s = os(&[("a", &*forty), ("b", "x\ny"), ("e", ""), ("d/", "")]);
    s.want("head a", &lines("", 10));
    s.want("head -n 2 a", "1\n2\n");
    s.want("head -n 0 a", "");
    s.want("head -n 65535 a", &forty);
    s.want("head b", "x\ny\n");
    s.want("head -n 1 a e b", "==> a <==\n1\n==> e <==\n==> b <==\nx\n");
    s.want("cat a | head -n 2", "1\n2\n");
    s.want("head -n 1 < b", "x\n");
    s.want(
        "head nope d b",
        "head: nope: No such file or directory\nhead: d: Is a directory\n==> b <==\nx\ny\n",
    );
    for bad in [
        "-n",
        "-n x a",
        "-n 65536 a",
        "-n 99999999 a",
        "-n 1x a",
        "-q a",
        "-n -1 a",
    ] {
        s.want(&format!("head {bad}"), "usage: head [-n count] [file...]\n");
    }
    s.enter("head -n 1");
    assert!(s.keys("typed\r").ends_with("typed\n/$ "));
}

#[test]
fn wc_counts() {
    let big = "ab \n".repeat(20_000);
    let split = format!("{} end", "x".repeat(300));
    let mut s = os(&[
        ("a", "one two\nthree\n"),
        ("b", "1\n2\n3\n"),
        ("big", &big),
        ("split", &split),
        ("e", ""),
    ]);
    s.want("wc a", "       2       3      14 a\n");
    s.want("wc e", "       0       0       0 e\n");
    s.want("wc big", "   20000   20000   80000 big\n");
    s.want("wc split", "       0       2     304 split\n");
    s.want("wc -l a b", "       2 a\n       3 b\n       5 total\n");
    s.want("wc -cl a", "       2      14 a\n");
    s.want("wc -w -c a", "       3      14 a\n");
    s.want("cat a | wc", "       2       3      14\n");
    s.want("wc -c < split", "     304\n");
    s.want(
        "wc -l nope a",
        "wc: nope: No such file or directory\n       2 a\n       2 total\n",
    );
    s.want("wc -x a", "usage: wc [-lwc] [file...]\n");
}

#[test]
fn grep_finds_a_text() {
    let edge = format!("{}needle\n", "x".repeat(253));
    let long = format!("{}far\nend\n", "y".repeat(5000));
    let mut s = os(&[
        ("a", "One\ntwo\nONE\n"),
        ("b", "a.b\naxb\n\nlast aab"),
        ("edge", &edge),
        ("long", &long),
        ("d/", ""),
    ]);
    s.want("grep One a", "One\n");
    s.want("grep -in one a", "1:One\n3:ONE\n");
    s.want("grep -v -i ONE a", "two\n");
    s.want("grep a.b b", "a.b\n");
    s.want("grep aab b", "last aab\n");
    s.want("grep -vn a b", "3:\n");
    s.want("grep needle edge", &edge);
    s.want("grep -n end long", "2:end\n");
    let got = s.enter("grep -n far long");
    assert!(got.starts_with("grep -n far long\n1:y") && got.ends_with("yfar\n/$ "));
    s.want("grep o a b", "a:two\n");
    // Lines that end at a page or a block, and a text longer than its line.
    for n in [255, 256, 257, 511, 512, 4095, 4096, 4097] {
        let x = "x".repeat(n - 1);
        s.root.write("n", format!("{x}q\n{x}\nq{x}\n"));
        s.want("grep -n Q n", "");
        let got = s.enter("grep -vn q n");
        assert!(got.contains("\n2:x") && !got.contains("\n4:"), "{n}");
        s.root.write("n", format!("{x}\nqq\n"));
        s.want("grep -in QQ n", "2:qq\n");
        s.want("grep qqq n", "");
        s.want("cat n | grep -n qq", "2:qq\n");
    }
    s.want(
        "grep -n o a nope d",
        "a:2:two\ngrep: nope: No such file or directory\ngrep: d: Is a directory\n",
    );
    s.want("cat a | grep two", "two\n");
    s.want("ls | grep ed", "edge\n");
    s.want("grep zzz a", "");
    for bad in ["", "-i", "-x a b"] {
        let line = format!("grep {bad}");
        s.want(line.trim_end(), "usage: grep [-inv] text [file...]\n");
    }
    s.root.write("many", "\n".repeat(70_000) + "here\n");
    s.want("grep -n here many", "70001:here\n");
}
