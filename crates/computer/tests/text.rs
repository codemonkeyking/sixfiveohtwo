//! The ROM's text output and arithmetic.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::*;
use six_computer::bank::*;
use six_computer::stdio::{STD_HOLD, StdIo};
use six_computer::{Computer, KEY_WAIT};
use six_cpu::Stop;
use six_testroot::{FNV_BASIS, digest};
use six_text::glyph;

const WAIT: u16 = 0xfca8;
const CHROUT: u16 = 0xffd2;
const COUT: u16 = 0xfded;
const WRAP: u16 = 0xffcf;
const HCHAR: u16 = 0xfff3;
const PRINT: u16 = 0xe400;
const PRINTN: u16 = 0xe403;
const MCOPY: u16 = 0xe406;
const MFILL: u16 = 0xe409;
const UMUL: u16 = 0xffb0;
const SMUL: u16 = 0xffb3;
const UDIV: u16 = 0xffb6;
const SDIV: u16 = 0xffb9;
const USQRT: u16 = 0xffbc;

/// Puts a string and a NUL at $3000, points $0E at it and sets the cursor.
fn place(m: &mut Computer, s: &[u8], col: u8, row: u8) {
    poke(m, 0x3000, &[s, &[0]].concat());
    poke_word(m, 0x0e, 0x3000);
    poke_word(m, 0x14, s.len() as i32);
    poke(m, 0x24, &[col, row, 0x5a]);
}

/// The glyph and color planes.
fn screen(m: &Computer) -> &[u8] {
    &m.cpu.bus.text()[0x0400..0x1300]
}

fn cursor(m: &Computer) -> (u8, u8) {
    (peek(m, 0x24), peek(m, 0x25))
}

fn row(m: &Computer, row: usize) -> &[u8] {
    &screen(m)[row * 80..][..80]
}

/// Wraps a string from a column and row up to a last column, 0 for the edge.
fn wrap(s: &str, col: u8, row: u8, last: u8) -> Computer {
    let mut m = machine();
    place(&mut m, s.as_bytes(), 0, 0);
    call(&mut m, WRAP, last, col, row);
    m
}

#[test]
fn wrap_breaks_at_spaces_line_feeds_and_in_long_words() {
    let m = wrap("Hi", 0, 0, 0);
    assert_eq!(row(&m, 0)[..3], *b"Hi\0");
    let m = wrap("aa bb", 0, 0, 3);
    assert_eq!(row(&m, 0)[..2], *b"aa");
    assert_ne!(row(&m, 0)[2], b'b');
    assert_eq!(row(&m, 1)[..2], *b"bb");
    let m = wrap("A\nB", 5, 1, 0x4f);
    assert_eq!((row(&m, 1)[5], row(&m, 2)[5]), (b'A', b'B'));
    assert_ne!(row(&m, 1)[6], b'\n');
    let m = wrap("abcd", 0, 0, 1);
    assert_eq!(
        (&row(&m, 0)[..2], &row(&m, 1)[..2]),
        (&b"ab"[..], &b"cd"[..])
    );
}

#[test]
fn wrap_prints_a_short_last_line() {
    let lorem = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod \
        tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim \
        veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea \
        commodo consequat. Duis aute irure dolor in reprehenderit in voluptate \
        velit esse cillum dolore eu fugiat nulla pariatur.";
    let m = wrap(lorem, 0, 0, 0);
    let rows = (0..8).map(|r| String::from_utf8_lossy(row(&m, r)).replace('\0', " "));
    let words: Vec<String> = rows.map(|r| r.trim().to_owned()).collect();
    assert_eq!(words.join(" ").trim(), lorem);
}

#[test]
fn the_next_wrap_starts_below_the_last() {
    let mut m = wrap("aa bb", 0, 0, 3);
    let next = peek(&m, 0x25);
    poke(&mut m, 0x3000, b"zz\0");
    poke_word(&mut m, 0x0e, 0x3000);
    call(&mut m, WRAP, 0, 0, next);
    assert_eq!((&row(&m, 1)[..2], row(&m, 2)[0]), (&b"bb"[..], b'z'));
}

#[test]
fn a_full_page_does_not_scroll_and_keeps_the_margin() {
    let mut m = machine();
    m.cpu.bus.text_mut()[0x0400] = b'Z';
    place(&mut m, "word ".repeat(80).as_bytes(), 0, 0);
    call(&mut m, WRAP, 0, 0, 20);
    assert_eq!((row(&m, 0)[0], peek(&m, 0x25)), (b'Z', 24));
    let m = wrap(&"xxxx ".repeat(200), 5, 0, 20);
    assert!((0..24).all(|r| matches!(row(&m, r)[0], 0 | b' ')));
    assert!((0..24).any(|r| row(&m, r)[5] == b'x'));
}

/// Sends bytes to COUT from a column and row on.
fn cout(col: u8, row: u8, bytes: &[u8]) -> Computer {
    let mut m = machine();
    poke(&mut m, 0x24, &[col, row]);
    for &b in bytes {
        call(&mut m, COUT, b, 0, 0);
        if let 0x08 | 0x09 | 0x0d = b {
            assert_eq!(m.cpu.core.a, b);
        }
    }
    m
}

#[test]
fn cout_obeys_return_backspace_and_tab() {
    let m = cout(0, 0, b"AB\rC");
    assert_eq!((&row(&m, 0)[..2], row(&m, 1)[0]), (&b"AB"[..], b'C'));
    assert_ne!(row(&m, 0)[2], 0x0d);
    assert_eq!(cursor(&m), (1, 1));
    let m = cout(0, 23, b"Z\r");
    assert_eq!((row(&m, 22)[0], cursor(&m)), (b'Z', (0, 23)));
    assert_ne!(row(&m, 23)[0], b'Z');
    let m = cout(0, 0, b"AB\x08 \x08");
    assert_eq!((&row(&m, 0)[..2], cursor(&m)), (&b"A "[..], (1, 0)));
    assert_eq!(cursor(&cout(0, 3, b"\x08")), (79, 2));
    let m = cout(0, 0, b"\x08");
    assert_eq!((row(&m, 0)[0], cursor(&m)), (0, (0, 0)));
    for (col, spaces) in [(0, 4), (1, 3), (2, 2), (3, 1), (4, 4)] {
        let m = cout(col, 0, b"\t");
        let cells = &row(&m, 0)[usize::from(col)..][..usize::from(spaces)];
        assert!(cells.iter().all(|&g| g == b' '));
        assert_eq!(cursor(&m), (col + spaces, 0));
    }
    assert_eq!(cursor(&cout(79, 0, b"\t")), (0, 1));
}

#[test]
fn chrout_writes_control_glyphs_and_keeps_x_and_y() {
    for (glyph, start) in [(0x0d, 0), (0x09, 0), (b'A', 0), (b'A', 24)] {
        let mut m = machine();
        place(&mut m, b"", 0, start);
        call(&mut m, CHROUT, glyph, 0x12, 0x34);
        assert_eq!((m.cpu.core.x, m.cpu.core.y), (0x12, 0x34));
        if start == 0 {
            assert_eq!((row(&m, 0)[0], cursor(&m)), (glyph, (1, 0)));
        }
    }
}

#[test]
fn block_entries_are_jumps() {
    let m = machine();
    for at in [PRINT, PRINTN, MCOPY, MFILL] {
        assert_eq!(peek(&m, usize::from(at)), 0x4c, "${at:04X}");
    }
}

#[test]
fn mcopy_and_mfill() {
    let mut m = machine();
    for i in 0..512 {
        m.cpu.core.memory[0x3000 + i] = (i * 7) as u8;
    }
    poke_word(&mut m, 0x14, 512);
    poke_word(&mut m, 0x16, 0x3000);
    poke_word(&mut m, 0x18, 0x4000);
    let args = m.cpu.core.memory[0x14..0x1a].to_vec();
    call(&mut m, MCOPY, 0, 0x12, 0x34);
    let memory = &m.cpu.core.memory;
    assert!(memory[0x3000..0x3200] == memory[0x4000..0x4200] && memory[0x4200] == 0);
    assert_eq!((m.cpu.core.x, m.cpu.core.y), (0x12, 0x34));
    call(&mut m, MFILL, 0x99, 0x12, 0x34);
    let ends = [0x3fff, 0x4000, 0x41ff, 0x4200].map(|a| peek(&m, a));
    assert_eq!(ends, [0, 0x99, 0x99, 0]);
    assert_eq!((m.cpu.core.x, m.cpu.core.y), (0x12, 0x34));
    assert_eq!(m.cpu.core.memory[0x14..0x1a], args);
}

/// The PCG generator of Go's `math/rand/v2`, from which the pinned hash of the
/// wrapped pages comes.
struct Pcg(u128);

impl Pcg {
    fn new(seed1: u64, seed2: u64) -> Self {
        Pcg(u128::from(seed1) << 64 | u128::from(seed2))
    }

    fn draw(&mut self) -> u64 {
        const MULTIPLIER: u128 = 2549297995355413924 << 64 | 4865540595714422341;
        const INCREMENT: u128 = 6364136223846793005 << 64 | 1442695040888963407;
        self.0 = self.0.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT);
        let (mut high, low) = ((self.0 >> 64) as u64, self.0 as u64);
        high ^= high >> 32;
        high = high.wrapping_mul(0xda94_2042_e4dd_58b5);
        high ^= high >> 48;
        high.wrapping_mul(low | 1)
    }

    /// A number under `n`, as `IntN` gives it.
    fn below(&mut self, n: u32) -> u32 {
        if n.is_power_of_two() {
            return self.draw() as u32 & (n - 1);
        }
        let mut product = (self.draw() >> 32) * u64::from(n);
        if (product as u32) < n {
            let threshold = n.wrapping_neg() % n;
            while (product as u32) < threshold {
                product = (self.draw() >> 32) * u64::from(n);
            }
        }
        (product >> 32) as u32
    }
}

/// PRINT and PRINTN leave the page and cursor that a COUT loop leaves.
#[test]
fn print_matches_cout() {
    let mut r = Pcg::new(1, 2);
    for i in 0..150 {
        let most = if i % 10 == 0 { 3000 } else { 120 };
        let mut text = vec![0; r.below(most) as usize];
        for b in &mut text {
            *b = 0x0e + r.below(0xf2) as u8;
            if r.below(12) == 0 {
                *b = b"\r\n\x08\t\x01\x0b\r\n"[r.below(8) as usize];
            }
        }
        let (mut col, row) = (r.below(80) as u8, r.below(25) as u8);
        if i % 7 == 0 {
            col = 80 + r.below(176) as u8;
        }
        let mut want = machine();
        place(&mut want, b"", col, row);
        for &b in &text {
            let b = if b == b'\n' { b'\r' } else { b };
            call(&mut want, COUT, b, 0, 0);
        }
        for entry in [PRINT, PRINTN] {
            let mut got = machine();
            place(&mut got, &text, col, row);
            call(&mut got, entry, 0, 0, 0);
            assert!(screen(&got) == screen(&want), "{text:?} at {col},{row}");
            assert_eq!(
                got.cpu.core.memory[0x24..0x27],
                want.cpu.core.memory[0x24..0x27]
            );
            assert_eq!(peek_word(&got, 0x0e), 0x3000 + text.len());
        }
    }
}

#[test]
fn print_starts_a_line_at_a_line_feed_and_printn_counts() {
    let mut m = machine();
    place(&mut m, b"A\nB", 0, 0);
    call(&mut m, PRINT, 0, 0, 0);
    assert_eq!((row(&m, 0)[0], row(&m, 1)[0]), (b'A', b'B'));
    assert!(!screen(&m)[..1920].contains(&b'\n'));
    let mut m = machine();
    place(&mut m, b"HE\0LO!", 0, 0);
    poke_word(&mut m, 0x14, 5);
    call(&mut m, PRINTN, 0, 0, 0);
    assert_eq!((&row(&m, 0)[..6], peek(&m, 0x24)), (&b"HE\0LO\0"[..], 5));
    let before = screen(&m).to_vec();
    place(&mut m, b"", 5, 0);
    call(&mut m, PRINTN, 0, 0, 0);
    assert!(screen(&m) == before && peek(&m, 0x24) == 5);
}

/// Output that goes to a file.
struct ToFile(Rc<RefCell<Vec<u8>>>);

impl StdIo for ToFile {
    fn redirects(&self) -> (bool, bool) {
        (true, false)
    }

    fn put(&mut self, b: u8) {
        self.0.borrow_mut().push(b);
    }

    fn get(&mut self) -> u8 {
        4
    }
}

#[test]
fn printing_follows_redirection() {
    let long = format!("one\rtwo\t\x08\nthree{}", "x".repeat(300));
    for (entry, text) in [(PRINT, long.as_str()), (PRINTN, &long), (WRAP, "one two")] {
        let mut m = machine();
        let out = Rc::default();
        m.cpu
            .bus
            .set_std_io(Some(Box::new(ToFile(Rc::clone(&out)))));
        place(&mut m, text.as_bytes(), 3, 4);
        let before = screen(&m).to_vec();
        call(&mut m, entry, 0, 3, 4);
        assert_eq!(*out.borrow(), text.as_bytes(), "${entry:04X}");
        assert!(screen(&m) == before);
        if entry != WRAP {
            assert_eq!(cursor(&m), (3, 4));
        }
        m.cpu.bus.set_hold(true);
        assert_eq!(m.cpu.bus.std_status(), STD_HOLD);
        place(&mut m, b"hi", 0, 0);
        call(&mut m, entry, 0, 0, 0);
        assert_eq!(
            (out.borrow().len(), &row(&m, 0)[..2]),
            (text.len(), &b"hi"[..])
        );
    }
}

#[test]
fn printing_stays_within_its_cycles() {
    const LINE: &[u8] =
        b"the quick brown fox jumps over the lazy dog and then it runs far away home";
    let mut m = machine();
    place(&mut m, b"", 0, 0);
    assert!(call(&mut m, CHROUT, b'A', 0, 0) <= 150);
    for (entry, most) in [(PRINT, 2000), (PRINTN, 2000), (WRAP, 9700)] {
        let mut m = machine();
        place(&mut m, LINE, 0, 0);
        let took = call(&mut m, entry, 0, 0, 0);
        assert!(took <= most, "${entry:04X} took {took} cycles");
        assert_eq!(row(&m, 0)[..LINE.len()], *LINE);
    }
    for flag in [0, 0x80] {
        let mut m = machine();
        (m.cpu.core.memory[0x12], m.cpu.core.memory[0x1b]) = (20, 5);
        m.cpu.core.memory[0x1d] = flag;
        assert!(call(&mut m, HCHAR, b'A', 0, 10) <= 4000);
    }
}

/// The digest of the pages and cursors these wraps leave, recorded from
/// the WRAP that wrote one character at a time.
#[test]
fn wrap_lays_out_the_same_pages() {
    let mut r = Pcg::new(3, 4);
    let mut hash = FNV_BASIS;
    for _ in 0..600 {
        let mut text = vec![0; r.below(700) as usize];
        let long = 1 + r.below(30);
        for b in &mut text {
            *b = 1 + r.below(255) as u8;
            if r.below(long + 1) == 0 {
                *b = b' ';
            } else if r.below(40) == 0 {
                *b = b'\n';
            }
        }
        let mut m = machine();
        let (col, row) = (r.below(100) as u8, r.below(26) as u8);
        place(&mut m, &text, col, row);
        let [a, x, y] = [100, 80, 24].map(|n| r.below(n) as u8);
        call(&mut m, WRAP, a, x, y);
        hash = digest(hash, screen(&m));
        hash = digest(hash, &m.cpu.core.memory[0x24..0x27]);
    }
    assert_eq!(hash, 0x57c4b2b1ad78acfe, "{hash:#x}");
}

/// Draws a character at a pixel.
fn draw_char(m: &mut Computer, ch: u8, x: i32, y: u8, [ink, paper, flag]: [u8; 3]) {
    poke_word(m, 0x12, x);
    poke(m, 0x1b, &[ink, paper, flag]);
    call(m, HCHAR, ch, 0, y);
    assert_eq!(peek_word(m, 0x12), x as usize);
}

#[test]
fn hchar_draws_the_glyph() {
    for (select, number) in [(2, 1), (3, 2)] {
        let mut m = machine();
        m.store(BANK_SEL, select);
        draw_char(&mut m, b'A', 0, 0, [7, 0, 0]);
        let hires = *page(&mut m, number);
        for (i, &pixel) in hires.iter().enumerate() {
            let (x, y) = (i % 320, i / 320);
            let ink = x < 8 && y < 8 && glyph(b'A')[y] & (0x80 >> x) != 0;
            assert_eq!(pixel, if ink { 7 } else { 0 }, "({x},{y})");
        }
        assert!(page(&mut m, 3 - number).iter().all(|&b| b == 0));
    }
}

#[test]
fn hchar_background_and_edges() {
    const OPAQUE: [u8; 3] = [7, 3, 0x80];
    let mut m = machine();
    page(&mut m, 1)[..9].fill(0xee);
    draw_char(&mut m, b' ', 0, 0, [7, 3, 0]);
    assert_eq!(page(&mut m, 1)[..8], [0xee; 8]);
    draw_char(&mut m, b' ', 0, 0, OPAQUE);
    assert_eq!(page(&mut m, 1)[..9], [3, 3, 3, 3, 3, 3, 3, 3, 0xee]);
    draw_char(&mut m, b' ', 316, 0, OPAQUE);
    let one = page(&mut m, 1);
    assert_eq!(
        (&one[315..321], one[320 + 315]),
        (&[0, 3, 3, 3, 3, 3][..], 0)
    );
    draw_char(&mut m, b' ', 16, 196, OPAQUE);
    let one = page(&mut m, 1);
    assert_eq!((one[196 * 320 + 16], one[199 * 320 + 16]), (3, 3));
    assert!(one[64000..].iter().all(|&b| b == 0));
    let before = banks(&m);
    for (x, y) in [(0, 200), (320, 0), (0x1ff, 0)] {
        draw_char(&mut m, b' ', x, y, [7, 5, 0x80]);
    }
    assert!(banks(&m) == before);
    // A character without a glyph is blank.
    draw_char(&mut m, 0x01, 40, 40, OPAQUE);
    draw_char(&mut m, 0xc1, 48, 40, OPAQUE);
    assert_eq!(page(&mut m, 1)[40 * 320 + 40..][..16], [3; 16]);
}

/// The digest of every bank after these draws, recorded from the
/// HPLOT-per-pixel HCHAR that ADR 0116 replaced.
#[test]
fn hchar_draws_the_same_pixels() {
    let mut hash = FNV_BASIS;
    let mut m = machine();
    let fresh = *machine().cpu.bus.text();
    for flag in [0, 0x80] {
        for bank in [2, 3, 0, 1] {
            page(&mut m, 1).fill(0x33);
            page(&mut m, 2).fill(0x33);
            m.store(BANK_SEL, bank);
            for ch in 0..=255_u8 {
                let ink = [0, 1, 0xff, 0x33][usize::from(ch % 4)];
                let x = i32::from(ch % 40) * 8;
                draw_char(&mut m, ch, x, ch / 40 * 9, [ink, 0x44, flag]);
            }
            let xs = [0, 311, 312, 313, 316, 319, 320, 400, 511, 512, 0xffff];
            for (i, x) in (0..).zip(xs) {
                for (j, y) in (0..).zip([0, 100, 191, 192, 193, 199, 200, 255]) {
                    draw_char(&mut m, b'A' + i + j, x, y, [i + j, 0x44, flag]);
                }
            }
            for bank in banks(&m) {
                hash = digest(hash, &bank[..]);
            }
            *m.cpu.bus.text_mut() = fresh;
        }
    }
    assert_eq!(hash, 0x64c146f8bb78a78b, "{hash:#x}");
}

/// Calls an arithmetic routine with the word at $00 and the long at $04, and
/// returns the long at $04 and the carry.
fn arithmetic(entry: u16, first: u32, long: u32) -> (u32, bool) {
    let mut m = machine();
    poke(&mut m, 0x00, &first.to_le_bytes());
    poke(&mut m, 0x04, &long.to_le_bytes());
    call(&mut m, entry, 0, 0, 0);
    let bytes = m.cpu.core.memory[0x04..0x08].try_into().unwrap();
    (u32::from_le_bytes(bytes), m.cpu.core.c)
}

#[test]
fn multiplication() {
    // Factors at $00 and $02, the product at $04.
    for (a, b) in [
        (2, 3),
        (7, 1),
        (256, 256),
        (0xffff, 0xffff),
        (0, 9),
        (1234, 5678),
    ] {
        assert_eq!(arithmetic(UMUL, a | b << 16, 0).0, a * b, "{a}*{b}");
    }
    for (a, b) in [
        (-2_i32, 3),
        (3, -2),
        (-300, -300),
        (0x7fff, -0x8000),
        (0, -1),
    ] {
        let factors = (a as u32 & 0xffff) | (b as u32) << 16;
        assert_eq!(arithmetic(SMUL, factors, 0).0 as i32, a * b, "{a}*{b}");
    }
}

#[test]
fn division() {
    // The quotient is in the low word and the remainder in the high one.
    for (n, d) in [
        (1000, 10),
        (0x1ff00, 2), // the high word is below the divisor
        (261_888_000, 44100),
        // A divisor of $8000 and up can leave 17 bits on the way.
        (0xfffe_ffff, 0xffff),
        (0x7fff_ffff, 0xffff),
        (1_000_000_000, 40000),
        (100, 7),
    ] {
        let want = (n / d) | (n % d) << 16;
        assert_eq!(arithmetic(UDIV, d, n), (want, false), "{n}/{d}");
    }
    // A quotient that does not fit, and zero, leave the number and set C.
    for (n, d) in [(0x20000, 2), (1, 0)] {
        assert_eq!(arithmetic(UDIV, d, n), (n, true), "{n}/{d}");
    }
    let (got, carry) = arithmetic(SDIV, 2, -2_i32 as u32);
    assert_eq!((got as u16 as i16, carry), (-1, false));
    assert!(arithmetic(SDIV, 2, -0x20000_i32 as u32).1);
}

#[test]
fn square_root() {
    for (n, want) in [(0, 0), (1, 1), (99, 9), (100, 10), (0xffff, 255)] {
        let mut m = machine();
        poke_word(&mut m, 0, n);
        call(&mut m, USQRT, 0, 0, 0);
        assert_eq!(peek_word(&m, 0), want, "{n}");
    }
}

#[test]
fn wait_takes_jiffies_and_leaves_the_rest_alone() {
    for n in [0, 1, 3] {
        let mut m = machine();
        (m.cpu.core.memory[0x27], m.cpu.core.memory[0xc0]) = (0xc1, 0x5a);
        // From the JSR, whose 6 cycles the call does not count.
        let took = call(&mut m, WAIT, n, 0x12, 0x34) + 6;
        let least = 17050 * u64::from(n);
        assert!((least..=least + 64).contains(&took), "{n} took {took}");
        let c = &m.cpu.core;
        assert_eq!((c.a, c.x, c.y), (0, 0x12, 0x34));
        assert_eq!((c.memory[0x27], c.memory[0xc0]), (0xc1, 0x5a));
    }
}

#[test]
fn setpal_reaches_slot_255_and_no_further() {
    let mut m = machine();
    poke(&mut m, 0xa000, &[0x51, 0x52, 0x53, 0x54]);
    poke_word(&mut m, 0x0a, 0xa000);
    let after = m.cpu.bus.text()[0x1700];
    call(&mut m, 0xffde, 0, 0xff, 0);
    let text = m.cpu.bus.text();
    assert_eq!(text[0x16fc..0x1700], [0x51, 0x52, 0x53, 0x54]);
    assert_eq!(text[0x1700], after);
}

#[test]
fn dots_waits_for_a_key_and_mandel_breaks_after_a_row() {
    let mut m = example("dots.asm");
    assert_eq!(
        (go(&mut m, 0x0a00).stop, m.cpu.core.pc),
        (Stop::Pause, KEY_WAIT)
    );
    let mut m = example("mandel.asm");
    assert_eq!((go(&mut m, 0x0a00).stop, peek(&m, 0x28)), (Stop::Brk, 1));
    let painted = page(&mut m, 1)[..320].iter().filter(|&&b| b != 0).count();
    assert!(painted >= 16, "{painted}");
}

/// RND is xorshift with 7, 9 and 8. Its sequence is part of what programs draw.
#[test]
fn rnd_follows_its_sequence_from_every_seed() {
    let mut m = machine();
    for seed in 0..=0xffff_u16 {
        poke(&mut m, 0x0c, &seed.to_le_bytes());
        call(&mut m, 0xffe4, 0, 0, 0);
        let mut want = seed.max(1);
        want ^= want << 7;
        want ^= want >> 9;
        want ^= want << 8;
        assert_eq!(peek_word(&m, 0x0c), usize::from(want), "seed {seed}");
        assert_eq!(m.cpu.core.a, want as u8, "seed {seed}");
    }
}
