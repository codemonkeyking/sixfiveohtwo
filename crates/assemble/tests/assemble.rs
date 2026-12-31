use std::fs;
use std::path::{Path, PathBuf};

use six_assemble::{
    OVERLAY_BASE, OVERLAY_SIZE, Options, assemble, assemble_file, assemble_overlays, assemble_with,
    listing, names, routines,
};
use six_cpu::Cpu;

fn ok(source: &str) -> Cpu {
    let mut c = Cpu::new();
    if let Err(err) = assemble(&mut c, source.as_bytes()) {
        panic!("{source}: {err}");
    }
    c
}

/// The error of a source, which must leave memory alone.
fn refused(source: &str) -> String {
    let mut c = Cpu::new();
    c.core.memory.fill(0xaa);
    let err = assemble(&mut c, source.as_bytes()).expect_err(source);
    assert!(
        c.core.memory.iter().all(|&b| b == 0xaa),
        "{source}: memory changed"
    );
    assert_eq!(c.core.a, 0, "{source}: executed");
    err.to_string()
}

/// A directory of its own, gone at the end of the test.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("six-assemble-{}-{name}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Dir(path)
    }

    fn write(&self, name: &str, body: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, body).unwrap();
        path
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn immediate_and_forward_label() {
    assert_eq!(
        ok("* = $0A00\nLDA #$42\n").core.memory[0x0a00..0x0a02],
        [0xa9, 0x42]
    );
    let c = ok("* = $0A00\nBEQ done\nNOP\ndone: RTS\n");
    assert_eq!(c.core.memory[0x0a00..0x0a04], [0xf0, 0x01, 0xea, 0x60]);
}

#[test]
fn origin_byte_text_and_constants() {
    let c = ok(".org $1000\nCONST = $02\n.byte $01, CONST\n.text \"Hi\"\n");
    assert_eq!(c.core.memory[0x1000..0x1004], [1, 2, b'H', b'i']);
}

#[test]
fn every_addressing_mode() {
    for (line, bytes) in [
        ("LDA $10", &[0xa5, 0x10][..]),
        ("STA $10,X", &[0x95, 0x10]),
        ("LDX $10,Y", &[0xb6, 0x10]),
        ("LDA $1234", &[0xad, 0x34, 0x12]),
        ("LDA $1234,x", &[0xbd, 0x34, 0x12]),
        ("LDA $12,Y", &[0xb9, 0x12, 0x00]),
        ("LDA ( $10 , X )", &[0xa1, 0x10]),
        ("LDA ($10),y", &[0xb1, 0x10]),
        ("ASL A", &[0x0a]),
        ("asl $1234,X", &[0x1e, 0x34, 0x12]),
        ("JMP ($1234)", &[0x6c, 0x34, 0x12]),
        ("JMP $10", &[0x4c, 0x10, 0x00]),
        ("JSR $3000", &[0x20, 0x00, 0x30]),
        ("BIT $20", &[0x24, 0x20]),
        ("LDA 10", &[0xa5, 0x0a]),
        ("LDA $10+1", &[0xa5, 0x11]),
        ("LDA #<$1234", &[0xa9, 0x34]),
        ("LDA #>$1234", &[0xa9, 0x12]),
        ("BNE $0A00", &[0xd0, 0xfe]),
    ] {
        let c = ok(&format!("* = $0A00\n{line}\n"));
        assert_eq!(
            &c.core.memory[0x0a00..0x0a00 + bytes.len()],
            bytes,
            "{line}"
        );
    }
}

#[test]
fn a_label_known_later_takes_the_long_form() {
    let c = ok("* = $0A00\nLDA later\nlater = $10\n");
    assert_eq!(c.core.memory[0x0a00..0x0a03], [0xad, 0x10, 0x00]);
}

#[test]
fn macros() {
    let c = ok(".macro ldimm val\nLDA #val\n.endmacro\n* = $0200\nldimm $07\n");
    assert_eq!(c.core.memory[0x0200..0x0202], [0xa9, 0x07]);
    let pair = ".macro pair lo, hi\nLDA #lo\nLDX #hi\n.endmacro\n* = $0A00\n";
    let c = ok(&format!("{pair}pair 1, 2, 3\n"));
    assert_eq!(c.core.memory[0x0a00..0x0a04], [0xa9, 1, 0xa2, 2]);
    assert_eq!(
        refused(&format!("{pair}pair 1\n")),
        "macro pair needs 2 arguments, got 1"
    );
    assert_eq!(
        refused(&format!("{pair}pair\n")),
        "macro pair needs 2 arguments, got 0"
    );
}

#[test]
fn errors() {
    for (source, want) in [
        (".macro x\nLDA #$01\n", "missing .endmacro"),
        (
            "* = $0A00\nBEQ far\n* = $0B00\nfar: NOP\n",
            "branch out of range: far",
        ),
        ("XYZ\n", "unknown mnemonic: XYZ"),
        ("nonsense here\n", "unknown mnemonic: nonsense here"),
        (".text Hi\n", "invalid text: Hi"),
        ("* = nope\n", "invalid origin: * = nope"),
        ("LDA #missing\n", "undefined label: missing"),
        (".byte missing\n", "undefined label: missing"),
        ("LDA #1+x\n", "invalid offset: 1+x"),
        ("X = nope\n", "invalid constant: X = nope"),
        ("TAX #$01\n", "unknown mnemonic: TAX"),
        ("LDA A\n", "unknown mnemonic: LDA"),
        ("LDA ($1234)\n", "unknown mnemonic: LDA"),
        ("lda = 5\n", "a name cannot be an instruction: lda = 5"),
        ("LDA #$80000000\n", "value does not fit 16 bits: $80000000"),
        (
            ".include \"x.asm\"\n",
            "include requires a file path: x.asm",
        ),
        ("* = $A000\nZZZ\nGO\n", "unknown mnemonic: ZZZ"),
    ] {
        assert_eq!(refused(source), want, "{source}");
    }
}

#[test]
fn a_missing_value_is_named_as_such() {
    for line in [
        "JEQ", "JNE", "JCC", "JCS", "JMI", "JPL", "JVC", "JVS", "BNE", "LDA #", ".byte 1,",
    ] {
        assert_eq!(refused(&format!("{line}\n")), "missing value", "{line}");
    }
    assert_eq!(refused("LDA <\n"), "undefined label: <");
    assert_eq!(refused("JMP\n"), "unknown mnemonic: JMP");
}

#[test]
fn names_may_have_any_length() {
    let c = ok("* = $0B00\nHFG = $1B\nhbg = $1C\nN = 5\n  LDA #N\n  STA HFG\n  LDX hbg\n");
    assert_eq!(
        c.core.memory[0x0b00..0x0b06],
        [0xa9, 5, 0x85, 0x1b, 0xa6, 0x1c]
    );
    ok("\n; only a comment\n* = $0600\nNOP\n");
}

#[test]
fn go_runs_the_program() {
    assert_eq!(ok("* = $A000\nLDA #$42\nRTS\nGO\n").core.a, 0x42);
    assert_eq!(ok("* = $2000\nLDA #$07\nRTS\ngo $2000\n").core.a, 0x07);
    assert_eq!(ok("* = $A000\nLDA #$42\nRTS\n").core.a, 0);
    assert_eq!(refused("NOP\nGO nowhere\n"), "undefined label: nowhere");
}

#[test]
fn the_first_origin_is_returned() {
    let mut c = Cpu::new();
    assert_eq!(
        assemble(&mut c, b"* = $A000\nNOP\n* = $B000\nNOP\n").unwrap(),
        0xa000
    );
    assert_eq!(assemble(&mut c, b"LDA #$01\n").unwrap(), 0x0a00);
}

#[test]
fn character_literals() {
    let c = ok(
        "* = $0A00\nLDA #'H'\nCMP #';' ; note\nLDX #'\"'\nLDY #' '\n.byte 'a',',','''\n.text \"it's;\"\n",
    );
    let want = [
        0xa9, 0x48, 0xc9, 0x3b, 0xa2, 0x22, 0xa0, 0x20, b'a', b',', b'\'', b'i', b't', b'\'', b's',
        b';',
    ];
    assert_eq!(c.core.memory[0x0a00..0x0a10], want);
    for literal in ["'HI'", "''", "'é'"] {
        assert!(refused(&format!("LDA #{literal}\n")).contains(literal));
    }
}

#[test]
fn includes_resolve_from_the_file_that_has_them() {
    let dir = Dir::new("nested");
    dir.write("sub/inner.asm", "IMMVAL = $07\n");
    dir.write("sub/outer.asm", ".include \"inner.asm\"");
    let main = dir.write(
        "main.asm",
        "* = $A000\n.include \"sub/outer.asm\"\nLDA #IMMVAL\n",
    );
    let mut c = Cpu::new();
    assert_eq!(assemble_file(&mut c, &main).unwrap(), 0xa000);
    assert_eq!(c.core.memory[0xa000..0xa002], [0xa9, 0x07]);
}

#[test]
fn a_missing_include_and_a_cycle_fail() {
    let dir = Dir::new("cycle");
    let a = dir.write("a.asm", "NOP\n.include \"b.asm\"\n");
    dir.write("b.asm", ".include \"a.asm\"\n");
    let missing = dir.write("missing.asm", "NOP\n.include \"no-such.asm\"\n");
    let mut c = Cpu::new();
    c.core.memory[0] = 0xaa;
    for (path, want) in [
        (&a, "include cycle: b.asm".to_string()),
        (&missing, "cannot include: no-such.asm".to_string()),
        (
            &dir.0.join("gone.asm"),
            format!(
                "open {}/gone.asm: no such file or directory",
                dir.0.display()
            ),
        ),
        (&dir.0, format!("read {}: is a directory", dir.0.display())),
    ] {
        assert_eq!(assemble_file(&mut c, path).unwrap_err().to_string(), want);
        assert_eq!(c.core.memory[0], 0xaa);
    }
}

fn rooted(source: &str, dir: &Path, root: Option<&Path>) -> Result<u8, String> {
    let mut c = Cpu::new();
    let options = Options {
        dir: Some(dir),
        root,
        allow: None,
        ..Default::default()
    };
    let source = format!("* = $A000\n.include \"{source}\"\nLDA #VALUE\n");
    match assemble_with(&mut c, source.as_bytes(), &options) {
        Ok(_) => Ok(c.core.memory[0xa001]),
        Err(err) => Err(err.to_string()),
    }
}

#[test]
fn slash_paths_resolve_from_the_root() {
    let root = Dir::new("rooted");
    let host = root.write("lib/v.asm", "VALUE = $42\n");
    root.write("a/v.asm", "VALUE = $99\n");
    root.write("a/b/unused.asm", "");
    let dir = root.0.join("a/b");
    for path in [
        "/lib/v.asm",
        "/../lib/v.asm",
        "/a/../lib/./v.asm",
        "//lib/v.asm",
    ] {
        assert_eq!(rooted(path, &dir, Some(&root.0)), Ok(0x42), "{path}");
    }
    assert_eq!(rooted("../v.asm", &dir, Some(&root.0)), Ok(0x99));
    // With no root a slash path is a path of the host.
    assert_eq!(rooted(host.to_str().unwrap(), &dir, None), Ok(0x42));
    let err = rooted("/nosuch.asm", &dir, Some(&root.0));
    assert_eq!(err, Err("cannot include: /nosuch.asm".into()));
}

#[test]
fn an_include_outside_the_allowed_directories_fails() {
    let root = Dir::new("allowed");
    root.write("in/v.asm", "VALUE = $42\n");
    root.write("out/v.asm", "VALUE = $99\n");
    let inside = root.0.join("in");
    let allow = |path: &Path| path.starts_with(&inside);
    let options = Options {
        dir: Some(&inside),
        root: None,
        allow: Some(&allow),
        ..Default::default()
    };
    let mut c = Cpu::new();
    assemble_with(&mut c, b".include \"v.asm\"\n", &options).unwrap();
    let err = assemble_with(&mut c, b".include \"../out/v.asm\"\n", &options).unwrap_err();
    assert_eq!(
        err.to_string(),
        "include outside the allowed directories: ../out/v.asm"
    );
}

#[test]
fn overlay_segments_share_the_window() {
    let source = b"* = $0A00
  JSR first
.overlay 0
first:
  LDA #$01
  RTS
.overlay 1
second:
  LDA #$02
  JMP first
.overlay
  RTS
";
    let mut c = Cpu::new();
    let (origin, segments) = assemble_overlays(&mut c, source, &Options::default()).unwrap();
    let hi = OVERLAY_BASE.to_be_bytes()[0];
    assert_eq!(origin, 0x0a00);
    assert_eq!(segments.len(), 2);
    assert_eq!(
        (segments[0].n, &segments[0].bytes[..]),
        (0, &[0xa9, 0x01, 0x60][..])
    );
    assert_eq!(
        (segments[1].n, &segments[1].bytes[..]),
        (1, &[0xa9, 0x02, 0x4c, 0x00, hi][..])
    );
    // Main memory holds the call and the RTS after the sections.
    assert_eq!(c.core.memory[0x0a00..0x0a04], [0x20, 0x00, hi, 0x60]);
    assert_eq!(c.core.memory[usize::from(OVERLAY_BASE)], 0);
}

#[test]
fn a_segment_goes_on_where_it_was() {
    let source =
        b"* = $0A00\n.overlay 0\n  NOP\n.overlay 1\n  CLC\n.overlay 0\n  SEC\n* = $0B00\n  CLI\n";
    let mut c = Cpu::new();
    let (_, segments) = assemble_overlays(&mut c, source, &Options::default()).unwrap();
    assert_eq!(
        (&segments[0].bytes[..], &segments[1].bytes[..]),
        (&[0xea, 0x38][..], &[0x18][..])
    );
    assert_eq!(c.core.memory[0x0b00], 0x58); // an origin goes back to main memory
}

#[test]
fn overlay_errors() {
    let long = format!(
        "NOP\n.overlay 0\n{}",
        "  .byte 1\n".repeat(usize::from(OVERLAY_SIZE) + 1)
    );
    for (source, want) in [
        (long.as_str(), "overlay 0 exceeds the window"),
        (
            "* = $87FE\n  NOP\n  NOP\n  NOP\n.overlay 0\n  NOP\n",
            "the program passes the overlay window at $7800",
        ),
        (
            "* = $0A00\nNOP\n* = $F000\nNOP\n.overlay 0\nNOP\n",
            "the program passes the overlay window at $7800",
        ),
    ] {
        let mut c = Cpu::new();
        let err = assemble_overlays(&mut c, source.as_bytes(), &Options::default()).unwrap_err();
        assert_eq!(err.to_string(), want);
        assert_eq!(c.core, Cpu::new().core);
    }
    assert_eq!(
        refused("* = $0A00\n.overlay 0\n  NOP\n"),
        "overlay segments need the OS loader"
    );
}

#[test]
fn white_space_and_case() {
    let c = ok(
        "\u{a0}* =\t$0A00\u{3000}\r\n .Byte 1 ,\t2\r\nloop:lda\t#'a'\r\n.TEXT  \"x y\"\r\nBNE loop\n",
    );
    assert_eq!(
        c.core.memory[0x0a00..0x0a09],
        [1, 2, 0xa9, b'a', b'x', b' ', b'y', 0xd0, 0xf9]
    );
}

/// `.need` keeps lines that something above uses (ADR 0164).
#[test]
fn needs_keep_what_is_used() {
    let used = "* = $0A00\n  JSR a\n.need a\na:\n  LDA b+1,X\n.need b\nb: RTS\n.endneed\n";
    let c = ok(used);
    assert_eq!(
        c.core.memory[0x0a00..0x0a07],
        [0x20, 0x03, 0x0a, 0xbd, 0x07, 0x0a, 0x60]
    );
    let unused = "* = $0A00\n.need a b\n  BNE a\na:\n  NOP\n.endneed\n  RTS\n";
    assert_eq!(ok(unused).core.memory[0x0a00..0x0a02], [0x60, 0]);
    // A use that comes too late finds nothing.
    let late = "* = $0A00\n.need a\na:\n  NOP\n.endneed\n  JSR a\n";
    assert_eq!(refused(late), "undefined label: a");
}

/// A name keeps the length that the first pass gave it (ADR 0171).
#[test]
fn a_constant_below_its_use_does_not_move_the_labels() {
    let c =
        ok("* = $0A00\n  LDA late\n  LDA late,X\n  JMP end\nlate = $10\n  LDA late\nend: RTS\n");
    assert_eq!(
        c.core.memory[0x0a00..0x0a0d],
        [
            0xad, 0x10, 0, 0xbd, 0x10, 0, 0x4c, 0x0c, 0x0a, 0xad, 0x10, 0, 0x60
        ]
    );
    let c = ok("* = $0A00\n  LDA <end+1\n  JMP end\nend: RTS\n");
    assert_eq!(
        c.core.memory[0x0a00..0x0a07],
        [0xad, 7, 0, 0x4c, 6, 0x0a, 0x60]
    );
    // Other uses above do not count.
    let c = ok("* = $0A00\n  LDA #late\n  LDA (late),Y\nlate = $10\n  LDA late\n");
    assert_eq!(
        c.core.memory[0x0a00..0x0a06],
        [0xa9, 0x10, 0xb1, 0x10, 0xa5, 0x10]
    );
    let below = "STY late,X\nlate = $10\n";
    assert_eq!(refused(below), "must be defined above: late");
}

#[test]
fn a_name_has_one_value() {
    assert_eq!(refused("a = 1\n  LDA a\na = $1000\n"), "defined twice: a");
    assert_eq!(refused("a: NOP\na: NOP\n"), "defined twice: a");
    assert_eq!(
        ok("a = 1\na = 1\n  LDA a\n").core.memory[0x0a00..0x0a02],
        [0xa5, 1]
    );
}

/// A branch with a J is as long as it must be (ADR 0172).
#[test]
fn branches_grow_when_they_must() {
    let c = ok("* = $0A00\nup:\n  JEQ end\n  jne up\nend: RTS\n");
    assert_eq!(c.core.memory[0x0a00..0x0a05], [0xf0, 2, 0xd0, 0xfc, 0x60]);

    let filled = |n: usize| {
        let nops = "NOP\n".repeat(n);
        ok(&format!(
            "* = $0A00\nup:\n  JCS end\n{nops}end: RTS\n  JMP end\n"
        ))
    };
    assert_eq!(filled(127).core.memory[0x0a00..0x0a03], [0xb0, 127, 0xea]);
    let c = filled(128);
    assert_eq!(
        c.core.memory[0x0a00..0x0a06],
        [0x90, 3, 0x4c, 0x85, 0x0a, 0xea]
    );
    // The label behind it has moved.
    assert_eq!(c.core.memory[0x0a85..0x0a89], [0x60, 0x4c, 0x85, 0x0a]);

    // The inner one grows, and then the outer one does not reach either.
    let (few, many) = ("NOP\n".repeat(60), "NOP\n".repeat(128));
    let c = ok(&format!(
        "* = $0A00\n  JMI a\n{few}  JPL b\n{few}  NOP\n  NOP\n  NOP\na:\n{many}b: RTS\n"
    ));
    assert_eq!(c.core.memory[0x0a00..0x0a05], [0x10, 3, 0x4c, 0x85, 0x0a]);
    assert_eq!(c.core.memory[0x0a41..0x0a44], [0x30, 3, 0x4c]);

    // Backward too.
    let c = ok(&format!("* = $0A00\nup:\n{many}  JVC up\n"));
    assert_eq!(c.core.memory[0x0a80..0x0a85], [0x70, 3, 0x4c, 0, 0x0a]);
}

/// Where a value or a place must be known, a branch whose target is not is long.
#[test]
fn a_branch_is_long_where_a_value_must_be_known() {
    let long = [0xd0, 3, 0x4c];
    for between in ["n = here", "* = $0A20", ".overlay 1\n  NOP\n.overlay"] {
        let source = format!("* = $0A00\n  JEQ end\nhere:\n{between}\nend: RTS\n");
        let mut c = Cpu::new();
        assemble_overlays(&mut c, source.as_bytes(), &Options::default()).unwrap();
        assert_eq!(c.core.memory[0x0a00..0x0a03], long, "{between}");
    }
    for operand in ["end+1", "9end"] {
        let source = format!("* = $0A00\n  JEQ {operand}\nend:\n9end: RTS\n");
        assert_eq!(ok(&source).core.memory[0x0a00..0x0a03], long, "{operand}");
    }
    assert_eq!(
        ok("* = $0A00\n  JEQ end\nn = 5\nend: RTS\n").core.memory[0x0a00],
        0xf0
    );
    assert_eq!(
        ok("* = $01F0\n  JEQ end\nend: RTS\n").core.memory[0x01f0],
        0xd0
    );
    assert_eq!(refused("  JEQ nowhere\n"), "undefined label: nowhere");
    assert_eq!(refused("  JEQ $10,X\n"), "unknown mnemonic: JEQ");
    assert_eq!(
        refused("JEQ = 1\n"),
        "a name cannot be an instruction: JEQ = 1"
    );
    // It can be all that uses a routine.
    let c = ok("* = $0A00\n  JEQ a\n.need a\na: RTS\n.endneed\n");
    assert_eq!(c.core.memory[0x0a00..0x0a03], [0xf0, 0, 0x60]);
}

/// `JRA` is `BRA` where that is as fast as `JMP`: in a page, and in reach.
#[test]
fn a_jump_of_the_65c02_is_as_short_as_it_can_be() {
    let options = Options {
        cmos: true,
        ..Options::default()
    };
    let built = |source: &str| {
        let mut c = Cpu::new();
        assemble_overlays(&mut c, source.as_bytes(), &options).unwrap();
        c.core.memory[0x0a00..0x0c00].to_vec()
    };
    let after = |n: usize| {
        let nops = "NOP\n".repeat(n);
        built(&format!("* = $0A00\n  JRA end\n{nops}end: RTS\n"))
    };
    assert_eq!(after(127)[..3], [0x80, 127, 0xea]);
    assert_eq!(after(128)[..4], [0x4c, 0x83, 0x0a, 0xea]);
    // The label is in reach but in the next page.
    let nops = "NOP\n".repeat(0xf8);
    let source = |end: &str| format!("* = $0A00\n{nops}  JRA end\n{end}end: RTS\n");
    assert_eq!(built(&source("NOP\n"))[0xf8..0xfb], [0x80, 1, 0xea]);
    let far = "NOP\n".repeat(6);
    assert_eq!(built(&source(&far))[0xf8..0xfb], [0x4c, 0x01, 0x0b]);
    // The label is in the next page only until the branch before it has grown.
    let (before, between) = ("NOP\n".repeat(0x80), "NOP\n".repeat(0x79));
    let source = format!("* = $0A00\n  JCS far\n{between}  JRA a\n{before}a: RTS\nfar: RTS\n");
    assert_eq!(built(&source)[0x7e..0x81], [0x4c, 0x01, 0x0b]);
    let source = format!(
        "* = $0A80\n  JCS far\n{between}  JRA a\n  NOP\n  NOP\n  NOP\na: RTS\n{before}far: RTS\n"
    );
    assert_eq!(built(&source)[0x7f + 0x7f..][..2], [0x80, 3]);
    // A value that must be known does not make it long, as it does a `JEQ`.
    let source = "* = $0A00\nhere:\n  JRA end\nn = here\nend: RTS\n";
    assert_eq!(built(source)[..3], [0x80, 0, 0x60]);
    assert_eq!(refused("  JRA $0A00\n"), "unknown mnemonic: JRA");
}

/// What the assembler of the machine refuses, this one does too (ADR 0169).
#[test]
fn what_cannot_be_encoded_is_refused() {
    for (source, want) in [
        ("STX $1234,X\n", "unknown mnemonic: STX"),
        ("LDX $1234,X\n", "unknown mnemonic: LDX"),
        ("ASL $10,Y\n", "unknown mnemonic: ASL"),
        ("NOP ($12),Y\n", "unknown mnemonic: NOP"),
        ("JMP ($12,X)\n", "unknown mnemonic: JMP"),
        ("LDA #300\n", "value does not fit a byte: 300"),
        ("LDA ($100),Y\n", "value does not fit a byte: $100"),
        (".byte 1, $FF+1\n", "value does not fit a byte: $FF+1"),
        ("LDA 70000\n", "value does not fit 16 bits: 70000"),
        ("LDA $1+65536\n", "value does not fit 16 bits: 65536"),
        ("X = $10000\n", "value does not fit 16 bits: $10000"),
        ("NOP\n* = $0900\nNOP\n", "origin moves backwards"),
        ("NOP\n* = $0B00\nNOP\n", "origin moves backwards"),
        (
            "* = $0B00\nNOP\nNOP\n* = $0B01\nNOP\n",
            "origin moves backwards",
        ),
        ("* = $FFFF\nLDA #1\n", "the program passes $FFFF"),
        ("* = $FFFF\nNOP\nNOP\n", "the program passes $FFFF"),
        (".need\n", "invalid .need: .need"),
        (".need a,b\n", "invalid .need: .need a,b"),
        (".endneed x\n", "invalid .endneed: .endneed x"),
        ("l: BNE l,X\n", "unknown mnemonic: BNE"),
        ("l: .byte 1\n", "unknown mnemonic: .byte 1"),
        (".overlay x\n", "invalid overlay: .overlay x"),
        (".overlay 32\n", "an overlay is 0 to 31: .overlay 32"),
    ] {
        assert_eq!(refused(source), want, "{source}");
    }
    // The last byte of memory can be used, and an offset can go back.
    let c = ok("* = $FFFE\nhere:\n.byte 1, 2\n");
    assert_eq!(c.core.memory[0xfffe..], [1, 2]);
    assert_eq!(ok("* = $0A05\nl: JMP l+65535\n").core.memory[0x0a06], 4);
}

#[test]
fn a_source_without_an_origin_starts_at_its_default() {
    assert_eq!(ok("LDA #$01\n").core.memory[0x0a00..0x0a02], [0xa9, 1]);
}

#[test]
fn names_are_labels_and_constants_that_can_be_addresses() {
    let source = b"KOUT = $FFD2\nCOUNT = $10\n* = $A000\nmain:\n JSR KOUT\nloop: BNE loop\n.overlay 1\nfar: RTS\n.overlay\n";
    let found = names(source, &Options::default()).unwrap();
    let pairs = |names: &[(String, u16)]| -> Vec<String> {
        let texts = names.iter().map(|(name, at)| format!("{name} {at:04X}"));
        texts.collect()
    };
    assert_eq!(pairs(&found.labels), ["main A000", "loop A003"]);
    assert_eq!(pairs(&found.constants), ["KOUT FFD2"]);
    assert_eq!(found.end, 0xa005);
}

#[test]
fn routines_are_what_a_program_calls() {
    let source = b"* = $A000\nmain:\n JSR sub\n LDA #<late\n JSR $FFD2\nloop: BNE loop\nsub: RTS\nlate: RTS\ntable:\n.byte <held, >held\nheld: RTS\n JMP tail\nother: JSR other\ntail: RTS\n.overlay 1\nfar: JSR far\n JSR sub\n.overlay\n RTS\n";
    let found = routines(source, &Options::default()).unwrap();
    let names: Vec<_> = found.list.iter().map(|r| (&r.name[..], r.addr)).collect();
    assert_eq!(
        names,
        [
            ("main", 0xa000),
            ("sub", 0xa00a),
            ("late", 0xa00b),
            ("held", 0xa00e),
            ("other", 0xa012),
            ("tail", 0xa015)
        ]
    );
    assert_eq!((found.origin, found.end), (0xa000, 0xa017));
}

/// The file, line, address and segment of each instruction; `?` for a branch.
fn spots(source: &str, dir: &Path) -> Vec<String> {
    let options = Options {
        dir: Some(dir),
        ..Options::default()
    };
    let found = listing(source.as_bytes(), &dir.join("top.asm"), &options).unwrap();
    let text = |spot: &six_assemble::Spot| {
        let file = found.files[spot.file].strip_prefix(dir).unwrap();
        let segment = spot.segment.map_or(String::new(), |n| format!("/{n}"));
        let branch = if spot.branch { "?" } else { "" };
        format!(
            "{}:{} {:04X}{segment}{branch}",
            file.display(),
            spot.line,
            spot.addr
        )
    };
    found.spots.iter().map(text).collect()
}

#[test]
fn a_listing_says_where_each_instruction_comes_from() {
    let dir = Dir::new("listing");
    fs::write(dir.0.join("sub.asm"), "; a comment\n\nsub:\n  RTS\n").unwrap();
    let source = "; first\n.macro twice n\n  LDA #n\n  LDX #n\n.endmacro\n* = $A000\nmain: NOP ; here\n  twice 3\n.include \"sub.asm\"\n.byte 1, 2\n.text \"ab\"\nloop: BNE loop\n  JEQ main\n.need none\n  INX\n.endneed\n.overlay 1\n  INY\n.overlay\n  RTS\n";
    assert_eq!(
        spots(source, &dir.0),
        [
            "top.asm:7 A000",
            "top.asm:8 A001",
            "top.asm:8 A003",
            "sub.asm:4 A005",
            "top.asm:12 A00A?",
            "top.asm:13 A00C?",
            "top.asm:18 7800/1",
            "top.asm:20 A00E"
        ]
    );
}

/// `mcc -g` says so in comments, for its own file only.
#[test]
fn marks_name_the_lines_of_another_source() {
    let dir = Dir::new("marks");
    fs::create_dir_all(dir.0.join("lib")).unwrap();
    fs::write(dir.0.join("sub.asm"), "  RTS\n").unwrap();
    let source = "* = $A000\n  NOP\n;@7 p.c\n  NOP\n  NOP\n;@9 x/../lib/h.h\n  NOP\n.include \"sub.asm\"\n  NOP\n;@0\n  NOP\n";
    assert_eq!(
        spots(source, &dir.0),
        [
            "top.asm:2 A000",
            "p.c:7 A001",
            "p.c:7 A002",
            "lib/h.h:9 A003",
            "sub.asm:1 A004",
            "lib/h.h:9 A005",
            "top.asm:11 A006"
        ]
    );
}

/// A mark can stand before several instructions, and a line of assembly has one
/// start. Notes are counted, so that a reader knows which came before.
#[test]
fn a_listing_says_where_lines_start() {
    let dir = Dir::new("starts");
    let source = "* = $A000\n.macro two\n  NOP\n  INX\n.endmacro\n  two\n;@7 p.c\n;@l 0 n i 0\nF_main:\n  NOP\n  NOP\n;@7 p.c\n  NOP\n;@e 0\n  NOP\n;@8 p.c\n.overlay 1\nF_far:\n  RTS\nFS_far = $04\n";
    let options = Options {
        dir: Some(&dir.0),
        ..Options::default()
    };
    let found = listing(source.as_bytes(), &dir.0.join("top.asm"), &options).unwrap();
    let starts: Vec<_> = found
        .spots
        .iter()
        .map(|s| (s.line, s.starts, s.notes))
        .collect();
    assert_eq!(
        starts,
        [
            (6, true, 0),
            (6, false, 0),
            (7, true, 1),
            (7, false, 1),
            (7, true, 1),
            (7, false, 2),
            (8, true, 2),
        ]
    );
    assert_eq!(found.notes, ["l 0 n i 0", "e 0"]);
    assert!(!found.spots[0].marked && found.spots[2].marked);
    let value = |name: &str| found.values.get(name).copied();
    assert_eq!(value("F_main"), Some(0xa002));
    assert_eq!((value("F_far"), value("FS_far")), (Some(0x7800), Some(4)));
    assert_eq!(found.segments.get("F_far"), Some(&1));
    assert_eq!(found.segments.get("F_main"), None);
}

/// The bytes of one instruction at $0A00 for the 65C02, or why it is refused.
fn cmos(line: &str) -> Result<Vec<u8>, String> {
    let options = Options {
        cmos: true,
        ..Options::default()
    };
    let source = format!("zp = $10\nfar = $1234\n* = $0A00\nhere: {line}\nend: BRK\n");
    let mut c = Cpu::new();
    c.core.memory.fill(0xea);
    assemble_with(&mut c, source.as_bytes(), &options).map_err(|err| err.to_string())?;
    let end = c.core.memory[0x0a00..].iter().position(|&b| b == 0);
    Ok(c.core.memory[0x0a00..0x0a00 + end.unwrap()].to_vec())
}

#[test]
fn the_65c02_has_more_instructions() {
    for (line, bytes) in [
        ("STZ zp", &[0x64, 0x10][..]),
        ("STZ zp,X", &[0x74, 0x10]),
        ("STZ far", &[0x9c, 0x34, 0x12]),
        ("stz far,X", &[0x9e, 0x34, 0x12]),
        ("TRB zp", &[0x14, 0x10]),
        ("TRB far", &[0x1c, 0x34, 0x12]),
        ("TSB zp", &[0x04, 0x10]),
        ("TSB far", &[0x0c, 0x34, 0x12]),
        ("PHX", &[0xda]),
        ("PHY", &[0x5a]),
        ("PLX", &[0xfa]),
        ("PLY", &[0x7a]),
        ("INC A", &[0x1a]),
        ("DEC A", &[0x3a]),
        ("BIT #1", &[0x89, 0x01]),
        ("BIT zp,X", &[0x34, 0x10]),
        ("BIT far,X", &[0x3c, 0x34, 0x12]),
        ("ORA (zp)", &[0x12, 0x10]),
        ("AND (zp)", &[0x32, 0x10]),
        ("EOR (zp)", &[0x52, 0x10]),
        ("ADC (zp)", &[0x72, 0x10]),
        ("STA (zp)", &[0x92, 0x10]),
        ("LDA (zp)", &[0xb2, 0x10]),
        ("CMP (zp)", &[0xd2, 0x10]),
        ("SBC (zp)", &[0xf2, 0x10]),
        ("JMP (far,X)", &[0x7c, 0x34, 0x12]),
        ("JMP (far)", &[0x6c, 0x34, 0x12]),
        ("BRA here", &[0x80, 0xfe]),
        ("RMB0 zp", &[0x07, 0x10]),
        ("SMB7 zp", &[0xf7, 0x10]),
        ("BBR1 zp,here", &[0x1f, 0x10, 0xfd]),
        ("BBS6 zp , here", &[0xef, 0x10, 0xfd]),
        ("WAI", &[0xcb]),
        ("STP", &[0xdb]),
        // and the old ones
        ("LDA (zp),Y", &[0xb1, 0x10]),
        ("STA far", &[0x8d, 0x34, 0x12]),
    ] {
        assert_eq!(cmos(line).as_deref(), Ok(bytes), "{line}");
    }
    let refusals = [
        ("STZ #1", "unknown mnemonic: STZ"),
        ("LDX (zp)", "unknown mnemonic: LDX"),
        ("BBR1 zp", "unknown mnemonic: BBR1"),
        ("BBR1 zp,far", "branch out of range: far"),
        ("RMB8 zp", "unknown mnemonic: RMB8 zp"),
        ("RMB1 far", "value does not fit a byte: far"),
    ];
    for (line, want) in refusals {
        assert_eq!(cmos(line), Err(want.into()), "{line}");
    }
}

#[test]
fn the_machines_assembler_refuses_the_65c02() {
    for (line, want) in [
        ("STZ $10", "unknown mnemonic: STZ"),
        ("LDA ($10)", "unknown mnemonic: LDA"),
        ("JMP ($1234,X)", "unknown mnemonic: JMP"),
        ("INC A", "unknown mnemonic: INC"),
        ("RMB0 $10", "unknown mnemonic: RMB0 $10"),
    ] {
        assert_eq!(refused(line), want);
    }
    // They can be names there, but not for the 65C02.
    assert_eq!(ok("STZ = 3\nLDA #STZ\n").core.memory[0x0a01], 3);
    let options = Options {
        cmos: true,
        ..Options::default()
    };
    let named = assemble_with(&mut Cpu::new(), b"STZ = 3\n", &options);
    let err = named.unwrap_err().to_string();
    assert_eq!(err, "a name cannot be an instruction: STZ = 3");
}
