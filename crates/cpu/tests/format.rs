//! Listings, state lines and hex bytes.

use go65_cpu::{Cpu, Error, parse_hex_bytes};

#[test]
fn listing_does_not_execute() {
    let mut c = Cpu::new();
    c.core.memory[0x0800..0x0802].copy_from_slice(&[0xa9, 0x42]);
    assert_eq!(
        c.core.disassemble(0x0800, 0x0801),
        ["$0800: A9 42     LDA #$42"]
    );
    assert_eq!((c.core.a, c.core.pc, c.core.cycles), (0, 0, 0));
}

#[test]
fn every_addressing_mode() {
    for (bytes, want) in [
        (&[0xea][..], "NOP"),
        (&[0x0a], "ASL A"),
        (&[0xa9, 0x42], "LDA #$42"),
        (&[0xa5, 0x10], "LDA $10"),
        (&[0xb5, 0x10], "LDA $10,X"),
        (&[0xb6, 0x10], "LDX $10,Y"),
        (&[0xad, 0x34, 0x12], "LDA $1234"),
        (&[0xbd, 0x34, 0x12], "LDA $1234,X"),
        (&[0xb9, 0x34, 0x12], "LDA $1234,Y"),
        (&[0xa1, 0x10], "LDA ($10,X)"),
        (&[0xb1, 0x10], "LDA ($10),Y"),
        (&[0x6c, 0x34, 0x12], "JMP ($1234)"),
        (&[0xd0, 0x7f], "BNE $0881"), // forward: 0800 + 2 + 127
        (&[0xd0, 0x80], "BNE $0782"), // backward: 0800 + 2 - 128
        (&[0x02], ".BYTE $02"),
    ] {
        let mut c = Cpu::new();
        c.core.memory[0x0800..0x0800 + bytes.len()].copy_from_slice(bytes);
        let lines = c.core.disassemble(0x0800, 0x0800);
        assert_eq!(lines.len(), 1);
        assert_eq!(&lines[0][17..], want);
    }
}

#[test]
fn listing_wraps_around_the_address_space() {
    let mut c = Cpu::new();
    c.core.memory[0xfffe..].fill(0xea);
    c.core.memory[..2].fill(0xea);
    let lines = c.core.disassemble(0xfffe, 0x0001);
    assert_eq!(lines.len(), 4);
    assert!(lines[0].starts_with("$FFFE:") && lines[3].starts_with("$0001:"));
}

#[test]
fn listing_all_of_memory_ends() {
    assert_eq!(Cpu::new().core.disassemble(0x0000, 0xffff).len(), 0x10000);
}

#[test]
fn state_shows_flags_and_cycles() {
    let mut c = Cpu::new();
    (c.core.a, c.core.pc, c.core.cycles) = (0x80, 0x1234, 7);
    (c.core.n, c.core.z) = (true, true);
    assert_eq!(c.core.format_state(), "A=$80 N=1 Z=1 PC=$1234 CYC=7");
    (c.core.n, c.core.z) = (false, false);
    assert_eq!(c.core.format_state(), "A=$80 N=0 Z=0 PC=$1234 CYC=7");
}

#[test]
fn hex_bytes() {
    assert_eq!(
        parse_hex_bytes("$41 0x42, 43\tFf 0X7").unwrap(),
        b"ABC\xff\x07"
    );
    assert_eq!(parse_hex_bytes("   ").unwrap(), b"");
    for (line, token) in [
        ("123", "123"),
        ("GG", "GG"),
        ("$", "$"),
        ("4 5 xyz", "xyz"),
        ("0x", "0x"),
        ("+1", "+1"),
        ("é", "é"),
    ] {
        let err = parse_hex_bytes(line).unwrap_err();
        assert_eq!(err, Error::InvalidByte(token.into()));
        assert_eq!(err.to_string(), format!("invalid byte: {token}"));
    }
}
