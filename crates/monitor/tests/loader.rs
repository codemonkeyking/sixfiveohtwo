//! The shell's image loader (ADR 0108).

mod common;

use common::*;
use six_assemble::Segment;
use six_osfs::build_image;
use six_testroot::repository;

/// An extended image, also where a plain one would do.
fn image(load: u16, main: &[u8], entry: u16, segments: &[(u8, &[u8])]) -> Vec<u8> {
    if segments.is_empty() {
        let mut out = vec![0xff, 0xff];
        for word in [load, main.len() as u16, entry] {
            out.extend(word.to_le_bytes());
        }
        return [&out, main, &[0]].concat();
    }
    let segment = |&(n, bytes): &(u8, &[u8])| Segment {
        n,
        bytes: bytes.to_vec(),
    };
    let segments: Vec<_> = segments.iter().map(segment).collect();
    build_image(load, main, entry, &segments)
}

fn with(segments: &[(u8, &[u8])]) -> Vec<u8> {
    image(0x0a00, &[0x60], 0x0a00, segments)
}

/// What a refused image must leave alone: program memory and the overlay banks.
fn state(s: &Session) -> [Vec<u8>; 3] {
    let main = s.bytes(0x0a00, 0xd000 - 0x0a00);
    [main.to_vec(), s.bank(2).to_vec(), s.bank(3).to_vec()]
}

#[track_caller]
fn loads(s: &mut Session, name: &str, entry: &str) {
    let got = s.enter(&format!("mon {name}"));
    assert!(
        got.ends_with(&format!("mon {name}\n${entry}\n* ")),
        "{got:?}"
    );
    s.enter("X");
}

#[track_caller]
fn refuses(s: &mut Session, name: &str, want: &str) {
    s.enter("cd nope"); // the status that the shell keeps is 1 before it, too
    let before = state(s);
    s.want(&format!("mon {name}"), &format!("mon: {name}: {want}\n"));
    assert!(state(s) == before, "{name} changed memory");
}

#[test]
fn main_bytes_and_segments_go_to_their_places() {
    let main = [0xa9, 0x2a, 0x60];
    let long = vec![0x77; 0x4000];
    let segments: [(u8, &[u8]); 6] = [
        (6, &long),
        (0, &[0x11, 0x22]),
        (31, &[0x33]),
        (4, &[0x44, 0x45, 0x46]),
        (5, &[0x55]),
        (3, &[0x66]),
    ];
    let mut s = os(&[("ov", image(0x0a00, &main, 0x0a00, &segments))]);
    // Segments 6 to 31 stay in the file (ADR 0130), wherever they are in it.
    let [mut memory, mut bank2, mut bank3] = state(&s);
    memory[..3].copy_from_slice(&main);
    bank3[..2].copy_from_slice(&[0x11, 0x22]);
    bank3[0xc000] = 0x66;
    bank2[0x8000..0x8003].copy_from_slice(&[0x44, 0x45, 0x46]);
    bank2[0xc000] = 0x55;
    loads(&mut s, "ov", "0A00");
    let got = state(&s);
    assert!(got[1] == bank2 && got[2] == bank3);
    // The shell's own region and what is above it change as it runs.
    let below = 0xbb00 - 0x0a00;
    assert!(got[0][..below] == memory[..below]);
}

#[test]
fn edges() {
    let span = [&b"\x00\xcf"[..], &[0; 0x101]].concat();
    let mut s = os(&[
        (
            "entry",
            &image(0x0a00, &[0xea, 0xa9, 0x01, 0x60], 0x0a01, &[])[..],
        ),
        ("top", b"\xff\xcf\x60"),    // the last byte below ROM
        ("one", b"\x00\x0a\x60"),    // the smallest image
        ("short", b"\x00\x0a"),      // an address and nothing
        ("rom", b"\x00\xd0\x60"),    // the first byte of ROM
        ("span", &span),             // runs into ROM
        ("os", b"\xff\x09\x01\x02"), // starts in the I/O page
        ("wrap", b"\xff\xff\x60"),   // $FFFF marks an extended image
        ("below", &image(0xbaff, &[0x60], 0xbaff, &[])),
        ("inside", &image(0xbb00, &[0x60], 0xbb00, &[])),
        ("tail", &image(0xbaff, &[0x60, 0x60], 0xbaff, &[])),
    ]);
    loads(&mut s, "entry", "0A01");
    // Looked at in the monitor: at the prompt the shell is back there (ADR 0144).
    s.enter("mon top");
    assert_eq!(s.memory(0xcfff), 0x60);
    s.enter("X");
    loads(&mut s, "one", "0A00");
    loads(&mut s, "below", "BAFF");
    for (name, want) in [
        ("short", "not an executable"),
        ("rom", "writes firmware at $D000"),
        ("span", "writes firmware at $D000"),
        ("os", "writes OS memory at $09FF"),
        ("wrap", "truncated image"),
        ("inside", "writes shell memory at $BB00"),
        ("tail", "writes shell memory at $BB00"),
    ] {
        refuses(&mut s, name, want);
    }
}

#[test]
fn bad_segments() {
    // A segment of $4001 bytes, which are not there.
    let big = |n| [&with(&[])[..9], &[1, n, 0x01, 0x40]].concat();
    let mut s = os(&[
        ("slot", &with(&[(0, &[0x11]), (32, &[0x22])])[..]),
        ("ten", &with(&[(0, &[0x11]), (200, &[0x22])])),
        ("big", &big(0)),
        ("fbig", &big(6)),
        ("cut", &with(&[(0, &[0x11, 0x22])])[..14]),
        ("fcut", &with(&[(0, &[0x11]), (6, &[0x22, 0x33])])[..17]),
    ]);
    for (name, want) in [
        ("slot", "overlay 32 has no slot in the store"),
        ("ten", "overlay 200 has no slot in the store"),
        ("big", "overlay 0 is larger than its slot"),
        ("fbig", "overlay 6 is larger than its slot"),
        ("cut", "truncated image"),
        ("fcut", "truncated image"),
    ] {
        refuses(&mut s, name, want);
    }
}

#[test]
fn a_source_with_overlays() {
    let mut s = os(&[
        (
            "ov.asm",
            "* = $0A00\n  LDA #$2A\n  RTS\n.overlay 0\n  LDA #$11\n.overlay 3\n  LDA #$44\n",
        ),
        (
            "fw.asm",
            "* = $0A00\n  RTS\n* = $F000\n  RTS\n.overlay 0\n  NOP\n",
        ),
    ]);
    loads(&mut s, "ov.asm", "0A00");
    assert_eq!(s.bytes(0x0a00, 3), [0xa9, 0x2a, 0x60]);
    assert_eq!(
        (&s.bank(3)[..2], s.bank(3)[0xc001]),
        (&[0xa9, 0x11][..], 0x44)
    );
    refuses(&mut s, "fw.asm", "writes firmware at $F000");
}

/// The loader and the runtime in examples/src/lib/crt.asm have a table of slots
/// each, which must agree (ADR 0091, ADR 0108).
#[test]
fn slots_agree_with_the_runtime() {
    let runtime = std::fs::read_to_string(repository().join("examples/src/lib/crt.asm")).unwrap();
    let slots = [
        (3, 0),
        (3, 0x4000),
        (3, 0x8000),
        (3, 0xc000),
        (2, 0x8000),
        (2, 0xc000),
    ];
    for (n, (bank, at)) in slots.into_iter().enumerate() {
        let mut s = os(&[("i", with(&[(n as u8, &[0xa5])]))]);
        loads(&mut s, "i", "0A00");
        assert_eq!(s.bank(bank)[at], 0xa5, "slot {n}");
        assert!(runtime.contains(&format!("${:02X}", at >> 8)), "slot {n}");
    }
}
