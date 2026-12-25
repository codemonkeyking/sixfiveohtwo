//! The startup screen, examples/bin/splash.asm (ADR 0129).

mod common;

use std::cell::RefCell;
use std::fs;
use std::rc::Rc;

use common::*;
use go65_computer::Computer;
use go65_keyboard::Try;
use go65_testroot::repository;
use go65_text::{glyph, read_palette};

// The palette slots of the program.
const GROUND: u8 = 16;
/// The last slot of the faint glow at the bottom of the page.
const RISE_END: u8 = 24;
const GRID: u8 = 25;
const HORIZON: u8 = 26;
/// The outer glow of the title.
const HALO: u8 = 27;
/// The inner one.
const GLOW: u8 = 28;
const CYAN: u8 = 29;
const SOFT: u8 = 30;
const ORANGE: u8 = 31;

const HORIZON_ROW: usize = 137;

type Palette = Vec<[u8; 4]>;

/// The machine at a frame.
struct Shot {
    cycles: u64,
    mode: u8,
    page: Vec<u8>,
    palette: Palette,
}

impl Shot {
    fn of(computer: &Computer) -> Shot {
        let (core, bus) = (&computer.cpu.core, &computer.cpu.bus);
        let color = |slot| read_palette(bus.text(), slot).unwrap();
        Shot {
            cycles: core.cycles,
            mode: core.memory[0x28],
            page: bus.bank(2).unwrap()[..64000].to_vec(),
            palette: (0..256).map(color).collect(),
        }
    }

    fn at(&self, x: usize, y: usize) -> u8 {
        self.page[y * 320 + x]
    }

    fn color(&self, slot: u8) -> [u8; 4] {
        self.palette[usize::from(slot)]
    }
}

/// What has been seen of a run.
#[derive(Default)]
struct Seen {
    now: u64,
    /// When the palette was first at its final colors.
    full: u64,
    /// Something could be seen before the first step of the fade.
    early: bool,
    last: Option<Shot>,
    fades: u32,
}

impl Seen {
    fn frame(&mut self, computer: &Computer) {
        self.now = computer.cpu.core.cycles;
        if computer.cpu.core.memory[0x28] != 1 {
            return;
        }
        let shot = Shot::of(computer);
        if let Some(last) = &self.last
            && last.palette != shot.palette
        {
            self.fades += 1;
            self.full = shot.cycles;
        }
        if self.fades == 0 {
            let first = shot.color(shot.page[0]);
            self.early |= shot.page.iter().any(|&v| shot.color(v) != first);
        }
        self.last = Some(shot);
    }
}

struct Run {
    s: Session,
    start: u64,
    end: u64,
    seen: Rc<RefCell<Seen>>,
}

/// Runs the program from the shell to its end. `press` is asked at each BRK
/// whether to press a key.
fn run(mut press: impl FnMut(&Seen) -> bool + 'static) -> Run {
    let source = fs::read_to_string(repository().join("examples/bin/splash.asm")).unwrap();
    let source = source.replace("../../include", "@INC@");
    let seen = Rc::new(RefCell::new(Seen::default()));
    let [keys, frames] = [seen.clone(), seen.clone()];
    let mut options = polled(move || {
        if press(&keys.borrow()) {
            Try::Key(b'x')
        } else {
            Try::Empty
        }
    });
    options.frame = Some(Box::new(move |computer| {
        frames.borrow_mut().frame(computer)
    }));
    let mut s = os_with(&[("bin/splash.asm", source)], options);
    let start = s.h.computer.cpu.core.cycles;
    let mut out = s.enter("splash");
    // Without a key the host comes back at each BRK.
    for _ in 0..1000 {
        if out.ends_with("/$ ") {
            break;
        }
        out = s.keys("");
    }
    assert!(out.ends_with("/$ "), "{out:?}");
    let end = s.h.computer.cpu.core.cycles;
    Run {
        s,
        start,
        end,
        seen,
    }
}

/// The last picture of a run without keys.
fn picture() -> Shot {
    run(|_| false).seen.borrow_mut().last.take().unwrap()
}

#[test]
fn the_grid() {
    let p = picture();
    assert_eq!((p.mode, p.at(0, 0), p.at(319, 100)), (1, GROUND, GROUND));
    for x in 0..320 {
        assert_eq!(p.at(x, HORIZON_ROW), HORIZON, "{x}");
        for y in [140, 144, 151, 159, 171] {
            assert_eq!(p.at(x, y), GRID, "{x},{y}");
        }
    }
    assert_eq!((p.at(0, 188), p.at(319, 188)), (GRID, GRID));
    // The center ray, and the others as mirror images about column 160. The
    // tags cover some rows.
    for y in (HORIZON_ROW + 1..200).filter(|y| !(175..194).contains(y)) {
        assert_eq!(p.at(160, y), GRID, "row {y}");
        for d in 1..160 {
            let [left, right] = [160 - d, 160 + d].map(|x| p.at(x, y) == GRID);
            assert_eq!(left, right, "row {y}, {d} from the center");
        }
    }
    let rays = (0..320)
        .filter(|&x| p.at(x, HORIZON_ROW + 1) == GRID)
        .count();
    assert!(rays >= 29, "{rays} rays leave the horizon");
    assert!([RISE_END, GRID].contains(&p.at(5, 199)));
}

/// The nine pixels from a place on.
fn block(x: usize, y: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..9).map(move |i| (x + i % 3, y + i / 3))
}

#[test]
fn the_title() {
    let p = picture();
    let stroke = |x, y| (32..80).contains(&y) && p.at(x, y) == CYAN;
    // The tip of a slanted stroke is up to 2 pixels from the nearest solid
    // block.
    let solid = |x, y| block(x, y).all(|(x, y)| stroke(x, y));
    let (mut left, mut right) = (320, 0);
    for y in 32..80 {
        for x in (4..316).filter(|&x| stroke(x, y)) {
            (left, right) = (left.min(x), right.max(x));
            let thick = (y - 4..=y + 2).any(|y| (x - 4..=x + 2).any(|x| solid(x, y)));
            assert!(thick, "a thin stroke at {x},{y}");
            let around = block(x - 1, y - 1).all(|(x, y)| [CYAN, GLOW].contains(&p.at(x, y)));
            assert!(around, "no glow around {x},{y}");
        }
    }
    assert!(
        right - left >= 259 && (315..=323).contains(&(left + right)),
        "{left} to {right}"
    );
    for y in 33..79 {
        for x in (4..316).filter(|&x| p.at(x, y) == GLOW) {
            let ground = block(x - 1, y - 1).any(|(x, y)| p.at(x, y) == GROUND);
            assert!(!ground, "the inner glow meets the ground at {x},{y}");
        }
    }
    let light = |slot| {
        p.color(slot)[..3]
            .iter()
            .map(|&v| u32::from(v))
            .sum::<u32>()
    };
    assert!(
        [CYAN, GLOW, HALO, GROUND]
            .map(light)
            .is_sorted_by(|a, b| a > b)
    );
}

/// Checks that a text stands at a place in an ink, in the hires font.
#[track_caller]
fn reads(p: &Shot, text: &str, x: usize, y: usize, ink: u8) {
    for (i, c) in text.bytes().enumerate() {
        for (row, bits) in glyph(c).into_iter().enumerate() {
            for col in 0..8 {
                let got = p.at(x + i * 8 + col, y + row) == ink;
                assert_eq!(got, bits & (0x80 >> col) != 0, "{text}: {i} at {col},{row}");
            }
        }
    }
}

#[test]
fn the_text() {
    let p = picture();
    reads(&p, "64 KB - 320 X 200 - 256 COLORS", 40, 14, CYAN);
    reads(&p, "An NMOS 6502 simulator in Rust with a", 12, 88, SOFT);
    reads(&p, "kernal, a hex monitor, a vi editor", 24, 100, SOFT);
    reads(&p, "and a small OS, all in 6502 code.", 28, 112, SOFT);
    let mut x = 16;
    for (name, slot) in [
        ("kernal", CYAN),
        ("monitor", CYAN),
        ("vi", CYAN),
        ("mini-C", CYAN),
        ("mini OS", ORANGE),
    ] {
        reads(&p, name, x + 4, 179, GROUND);
        let end = x + name.len() * 8 + 7;
        for (x, y) in [(x, 177), (end, 177), (x, 188), (end, 188)] {
            assert_eq!(p.at(x, y), slot, "{name}: {x},{y}");
        }
        x = end + 7;
    }
}

/// Checks that nothing is left but a prompt on row 0.
fn assert_clean(r: &Run) {
    let fresh = Shot::of(&Computer::new().unwrap());
    let now = Shot::of(&r.s.h.computer);
    assert_eq!(now.mode, 0);
    assert!(now.palette == fresh.palette, "it is not the boot palette");
    assert!(now.page.iter().all(|&v| v == 0), "the bitmap is not clear");
    assert_eq!(r.s.row(0), "/$");
    assert!((1..24).all(|y| r.s.row(y).is_empty()));
    assert_eq!((r.s.text_bank()[0x0b80], r.s.memory(0x27)), (0x70, 0));
}

#[test]
fn it_fades_in_and_ends_by_itself() {
    let r = run(|_| false);
    let seen = r.seen.borrow();
    assert!(!seen.early, "the picture can be seen before the fade");
    assert!(seen.fades >= 8, "{} fade steps", seen.fades);
    assert!(
        seen.full - r.start < 3 * HERTZ,
        "{} cycles",
        seen.full - r.start
    );
    let last = seen.last.as_ref().unwrap();
    for (slot, [red, green, blue]) in [
        (GROUND, [0x06, 0x0a, 0x13]),
        (CYAN, [0x2c, 0xe6, 0xf2]),
        (SOFT, [0x9d, 0xb5, 0xc2]),
        (ORANGE, [0xff, 0x9a, 0x3c]),
    ] {
        assert_eq!(last.color(slot), [red, green, blue, 255], "slot {slot}");
    }
    let [red, green, blue, _] = last.color(HORIZON);
    assert!(red >= 0xc0 && (0x70..=0x9a).contains(&green) && blue <= 0x3c);
    let shown = (r.end - seen.full) as f64 / HERTZ as f64;
    assert!((4.9..5.2).contains(&shown), "shown for {shown:.2} s");
    assert_clean(&r);
}

#[test]
fn it_ends_at_a_key() {
    let cases: [fn(&Seen) -> bool; 3] = [
        |seen| seen.last.is_some() && seen.fades == 0,
        |seen| seen.fades == 5,
        |seen| seen.full != 0 && seen.now > seen.full + HERTZ,
    ];
    for (i, when) in cases.into_iter().enumerate() {
        let pressed = Rc::new(RefCell::new(None));
        let at = pressed.clone();
        let mut r = run(move |seen| {
            let press = at.borrow().is_none() && when(seen);
            if press {
                *at.borrow_mut() = Some(seen.now);
            }
            press
        });
        let took = r.end - pressed.borrow().unwrap();
        assert!(took <= HERTZ / 4, "case {i}: {took} cycles");
        assert_clean(&r);
        r.s.want("echo", "echo: command not found\n");
    }
}
