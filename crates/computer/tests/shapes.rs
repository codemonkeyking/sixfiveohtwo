//! The ROM's lines, shapes, sprites and turned pictures (ADR 0118 to 0120).

#[path = "common/canvas.rs"]
mod canvas;
mod common;
use common::*;

use std::collections::HashSet;
use std::f64::consts::PI;

use canvas::*;
use six_computer::bank::*;
use six_computer::{Computer, HostedOptions, KEY_LATCH, KEY_WAIT};
use six_cpu::Stop;
use six_testroot::Random;

const HPLOT: u16 = 0xffc9;
const HLINE: u16 = 0xffcc;
const BCLS: u16 = 0xffc6;
const BCOPY: u16 = 0xfff0;
const FOVAL: u16 = 0xff00;
const LINE: u16 = 0xfff6;
const OVAL: u16 = 0xe3f1;
const RECT: u16 = 0xe3f4;
const FRECT: u16 = 0xe3f7;
const POLY: u16 = 0xe3fa;
const FPOLY: u16 = 0xe3fd;
const TRNDRAW: u16 = 0xedf1;
const SPRTURN: u16 = 0xedf4;
const SPRPUT: u16 = 0xedf7;
const SPRPLOT: u16 = 0xedfa;
const SPRDRAW: u16 = 0xedfd;

/// Cycles in 1/60 s, a frame of the examples.
const JIFFY: u64 = 17050;

#[test]
fn entries_are_jumps() {
    let m = machine();
    for at in [
        OVAL, RECT, FRECT, POLY, FPOLY, TRNDRAW, SPRTURN, SPRPUT, SPRPLOT, SPRDRAW,
    ] {
        assert_eq!(peek(&m, usize::from(at)), 0x4c, "${at:04X}");
    }
}

#[test]
fn graph_and_text_switch_the_mode() {
    let mut m = machine();
    call(&mut m, 0xffc3, 0, 0, 0);
    assert_eq!(peek(&m, 0x28), 1);
    call(&mut m, 0xffc0, 0, 0, 0);
    assert_eq!(peek(&m, 0x28), 0);
}

#[test]
fn hplot_sets_pixels_on_the_page_only() {
    let mut m = machine();
    let mut want = Canvas::new(0);
    for (x, y) in [(0, 0), (319, 199), (255, 7), (256, 102), (320, 0), (0, 200)] {
        poke_word(&mut m, 0x12, x);
        call(&mut m, HPLOT, 0x1a, 0, y as u8);
        want.set(x, y, 0x1a);
        want.check(&mut m, || format!("({x}, {y})"));
    }
    // On the hidden page it is seen after a flip.
    m.store(BANK_SEL, 3);
    poke_word(&mut m, 0x12, 5);
    call(&mut m, HPLOT, 9, 0, 2);
    assert_eq!(m.cpu.bus.shown()[2 * 320 + 5], 0);
    m.store(PAGE_2, 0);
    assert_eq!(m.cpu.bus.shown()[2 * 320 + 5], 9);
}

/// The ROM works out the address of a pixel, or that it is off the page.
#[test]
fn hplot_finds_every_pixel() {
    let mut m = machine();
    for y in 0..=255 {
        for x in (0..320)
            .step_by(29)
            .chain([255, 256, 319, 320, 511, 512, 0xffff])
        {
            let at = y * 320 + x;
            let on = x < 320 && y < 200;
            poke_word(&mut m, 0x12, x as i32);
            call(&mut m, HPLOT, 0x1a, 0, y as u8);
            let lit = page(&mut m, 1).iter().position(|&b| b != 0);
            assert_eq!(lit, on.then_some(at), "({x}, {y})");
            if on {
                page(&mut m, 1)[at] = 0;
            }
        }
    }
}

#[test]
fn hline_copies_a_row() {
    let mut m = machine();
    let mut want = Canvas::new(0);
    // The second crosses into the high half of the bank.
    for (x, y, bytes) in [(1, 0, &[0x11, 0x22, 0x33][..]), (127, 102, &[0x7e, 0x7f])] {
        poke(&mut m, 0x1000, bytes);
        poke_word(&mut m, 0x12, x);
        poke_word(&mut m, 0x14, bytes.len() as i32);
        poke_word(&mut m, 0x16, 0x1000);
        call(&mut m, HLINE, 0, 0, y);
        for (x, &b) in (x..).zip(bytes) {
            want.set(x, i32::from(y), b);
        }
        want.check(&mut m, || format!("row {y}"));
    }
    call(&mut m, HLINE, 0, 0, 200);
    want.check(&mut m, || "row 200".into());
}

#[test]
fn bcls_and_bcopy() {
    let mut m = machine();
    m.cpu.bus.text_mut()[0x0400] = b'Z';
    page(&mut m, 1).fill(0xff);
    page(&mut m, 1)[64000..].fill(0);
    call(&mut m, BCLS, 0, 0, 0);
    Canvas::new(0).check(&mut m, || "BCLS".into());
    for (select, from) in [(3, 2), (2, 1)] {
        let to = 3 - from;
        m.store(BANK_SEL, select);
        page(&mut m, to).fill(0);
        for (i, b) in page(&mut m, from)[..64000].iter_mut().enumerate() {
            *b = (i * 7) as u8 ^ select;
        }
        let took = call(&mut m, BCOPY, 0, 0, 0);
        assert!(took <= 100, "{took} cycles");
        let [_, one, two] = banks(&m);
        assert!(one[..64000] == two[..64000]);
        assert_eq!(m.load(BANK_SEL), select);
    }
    page(&mut m, 1)[0] = 1;
    let before = banks(&m);
    for select in [0x00, 0x01, 0x04, 0x05] {
        m.store(BANK_SEL, select);
        call(&mut m, BCOPY, 0, 0, 0);
        assert!(banks(&m) == before, "BANKSEL {select:02X}");
    }
}

fn clear(m: &mut Computer) {
    page(m, 1).fill(0);
}

fn draw_oval(m: &mut Computer, entry: u16, center: Point, [rx, ry]: [i32; 2], color: u8) -> u64 {
    poke_word(m, 0x12, center.0);
    poke(m, 0x18, &[rx as u8, 0xa5, ry as u8]);
    call(m, entry, color, 0, center.1 as u8)
}

/// Draws a shape between two points.
fn draw_corners(m: &mut Computer, entry: u16, a: Point, b: Point, color: u8) -> u64 {
    poke_word(m, 0x12, a.0);
    poke_word(m, 0x14, b.0);
    poke(m, 0x16, &[b.1 as u8]);
    call(m, entry, color, 0, a.1 as u8)
}

const POINTS_AT: usize = 0x3000;
/// Not page aligned.
const WORK_AT: usize = 0x3103;

fn draw_poly(m: &mut Computer, entry: u16, points: &[Point], color: u8) -> u64 {
    for (i, &(x, y)) in points.iter().enumerate() {
        poke_word(m, POINTS_AT + 4 * i, x);
        poke_word(m, POINTS_AT + 4 * i + 2, y);
    }
    poke_word(m, 0x16, POINTS_AT as i32);
    poke_word(m, 0x18, WORK_AT as i32);
    call(m, entry, color, 0, points.len() as u8)
}

#[test]
fn ovals_match_the_reference() {
    let mut cases = vec![
        ((160, 100), [0, 0]),
        ((160, 100), [1, 1]),
        ((160, 100), [3, 3]),
        ((160, 100), [20, 20]),
        ((160, 100), [40, 40]),
        ((160, 100), [255, 255]),
        ((160, 100), [255, 90]),
        ((160, 100), [255, 1]),
        ((160, 100), [1, 255]),
        ((160, 100), [0, 30]),
        ((160, 100), [30, 0]),
        ((160, 100), [90, 17]),
        ((160, 100), [17, 90]),
        ((160, 100), [2, 1]),
        ((0, 0), [5, 5]),
        ((319, 199), [9, 6]),
        ((-10, 50), [30, 20]),
        ((-40, 50), [30, 20]),
        ((330, 50), [30, 20]),
        ((400, 50), [30, 20]),
        ((100, 210), [30, 20]),
        ((100, 255), [30, 20]),
        ((0, 100), [20, 20]),
    ];
    let mut r = Random(1);
    let mut below = |n: u64| r.below(n) as i32;
    for _ in 0..60 {
        cases.push(((below(420) - 50, below(256)), [below(120), below(120)]));
    }
    let mut m = machine();
    for (entry, fill) in [(FOVAL, true), (OVAL, false)] {
        for &(center, radii) in &cases {
            clear(&mut m);
            let mut want = Canvas::new(0);
            want.oval(center, radii, 7, fill);
            draw_oval(&mut m, entry, center, radii, 7);
            want.check(&mut m, || format!("oval at {center:?}, {radii:?}, {fill}"));
        }
    }
    let took = draw_oval(&mut m, FOVAL, (160, 100), [40, 40], 5);
    assert!(took <= 60000, "{took} cycles");
}

#[test]
fn rectangles_match_the_reference() {
    let mut m = machine();
    for (a, b) in [
        ((10, 20), (30, 40)),
        ((30, 40), (10, 20)),
        ((30, 20), (10, 40)),
        ((10, 40), (30, 20)),
        ((5, 5), (5, 5)),
        ((5, 5), (90, 5)),
        ((5, 5), (5, 90)),
        ((5, 5), (6, 6)),
        ((0, 0), (319, 199)),
        ((-5, 20), (30, 40)),
        ((300, 20), (400, 40)),
        ((100, 190), (120, 255)),
        ((-5, 0), (400, 255)),
        ((-30, 20), (-1, 40)),
        ((320, 20), (330, 40)),
        ((10, 200), (30, 255)),
        ((0, 0), (255, 0)),
        ((0, 0), (256, 3)),
    ] {
        for (entry, fill) in [(FRECT, true), (RECT, false)] {
            clear(&mut m);
            let mut want = Canvas::new(0);
            want.rect(a, b, 9, fill);
            let took = draw_corners(&mut m, entry, a, b, 9);
            want.check(&mut m, || format!("rectangle {a:?} {b:?}, {fill}"));
            assert!(!fill || took <= 1500, "{a:?} {b:?} took {took} cycles");
        }
    }
}

#[test]
fn lines_match_the_reference() {
    let mut lines = vec![
        ((100, 100), (150, 100)),
        ((100, 100), (150, 130)),
        ((100, 100), (130, 150)),
        ((100, 100), (100, 150)),
        ((100, 100), (50, 130)),
        ((100, 100), (50, 100)),
        ((100, 100), (60, 20)),
        ((100, 100), (140, 20)),
        ((0, 0), (319, 199)),
        ((319, 0), (0, 199)),
        ((199, 199), (0, 0)),
        ((7, 7), (7, 7)),
        // An end off the page draws nothing.
        ((0, 0), (320, 5)),
        ((320, 0), (10, 10)),
        ((0, 200), (10, 10)),
        ((0, 0), (5, 200)),
    ];
    let mut r = Random(2);
    let mut point = || (r.below(320) as i32, r.below(200) as i32);
    lines.extend((0..100).map(|_| (point(), point())));
    let mut m = machine();
    let on_page = |(x, y): Point| x < 320 && y < 200;
    for (a, b) in lines {
        clear(&mut m);
        let mut want = Canvas::new(0);
        if on_page(a) && on_page(b) {
            want.line(a, b, 3);
        }
        draw_corners(&mut m, LINE, a, b, 3);
        want.check(&mut m, || format!("line {a:?} {b:?}"));
    }
    let took = draw_corners(&mut m, LINE, (0, 0), (199, 150), 3);
    assert!(took <= 80000, "200 pixels took {took} cycles");
}

const STAR: [Point; 5] = [(160, 20), (207, 165), (84, 75), (236, 75), (113, 165)];

#[test]
fn polygons_match_the_reference() {
    let mut cases: Vec<Vec<Point>> = vec![
        vec![],
        vec![(5, 6)],
        vec![(400, 6)],
        vec![(10, 10), (50, 30)],
        vec![(10, 10), (50, 10), (10, 50)],
        vec![(100, -50), (150, 50), (50, 50)],
        vec![(100, 250), (150, 150), (50, 150)],
        vec![(-40, 100), (60, 50), (60, 150)],
        vec![(380, 100), (260, 50), (260, 150)],
        vec![(10, 10), (50, 10), (50, 50), (30, 20), (10, 50)],
        vec![(10, 10), (40, 10), (40, 30), (70, 30), (70, 60), (10, 60)],
        vec![(20, 20), (60, 60), (60, 20), (20, 60)],
        vec![(-4096, -4096), (4095, -4096), (4095, 4095), (-4096, 4095)],
        vec![(-4096, 100), (4095, 90), (4095, 4095)],
        vec![(-4096, -4096), (4095, 4095), (-4096, 4095)],
        vec![(10, -30), (50, -10), (90, -30)],
        vec![(10, 230), (50, 210), (90, 230)],
        vec![(10, 10), (90, 10), (40, 10)],
        STAR.to_vec(),
    ];
    let mut r = Random(3);
    for i in 0..120 {
        let n = 3 + r.below(14);
        let mut below = |n: u64| r.below(n) as i32;
        let point = |_| match i % 2 {
            0 => (below(320), below(200)),
            _ => (below(800) - 240, below(600) - 200),
        };
        cases.push((0..n).map(point).collect());
    }
    let mut m = machine();
    for points in &cases {
        for (entry, fill) in [(POLY, false), (FPOLY, true)] {
            clear(&mut m);
            let mut want = Canvas::new(0);
            if fill {
                want.filled_poly(points, 6);
            } else {
                want.poly(points, 6);
            }
            draw_poly(&mut m, entry, points, 6);
            want.check(&mut m, || format!("polygon {points:?}, {fill}"));
            assert!(!fill || !m.cpu.core.c, "{points:?}: carry set");
        }
    }
}

#[test]
fn fpoly_refuses_seventeen_points() {
    let mut m = machine();
    let points: Vec<Point> = (0..17).map(|i| (i * 10, i * i % 100)).collect();
    m.cpu.core.memory[WORK_AT..][..17 * 16].fill(0x5a);
    draw_poly(&mut m, FPOLY, &points, 6);
    assert!(m.cpu.core.c);
    Canvas::new(0).check(&mut m, || "17 points".into());
    let work = &m.cpu.core.memory[WORK_AT..][..17 * 16];
    assert!(work.iter().all(|&b| b == 0x5a));
}

const SWITCHES: [u16; 3] = [RAM_RD_STAT, RAM_WRT_STAT, PAGE_2_STAT];

#[test]
fn shapes_leave_other_state_alone() {
    let shapes: [fn(&mut Computer) -> u64; 6] = [
        |m| draw_oval(m, FOVAL, (100, 100), [30, 20], 4),
        |m| draw_oval(m, OVAL, (100, 100), [30, 20], 4),
        |m| draw_corners(m, RECT, (9, 9), (50, 50), 4),
        |m| draw_corners(m, FRECT, (9, 9), (50, 50), 4),
        |m| draw_poly(m, POLY, &STAR, 4),
        |m| draw_poly(m, FPOLY, &STAR, 4),
    ];
    for (i, draw) in shapes.into_iter().enumerate() {
        for select in 0..4 {
            let mut m = machine();
            for a in 0..0x100 {
                m.cpu.core.memory[a] = a as u8 ^ 0x5a;
            }
            m.store(BANK_SEL, select);
            let was = (banks(&m), m.cpu.core.memory[..0x100].to_vec());
            draw(&mut m);
            for (a, &was) in was.1.iter().enumerate() {
                let work = matches!(a, 0..=9 | 0x12..=0x23 | 0x2f);
                assert!(work || peek(&m, a) == was, "shape {i}: ${a:02X}");
            }
            for (bank, (now, was)) in (0..).zip(banks(&m).iter().zip(&was.0)) {
                let drawn = select >= 2 && bank == select - 1;
                assert_eq!(now != was, drawn, "shape {i}, BANKSEL {select}, {bank}");
            }
            assert_eq!(SWITCHES.map(|a| m.load(a)), [0; 3]);
            assert_eq!(m.load(BANK_SEL), select);
        }
    }
}

#[test]
fn the_shapes_example() {
    let mut m = example("shapes.asm");
    assert_eq!(
        (go(&mut m, 0x0a00).stop, m.cpu.core.pc),
        (Stop::Pause, KEY_WAIT)
    );
    assert_eq!(peek(&m, 0x28), 1);
    let mut want = Canvas::new(0);
    for (y, fill) in [(0, true), (100, false)] {
        want.oval((35, 50 + y), [28, 28], 1, fill);
        want.oval((105, 50 + y), [32, 18], 2, fill);
        want.oval((319, 50 + y), [26, 26], 11, fill);
        want.rect((145, 25 + y), (195, 75 + y), 3, fill);
        want.rect((205, 10 + y), (230, 90 + y), 8, fill);
        let star = [(265, 25), (280, 70), (241, 42), (289, 42), (250, 70)];
        let star = star.map(|(x, dy)| (x, dy + y));
        if fill {
            want.filled_poly(&star, 7);
        } else {
            want.poly(&star, 7);
        }
    }
    want.check(&mut m, || "shapes.asm".into());
    m.cpu.core.memory[KEY_LATCH] = 0xa0;
    m.run_hosted(KEY_WAIT, &mut HostedOptions::limit(1000));
    assert_eq!(peek(&m, 0x28), 0);
}

/// In bank 1.
const SPRITES_AT: usize = 0x2000;
const SPRITE_SIZE: usize = 128;
const SPRITES: usize = 32;
const TURNED_AT: usize = 0x3000;
const TURNED_SIZE: usize = 288;
const TURNED: usize = 64;

/// A picture of 4-bit pixels in the text bank.
#[derive(Clone, Copy)]
struct Picture {
    at: usize,
    side: i32,
}

fn sprite(n: usize) -> Picture {
    Picture {
        at: SPRITES_AT + n * SPRITE_SIZE,
        side: 16,
    }
}

fn turned(n: usize) -> Picture {
    Picture {
        at: TURNED_AT + n * TURNED_SIZE,
        side: 24,
    }
}

impl Picture {
    fn pixel(self, m: &Computer, col: i32, row: i32) -> u8 {
        let b = m.cpu.bus.text()[self.at + (row * self.side / 2 + col / 2) as usize];
        if col & 1 == 0 { b >> 4 } else { b & 15 }
    }

    /// Draws it with its top left corner at (x, y).
    fn draw(self, m: &Computer, to: &mut Canvas, x: i32, y: i32, attr: u8) {
        let flip = |on: bool, v: i32| if on { self.side - 1 - v } else { v };
        for row in 0..self.side {
            for col in 0..self.side {
                let from = (flip(attr & 1 != 0, col), flip(attr & 2 != 0, row));
                let p = self.pixel(m, from.0, from.1);
                if p != 0 {
                    to.set(x + col, y + row, attr & 0xf0 | p);
                }
            }
        }
    }
}

/// A machine whose sprites hold noise, about one pixel in four of it
/// see-through, and whose hires page 1 holds `background`.
fn with_sprites(background: u8) -> (Computer, Canvas) {
    let mut m = machine();
    let mut r = Random(6502);
    for b in &mut m.cpu.bus.text_mut()[SPRITES_AT..][..SPRITES * SPRITE_SIZE] {
        let v = r.draw();
        *b = v as u8;
        *b &= if v >> 8 & 3 == 0 { 0x0f } else { 0xff };
        *b &= if v >> 10 & 3 == 0 { 0xf0 } else { 0xff };
    }
    page(&mut m, 1)[..64000].fill(background);
    (m, Canvas::new(background))
}

/// Draws sprite or picture `n` at (x, y).
fn draw_at(m: &mut Computer, entry: u16, n: usize, x: i32, y: i32, attr: u8) -> u64 {
    poke_word(m, 0x12, x);
    let took = call(m, entry, n as u8, attr, y as u8);
    assert!(!m.cpu.core.c, "({x}, {y}): carry set");
    took
}

#[test]
fn the_include_file_names_sprites_and_turning() {
    let m = run_timed(
        "
  LDA #SPRFLIPH
  STA $3000
  LDA #SPRFLIPV
  STA $3001
  BRK
* = $3100
  .byte <TXSPRITE, >TXSPRITE, <TXTURNED, >TXTURNED
  JSR KSPRPUT
  JSR KSPRPLOT
  JSR KSPRDRAW
  JSR KSPRTURN
  JSR KTRNDRAW
",
    );
    assert_eq!(m.cpu.core.memory[0x3000..0x3002], [1, 2]);
    assert_eq!(
        (peek_word(&m, 0x3100), peek_word(&m, 0x3102)),
        (SPRITES_AT, TURNED_AT)
    );
    let entries = [0x3105, 0x3108, 0x310b, 0x310e, 0x3111].map(|a| peek_word(&m, a));
    let want = [SPRPUT, SPRPLOT, SPRDRAW, SPRTURN, TRNDRAW];
    assert_eq!(entries, want.map(usize::from));
}

#[test]
fn sprites_and_pictures_start_empty() {
    let text = *machine().cpu.bus.text();
    let end = TURNED_AT + TURNED * TURNED_SIZE;
    assert!(
        text[SPRITES_AT..SPRITES_AT + SPRITES * SPRITE_SIZE]
            .iter()
            .all(|&b| b == 0)
    );
    assert!(text[TURNED_AT..end].iter().all(|&b| b == 0));
}

#[test]
fn sprput_writes_one_sprite() {
    for n in [0, 3, 31] {
        let (mut m, _) = with_sprites(0);
        m.store(RAM_RD_ON, 0); // it still reads main memory
        let mut want = banks(&m);
        for i in 0..SPRITE_SIZE {
            m.cpu.core.memory[0x3000 + i] = (i * 3 + n) as u8;
            want[0][sprite(n).at + i] = (i * 3 + n) as u8;
        }
        poke_word(&mut m, 0x16, 0x3000);
        call(&mut m, SPRPUT, n as u8, 0, 0);
        assert!(!m.cpu.core.c && banks(&m) == want, "sprite {n}");
    }
}

#[test]
fn sprplot_writes_one_pixel() {
    let (mut m, _) = with_sprites(0);
    let mut want = Box::new(*m.cpu.bus.text());
    let all = (0..=255).map(|pixel: u8| (2, pixel, pixel.wrapping_mul(7)));
    for (n, pixel, color) in all.chain([(0, 0, 9), (0, 255, 7), (31, 0, 9), (31, 255, 7)]) {
        let b = &mut want[sprite(n).at + usize::from(pixel / 2)];
        *b = match pixel & 1 {
            0 => *b & 0x0f | color << 4,
            _ => *b & 0xf0 | color & 0x0f,
        };
        call(&mut m, SPRPLOT, color, n as u8, pixel);
        assert!(!m.cpu.core.c && *m.cpu.bus.text() == *want, "{n} {pixel}");
    }
}

#[test]
fn bad_numbers_are_refused() {
    let (mut m, _) = with_sprites(5);
    let was = banks(&m);
    poke_word(&mut m, 0x12, 100);
    poke_word(&mut m, 0x16, 0x3000);
    for (entry, a, x) in [
        (SPRPUT, 32, 0),
        (SPRPUT, 128, 0),
        (SPRPUT, 255, 0),
        (SPRPLOT, 9, 32),
        (SPRPLOT, 9, 255),
        (SPRDRAW, 32, 0),
        (SPRDRAW, 255, 0),
        (SPRTURN, 32, 0),
        (SPRTURN, 255, 0),
        (SPRTURN, 0, 64),
        (SPRTURN, 0, 255),
        (TRNDRAW, 64, 0),
        (TRNDRAW, 255, 0),
    ] {
        m.cpu.core.c = false;
        call(&mut m, entry, a, x, 50);
        assert!(m.cpu.core.c, "${entry:04X}, A={a} X={x}");
        assert!(banks(&m) == was, "${entry:04X}, A={a} X={x}");
    }
}

/// Turns sprite `n` into picture `p`.
fn turn(m: &mut Computer, n: usize, p: usize, angle: i32) -> u64 {
    let took = call(m, SPRTURN, n as u8, p as u8, angle as u8);
    assert!(!m.cpu.core.c);
    took
}

/// The picture SPRTURN should make of sprite `n`.
fn turn_reference(m: &Computer, n: usize, angle: i32) -> Vec<u8> {
    let (sin, cos) = (f64::from(angle) * PI / 128.0).sin_cos();
    let [s, c] = [sin, cos].map(|v| (256.0 * v).round() as i32);
    let mut picture = vec![0; TURNED_SIZE];
    for y in 0..24 {
        for x in 0..24 {
            let (dx, dy) = (2 * x - 23, 2 * y - 23);
            let col = (dx * c + dy * s + 4096) >> 9;
            let row = (dy * c - dx * s + 4096) >> 9;
            if (0..16).contains(&col) && (0..16).contains(&row) {
                let p = sprite(n).pixel(m, col, row);
                let shift = if x & 1 == 0 { 4 } else { 0 };
                picture[(y * 12 + x / 2) as usize] |= p << shift;
            }
        }
    }
    picture
}

#[test]
fn turning_matches_the_reference() {
    let (mut m, _) = with_sprites(0);
    m.cpu.bus.text_mut()[TURNED_AT..][..TURNED * TURNED_SIZE].fill(0xff);
    let every = (0..256).map(|angle| (angle as usize % 32, angle as usize * 5 % 64, angle));
    for (n, p, angle) in every.chain([(0, 0, 32), (0, 63, 32), (31, 0, 32), (31, 63, 32)]) {
        let mut want = banks(&m);
        let picture = turn_reference(&m, n, angle);
        want[0][turned(p).at..][..TURNED_SIZE].copy_from_slice(&picture);
        let took = turn(&mut m, n, p, angle);
        assert!(took <= 100_000, "{took} cycles");
        assert!(banks(&m) == want, "sprite {n}, picture {p}, angle {angle}");
    }
}

#[test]
fn turning_by_example() {
    let mut m = machine();
    m.cpu.bus.text_mut()[sprite(3).at] = 0x90;
    turn(&mut m, 3, 7, 64);
    let all = (0..24).flat_map(|row| (0..24).map(move |col| (col, row)));
    for (col, row) in all.clone() {
        let want = if (col, row) == (19, 4) { 9 } else { 0 };
        assert_eq!(turned(7).pixel(&m, col, row), want, "({col}, {row})");
    }
    m.cpu.bus.text_mut()[sprite(3).at..][..SPRITE_SIZE].fill(0x99);
    turn(&mut m, 3, 7, 32);
    let pixel = |col, row| turned(7).pixel(&m, col, row);
    assert_eq!(all.filter(|&(col, row)| pixel(col, row) == 9).count(), 264);
    assert_eq!((pixel(10, 1), pixel(11, 1)), (0, 9));
}

#[test]
fn drawing_matches_the_reference() {
    for entry in [SPRDRAW, TRNDRAW] {
        let (mut m, mut want) = with_sprites(5);
        for p in 0..8 {
            turn(&mut m, p, p * 9, p as i32 * 37);
        }
        let stored = *m.cpu.bus.text();
        for (i, attr) in [0, 1, 2, 3, 0x20, 0xf3, 0x5c, 0x31].into_iter().enumerate() {
            let (x, y) = (7 + 33 * i as i32, 11 + 20 * i as i32);
            if entry == SPRDRAW {
                sprite(i * 4).draw(&m, &mut want, x, y, attr);
                draw_at(&mut m, entry, i * 4, x, y, attr);
            } else {
                // Its middle is where the sprite's is.
                turned(i * 9).draw(&m, &mut want, x - 4, y - 4, attr);
                draw_at(&mut m, entry, i * 9, x, y, attr);
            }
            want.check(&mut m, || format!("${entry:04X}, attr {attr:02X}"));
        }
        assert!(*m.cpu.bus.text() == stored);
    }
}

#[test]
fn a_picture_that_is_not_turned_is_the_sprite() {
    let (mut m, _) = with_sprites(5);
    page(&mut m, 2)[..64000].fill(5);
    turn(&mut m, 6, 11, 0);
    for (attr, (x, y)) in (0x40..).zip([(100, 50), (-3, 253), (310, 190), (0, 0)]) {
        m.store(BANK_SEL, 2);
        draw_at(&mut m, SPRDRAW, 6, x, y, attr);
        m.store(BANK_SEL, 3);
        draw_at(&mut m, TRNDRAW, 11, x, y, attr);
        let [_, one, two] = banks(&m);
        assert!(one == two, "({x}, {y})");
    }
}

#[test]
fn drawing_clips_at_every_edge() {
    let (mut m, blank) = with_sprites(0);
    turn(&mut m, 5, 63, 32);
    let far = [-32768, 32767, -256, 255, 256, 260, 512, 575];
    let xs: Vec<i32> = (-21..=5).chain(299..=325).chain(far).collect();
    for (entry, n, most) in [(SPRDRAW, 5, 600), (TRNDRAW, 63, 700)] {
        for attr in 0..4 {
            let across = xs.iter().flat_map(|&x| [50, 190, 253].map(|y| (x, y)));
            let down = (0..256).map(|y| (100, y));
            for (x, y) in across.chain(down) {
                // Rows just above 0 are above the page.
                let mut want = blank.clone();
                if entry == SPRDRAW {
                    let row = if y > 240 { y - 256 } else { y };
                    sprite(n).draw(&m, &mut want, x, row, attr);
                } else {
                    let row = if y > 236 { y - 256 } else { y };
                    turned(n).draw(&m, &mut want, x - 4, row - 4, attr);
                }
                clear(&mut m);
                let took = draw_at(&mut m, entry, n, x, y, attr);
                want.check(&mut m, || {
                    format!("${entry:04X} at ({x}, {y}) attr {attr:02X}")
                });
                assert!(took <= most, "({x}, {y}) took {took} cycles");
            }
        }
    }
}

#[test]
fn sprite_routines_leave_other_state_alone() {
    // The bank that changes: the text bank, or the page BANKSEL names.
    for (entry, a, x, on_page) in [
        (SPRPUT, 3, 0, false),
        (SPRPLOT, 6, 3, false),
        (SPRDRAW, 3, 0x20, true),
        (SPRTURN, 3, 3, false),
        (TRNDRAW, 3, 0x20, true),
    ] {
        for select in 0..4 {
            for on in [false, true] {
                let (mut m, _) = with_sprites(5);
                turn(&mut m, 1, 3, 20);
                let picture = turn_reference(&m, 3, 50);
                for a in 0..0x100 {
                    m.cpu.core.memory[a] = a as u8 ^ 0x5a;
                }
                poke_word(&mut m, 0x12, 100);
                poke_word(&mut m, 0x16, 0x4000);
                if on {
                    for switch in [RAM_RD_ON, RAM_WRT_ON, PAGE_2] {
                        m.store(switch, 0);
                    }
                }
                m.store(BANK_SEL, select);
                let was = (banks(&m), m.cpu.core.memory.clone());
                call(&mut m, entry, a, x, 50);
                let what = format!("${entry:04X}, BANKSEL {select}, {on}");
                assert!(!m.cpu.core.c, "{what}");
                let memory = &m.cpu.core.memory;
                assert_eq!(memory[0x0a..0x100], was.1[0x0a..0x100], "{what}");
                assert!(memory[0x200..0x800] == was.1[0x200..0x800], "{what}");
                assert!(memory[0xa00..] == was.1[0xa00..], "{what}");
                let changed = if on_page {
                    select.checked_sub(1)
                } else {
                    Some(0)
                };
                let changed = changed.filter(|&bank| !on_page || bank > 0);
                for (bank, (now, was)) in (0..).zip(banks(&m).iter().zip(&was.0)) {
                    assert_eq!(now != was, Some(bank) == changed, "{what}: bank {bank}");
                }
                if entry == SPRTURN {
                    let got = &m.cpu.bus.text()[turned(3).at..][..TURNED_SIZE];
                    assert_eq!(got, picture, "{what}");
                }
                let want = if on { 0x80 } else { 0 };
                assert_eq!(SWITCHES.map(|a| m.load(a)), [want; 3], "{what}");
                assert_eq!(m.load(BANK_SEL), select);
            }
        }
    }
}

/// Runs an example to its next frame, and checks its pace.
fn frame(m: &mut Computer, n: u32) {
    let pc = if n == 0 { 0x0a00 } else { m.cpu.core.pc };
    let was = m.cpu.core.cycles;
    assert_eq!((go(m, pc).stop, peek(m, 0x28)), (Stop::Brk, 1), "frame {n}");
    let took = m.cpu.core.cycles - was;
    let paced = (JIFFY - 1000..=JIFFY + 1000).contains(&took);
    assert!(n == 0 || paced, "frame {n} took {took} cycles");
}

/// A key ends an example, and brings the text back.
fn end(m: &mut Computer) {
    m.cpu.core.memory[KEY_LATCH] = 0xa0;
    let pc = m.cpu.core.pc;
    assert_ne!(go(m, pc).stop, Stop::Brk);
    assert_eq!(peek(m, 0x28), 0);
}

/// Steps the example long enough for every swimmer to cross its edges, and
/// compares each frame with the background and the sprites.
#[test]
fn the_sprites_example() {
    let mut m = example("sprites.asm");
    let mut back = Canvas::new(0);
    back.rect((0, 0), (319, 179), 4, true);
    back.rect((0, 180), (319, 199), 3, true);
    back.rect((40, 130), (44, 179), 2, true);
    back.rect((250, 110), (256, 179), 2, true);
    // Sprite, place, step and attribute.
    let mut swimmers = [
        (0, (30, 60), (2, 0), 0x10),
        (0, (270, 110), (-1, 0), 0x21),
        (1, (90, 150), (0, -1), 0x10),
        (1, (200, 20), (0, 1), 0x22),
    ];
    for n in 0..400 {
        frame(&mut m, n);
        let mut want = back.clone();
        for (number, (x, y), (dx, dy), attr) in &mut swimmers {
            sprite(*number).draw(&m, &mut want, *x, *y, *attr);
            *x = match *x + *dx {
                320.. => -16,
                ..-16 => 319,
                x => x,
            };
            *y = match *y + *dy {
                y @ 241.. => y - 256,
                y @ ..-15 => y + 256,
                y => y,
            };
        }
        want.check(&mut m, || format!("frame {n}"));
    }
    assert_ne!(sprite(0).pixel(&m, 12, 7), 0);
    assert_ne!(sprite(1).pixel(&m, 8, 5), 0);
    end(&mut m);
}

/// Steps the example while its ship crosses the page, and compares each frame
/// with the background and one turned picture.
#[test]
fn the_spin_example() {
    // How many frames a heading and a column last.
    const HEADINGS: u32 = 16;
    const HOLD: u32 = 8;
    const GLIDE: u32 = 4;
    let mut m = example("spin.asm");
    let mut x = -20;
    let mut seen = HashSet::new();
    for n in 0..1500 {
        frame(&mut m, n);
        let p = n / HOLD % HEADINGS;
        let picture = turned(p as usize);
        if n < HEADINGS * HOLD {
            let got = m.cpu.bus.text()[picture.at..][..TURNED_SIZE].to_vec();
            let want = turn_reference(&m, 0, (p * 256 / HEADINGS) as i32);
            assert!(got == want, "picture {p} is not sprite 0 turned");
            seen.insert(got);
        }
        let mut want = Canvas(page(&mut m, 2)[..64000].to_vec());
        assert!(want != Canvas::new(0));
        picture.draw(&m, &mut want, x - 4, 92 - 4, 0x10);
        want.check(&mut m, || format!("frame {n}"));
        if (n + 1) % GLIDE == 0 {
            x = if x == 323 { -20 } else { x + 1 };
        }
    }
    assert_eq!(seen.len(), HEADINGS as usize);
    end(&mut m);
}
