//! The commands of the resident monitor.

mod common;

use common::*;
use six_assemble::assemble_file;
use six_computer::{Computer, HostedOptions, KEY_WAIT, REQ_BYTE};
use six_cpu::{Core, Stop};
use six_monitor::MON;
use six_testroot::repository;

fn bank_mut(s: &mut Session, n: u8) -> &mut [u8; 0x10000] {
    s.h.computer.cpu.bus.bank_mut(n).unwrap()
}

#[test]
fn bank_lines() {
    let mut s = monitor();
    bank_mut(&mut s, 1)[0x2000..0x2002].copy_from_slice(&[0x48, 0x49]);
    for i in 0..10 {
        bank_mut(&mut s, 2)[usize::from(0xfff8_u16.wrapping_add(i))] = i as u8;
    }
    let registers = s.enter("R");
    for (line, want) in [
        ("1/2000.2001", "1/2000: 48 49\n"),
        ("1/2000", "1/2000: 48\n"),
        (
            "2/FFF8.0001",
            "2/FFF8: 00 01 02 03 04 05 06 07\n2/0000: 08 09\n",
        ),
        (" 1/2000.2000", "1/2000: 48\n"),
        ("0/0", "0/0000: "),
        ("4/400", "invalid command: 4/400\n"),
        ("1/G", "invalid command: 1/G\n"),
        ("1/12345", "invalid command: 1/12345\n"),
        ("1/0.G", "invalid command: 1/0.G\n"),
        ("1/0: ZZ", "invalid command: 1/0: ZZ\n"),
        ("1/0:", "invalid command: 1/0:\n"),
        ("1/G: 01", "invalid command: 1/G: 01\n"),
    ] {
        let got = s.enter(line);
        assert!(got.contains(want), "{line}: {got:?}");
    }
    assert_eq!(s.enter("R"), registers);
}

#[test]
fn bank_deposits() {
    let mut s = monitor();
    s.enter("3/FFFF: 0F 10");
    assert_eq!(
        (s.bank(3)[0xffff], s.bank(3)[0], s.memory(0)),
        (0x0f, 0x10, 0)
    );
    s.enter("0/A00: A9 42");
    assert_eq!(s.bytes(0x0a00, 2), [0xa9, 0x42]);
    s.enter("0/F000: 00");
    assert!(!s.enter("0/F000").contains("0/F000: 00"));
    assert!(s.enter("0/A00.B01").contains("0/0A00: A9 42"));
}

#[test]
fn there_are_no_file_commands() {
    let mut s = monitor();
    let before = s.memory(0xa000);
    for line in [
        "A /a.asm",
        "RUN /a.asm",
        "L /in.bin",
        "S A00.AFF /out",
        "RUN",
        "L",
        "S",
    ] {
        let got = s.enter(line);
        assert!(got.contains(&format!("invalid command: {line}")), "{got:?}");
    }
    assert_eq!(s.memory(0xa000), before);
    s.poke(0x0a, &[0x5a]);
    assert!(s.enter("A").contains("$000A: 5A"));
}

/// The rows of a listing.
fn listing(got: &str) -> Vec<&str> {
    got.lines().filter(|line| line.starts_with('$')).collect()
}

#[test]
fn listings_match_the_processor_s() {
    for [low, high] in [[0x12, 0x34], [0xf0, 0x00], [0x7f, 0xff]] {
        let mut s = monitor();
        for op in 0..=255 {
            s.poke(0xa000, &[op, low, high]);
            let want = s.h.computer.cpu.core.disassemble(0xa000, 0xa000);
            assert_eq!(listing(&s.enter("D A000")), want, "{op:02X}");
        }
    }
}

#[test]
fn long_listings_and_the_end_of_memory() {
    let mut s = monitor();
    s.poke(0xfffe, &[0xea, 0xa9]);
    s.poke(0, &[0x42, 0x60]);
    let want = s.h.computer.cpu.core.disassemble(0xfffe, 0x0001);
    assert_eq!(listing(&s.enter("D FFFE.0001")), want);
    // Longer than a slice of the host.
    let got = s.enter("D 1800.1FFF");
    let rows = listing(&got);
    assert!(
        rows.len() == 2048 && rows[2047].starts_with("$1FFF:"),
        "{}",
        rows.len()
    );
}

/// The listing of each documented opcode at $A000 with the operand $12 $34, and
/// its number of bytes.
fn documented() -> Vec<(u8, String, usize)> {
    let mut core = Core::new();
    let mut found = Vec::new();
    for op in 0..=255 {
        core.memory[0xa000..0xa003].copy_from_slice(&[op, 0x12, 0x34]);
        let row = core.disassemble(0xa000, 0xa000).remove(0);
        let bytes = row[7..17].split_whitespace().count();
        if !row.contains(".BYTE") {
            found.push((op, row[17..].to_owned(), bytes));
        }
    }
    found
}

#[test]
fn the_tables_hold_every_documented_opcode() {
    const NAMES: usize = 56;
    let computer = Computer::new();
    let rom = &computer.cpu.core.memory[0xd000..0xe400];
    let at = rom.windows(9).position(|w| w == b"ADCANDASL").unwrap();
    let (names, indexes) = rom[at..].split_at(NAMES * 3);
    let documented = documented();
    assert_eq!(documented.len(), 151);
    for op in 0..=255 {
        let index = usize::from(indexes[usize::from(op)]);
        match documented.iter().find(|row| row.0 == op) {
            Some((_, text, _)) => {
                assert_eq!(&names[index * 3..][..3], &text.as_bytes()[..3], "{op:02X}");
            }
            None => assert_eq!(index, 0xff, "{op:02X}"),
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    let bytes: Vec<_> = bytes.iter().map(|b| format!("{b:02X}")).collect();
    bytes.join(" ")
}

#[test]
fn every_listing_assembles() {
    let mut s = monitor();
    for (op, text, n) in documented() {
        let want = &[op, 0x12, 0x34][..n];
        s.poke(0xa000, &[0; 3]);
        let got = s.enter(&format!("A000: {text}"));
        assert_eq!(s.bytes(0xa000, n), want, "{text}");
        let echo = format!("$A000: {}\n${:04X}: ", hex(want), 0xa000 + n);
        assert!(got.contains(&echo), "{text}: {got:?}");
        s.enter("");
    }
}

#[test]
fn assembly_modes() {
    for (line, want) in [
        ("LDA 10", &[0xa5, 0x10][..]),
        ("LDA 0010", &[0xa5, 0x10]),
        ("LDA $1234", &[0xad, 0x34, 0x12]),
        ("lda #1", &[0xa9, 0x01]),
        ("LDA # $1FF", &[0xa9, 0xff]),
        ("LDA 10,X", &[0xb5, 0x10]),
        ("LDA 10,Y", &[0xb9, 0x10, 0x00]),
        ("LDX 10,Y", &[0xb6, 0x10]),
        ("LDA 1234,x", &[0xbd, 0x34, 0x12]),
        ("LDA (10,X)", &[0xa1, 0x10]),
        ("LDA ( 10 ) , Y", &[0xb1, 0x10]),
        ("JMP (1234)", &[0x6c, 0x34, 0x12]),
        ("JMP 10", &[0x4c, 0x10, 0x00]),
        ("JSR FFD2", &[0x20, 0xd2, 0xff]),
        ("ASL A", &[0x0a]),
        ("ASL $A", &[0x06, 0x0a]),
        ("ASL AB", &[0x06, 0xab]),
        ("RTS", &[0x60]),
        ("BNE A010", &[0xd0, 0x0e]),
        ("BNE 9FF0", &[0xd0, 0xee]),
        ("BCC A081", &[0x90, 0x7f]),
        ("BCS 9F82", &[0xb0, 0x80]),
    ] {
        let mut s = monitor();
        let got = s.enter(&format!("A000: {line}"));
        assert_eq!(s.bytes(0xa000, want.len()), want, "{line}: {got:?}");
    }
}

#[test]
fn assembly_refuses() {
    for line in [
        "BNE A100",
        "BNE A082",
        "BNE 9F81",
        "ZZZ",
        "LDA",
        "LSR",
        "LDA #",
        "LDA 12345",
        "LDX 10,X)",
        "STA #1",
        "LDA (10),X",
        "JMP (10,X)",
        "A9 4X",
        "A9 4G",
    ] {
        let mut s = monitor();
        let line = format!("A000: {line}");
        let got = s.enter(&line);
        assert!(got.contains(&format!("invalid command: {line}")), "{got:?}");
        assert!(got.ends_with("\n* "), "{got:?}");
        assert_eq!(s.bytes(0xa000, 2), [0, 0], "{line}");
    }
}

#[test]
fn line_entry_takes_hex() {
    let mut s = monitor();
    s.enter("A00: LDA #1");
    let got = s.enter("A9,42 $60 0x0D 7");
    assert_eq!(
        s.bytes(0x0a00, 7),
        [0xa9, 0x01, 0xa9, 0x42, 0x60, 0x0d, 0x07]
    );
    assert!(got.contains("$0A02: A9 42 60 0D 07\n$0A07: "), "{got:?}");
    assert!(s.enter("A9 123").contains("invalid command: A9 123"));
    assert_eq!(s.memory(0x0a07), 0);
    // CLS ends it.
    assert!(s.enter("CLS").ends_with("\n* "));
}

#[test]
fn listing_and_assembly_ask_only_for_names() {
    let mut computer = Computer::new();
    computer.cpu.core.pc = MON;
    let mut keys = b"D A00.A10\rA00: LDA #01\rRTS\r\r".iter().copied();
    let mut next = || keys.next();
    let mut options = HostedOptions {
        read_key: Some(&mut next),
        ..HostedOptions::default()
    };
    let result = loop {
        let result = computer.run_hosted(0xffff, &mut options);
        let request = &mut computer.cpu.core.memory[REQ_BYTE];
        if *request != 37 {
            break result;
        }
        *request = 0;
    };
    let core = &computer.cpu.core;
    assert_eq!(
        (result.stop, core.pc, keys.len()),
        (Stop::Pause, KEY_WAIT, 0)
    );
    assert_eq!(core.memory[REQ_BYTE], 0);
    assert_eq!(core.memory[0x0a00..0x0a03], [0xa9, 0x01, 0x60]);
}

#[test]
fn the_monitor_keeps_the_zero_page_of_its_user() {
    let mut s = monitor();
    let page: Vec<u8> = (0xa0..0xaa).collect();
    s.poke(0, &page);
    for line in ["D A00.A08", "B00: LDA #1", ""] {
        s.enter(line);
    }
    assert_eq!(s.bytes(0, 10), page);
}

#[test]
fn go_sees_the_video_mode_and_returns_in_text() {
    let mut s = monitor();
    s.enter("A00: A5 28 85 50 60"); // LDA $28, STA $50
    s.enter("G A00");
    assert_eq!(s.memory(0x50), 0);
    s.enter("A00: 20 C3 FF 60"); // JSR KGRAPH
    s.enter("G A00");
    assert_eq!(s.memory(0x28), 0);
}

#[test]
fn go_tells_how_it_ended() {
    let mut s = monitor();
    s.enter("A00: A9 42 A2 07 60");
    assert!(s.enter("G A00").contains("A=$42"));
    assert_eq!((s.h.registers().a, s.h.registers().x), (0x42, 7));
    for (program, want) in [
        ("00", "\nBRK stopped execution\n"),
        ("02", "$02\n"),
        ("EA 4C 01 0A", "\nbreak\n"),
    ] {
        s.enter(&format!("A00: {program}"));
        let got = s.enter("G A00");
        assert!(got.contains(want), "{program}: {got:?}");
    }
}

#[test]
fn cls_clears_and_shows_the_registers() {
    let mut s = monitor();
    s.enter("A00: A9 42 60");
    s.enter("G A00");
    s.poke(0x26, &[0x1e]);
    s.poke(0x28, &[1]);
    let got = s.enter("cls  ");
    assert!(got.contains("A=$42") && got.ends_with("\n* "), "{got:?}");
    assert!(s.row(0).starts_with("A=$42 "), "{:?}", s.row(0));
    assert_eq!(s.row(1), "*");
    assert!((2..24).all(|r| s.row(r).is_empty()));
    let colors = &s.text_bank()[0x0b80..0x1300];
    // The cursor is at 82.
    assert!((0..colors.len()).all(|i| colors[i] == 0x70 || i == 82));
    assert_eq!((s.memory(0x28), s.memory(0x26)), (0, 0x70));
    assert_eq!(s.h.registers().a, 0x42);
}

#[test]
fn cls_needs_the_whole_word() {
    let mut s = monitor();
    s.poke(0x0c, &[0x5a]);
    assert!(s.enter("C").contains("$000C: 5A"));
    assert!(s.enter("CLSX").contains("invalid command: CLSX"));
}

/// The firmware never stores into ROM, and its only stores in the I/O page are
/// to switches and devices (ADR 0064).
#[test]
fn the_firmware_stores_nothing_into_rom() {
    let mut s = monitor();
    for line in ["D A000.A010", "A000: LDA #1", "", "CLS"] {
        s.enter(line);
    }
    let include = repository()
        .join("include/kernal.asm")
        .display()
        .to_string();
    let program = format!(
        ".include \"{include}\"\n* = $A000\n  JSR KCLS\n  LDA #$41\n  JSR KCHROUT\n  JSR KSCROLL\n  JSR KRSCROLL\n\
         \x20 LDA #<pal\n  STA PALPTR\n  LDA #>pal\n  STA PALPTRH\n  LDX #9\n  JSR KSETPAL\n\
         \x20 JSR KGRAPH\n  JSR KBCLS\n  LDA #10\n  STA BITX\n  LDA #0\n  STA BITXH\n  LDY #5\n  LDA #3\n  JSR KHPLOT\n\
         \x20 JSR KTEXT\n  LDA #$77\n  STA $A100\n  RTS\npal:\n  .byte 1, 2, 3, 255\n"
    );
    s.root.write("k.asm", program);
    assemble_file(&mut s.h.computer.cpu, &s.root.join("k.asm")).unwrap();
    s.enter("G A000");
    assert_eq!(s.memory(0xa100), 0x77);
    assert_eq!(s.h.computer.cpu.bus.lost_stores(), 0);
    s.h.computer.store(0xd000, 1);
    assert_eq!(s.h.computer.cpu.bus.lost_stores(), 1);
}
