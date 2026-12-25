//! examples/orbits.asm beside a model of its integer physics, which mirrors the
//! 6502 arithmetic bit for bit, so the two can be compared frame by frame, and
//! the fit can search launch constants quickly.

mod common;

use std::collections::HashMap;
use std::f64::consts::PI;

use common::*;
use six_computer::Computer;
use six_computer::bank::*;
use six_cpu::Stop;
use six_display::format_bitmap;
use six_text::{FONT_BASE, slot_color};

// Planets: Earth, Mars, then the four that Voyager flies by.
const EARTH: usize = 0;
const MARS: usize = 1;
const JUPITER: usize = 2;
const NEPTUNE: usize = 5;
const PLANETS: usize = 6;
/// Jupiter to Neptune.
const FLYBYS: usize = 4;

/// The constants and labeled `.byte` tables of orbits.asm.
struct Source {
    constants: HashMap<String, u32>,
    tables: HashMap<String, Vec<u8>>,
}

fn number(text: &str) -> Option<u32> {
    match text.strip_prefix('$') {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => text.parse().ok(),
    }
}

impl Source {
    fn read() -> Self {
        let path = repository().join("examples/orbits.asm");
        let text = std::fs::read_to_string(path).unwrap();
        let (mut constants, mut tables) = (HashMap::new(), HashMap::<_, Vec<u8>>::new());
        let mut label = None;
        for line in text.lines() {
            let line = line.split(';').next().unwrap();
            if let Some(list) = line.trim().strip_prefix(".byte ") {
                let bytes = list.split(',').map(|part| number(part.trim()));
                if let (Some(label), Some(bytes)) = (&label, bytes.collect::<Option<Vec<_>>>()) {
                    let table: &mut Vec<u8> = tables.entry(String::clone(label)).or_default();
                    table.extend(bytes.iter().map(|&b| b as u8));
                }
            } else if let Some((name, value)) = line.split_once('=') {
                constants.extend(number(value.trim()).map(|v| (name.trim().to_owned(), v)));
                label = None;
            } else if !line.trim().is_empty() {
                label = line.trim_end().strip_suffix(':').map(str::to_owned);
            }
        }
        Source { constants, tables }
    }

    fn constant(&self, name: &str) -> u32 {
        self.constants[name]
    }

    fn table(&self, name: &str, size: usize) -> &[u8] {
        let table = &self.tables[name];
        assert_eq!(table.len(), size, "{name}");
        table
    }

    fn longs(&self, name: &str, count: usize) -> Vec<u32> {
        let table = self.table(name, 4 * count).as_chunks().0;
        table.iter().map(|&b| u32::from_le_bytes(b)).collect()
    }

    /// A number of three bytes for each planet, from a table for each byte.
    fn planets(&self, names: [&str; 3]) -> [u32; PLANETS] {
        let [f, l, h] = names.map(|name| self.table(name, PLANETS));
        std::array::from_fn(|i| u32::from_le_bytes([f[i], l[i], h[i], 0]))
    }
}

/// One record of a planet to fly by.
#[derive(Clone, Copy, Default)]
struct Planet {
    /// Radius in 1/2^24 AU.
    a: u32,
    /// Speed in 1/2^32 AU a frame.
    v: u32,
    /// The square of its sphere of influence, in 1/65536 AU².
    soi: u32,
    /// Cosine and sine of the turn, in 1/32768.
    turn: (i32, i32),
    /// Orbit radius in 1/256 AU.
    grad: u32,
}

/// The numbers the model needs, read from orbits.asm.
#[derive(Clone)]
struct Constants {
    sin: [u16; 66],
    kgrav: u32,
    /// Voyager's place and speed at the launch.
    start: [i32; 4],
    planets: [Planet; FLYBYS],
    gate: u32,
    sun: (i32, i32),
    /// Earth's step, in 1/65536 orbit; also the step of the mission clock.
    step: u32,
    /// 24-bit phases, 2^24 an orbit.
    phases: [u32; PLANETS],
    steps: [u32; PLANETS],
    radii: [i32; PLANETS],
    vscale: u32,
}

impl Constants {
    /// Reads the layout and start phases. The fit derives the rest.
    fn layout(source: &Source) -> Self {
        let radii = source.table("poff", PLANETS);
        Constants {
            sin: [0; 66],
            kgrav: 0,
            start: [0; 4],
            planets: Default::default(),
            gate: source.constant("GATE"),
            sun: (
                source.constant("CXLO") as i32,
                source.constant("CYVAL") as i32,
            ),
            step: source.constant("STEPL") | source.constant("STEPH") << 8,
            phases: source.planets(["phf0", "phl0", "phh0"]),
            steps: [0; PLANETS],
            radii: std::array::from_fn(|i| i32::from(radii[i])),
            vscale: source.constant("VSCALE"),
        }
    }

    fn read() -> Self {
        let source = Source::read();
        let mut c = Self::layout(&source);
        let words = |name, count: usize| -> Vec<u16> {
            let table = source.table(name, 2 * count).as_chunks().0;
            table.iter().map(|&b| u16::from_le_bytes(b)).collect()
        };
        c.sin.copy_from_slice(&words("sin16t", 66));
        c.kgrav = source.longs("kgrav", 1)[0];
        let start = source.longs("vinit", 4);
        c.start = std::array::from_fn(|i| start[i] as i32);
        let radii = words("gradt", FLYBYS);
        let data = source.longs("pdata", 4 * FLYBYS);
        for (k, d) in data.as_chunks::<4>().0.iter().enumerate() {
            c.planets[k] = Planet {
                a: d[0],
                v: d[1],
                soi: d[2],
                turn: (i32::from(d[3] as i16), d[3] as i32 >> 16),
                grad: u32::from(radii[k]),
            };
        }
        c.steps = source.planets(["stepf", "stepl", "steph"]);
        c
    }

    /// The 6502's interpolated sine: 16-bit angle, result ±32767.
    fn sin(&self, angle: u16) -> i32 {
        let mut pos = angle & 0x3fff;
        if angle & 0x4000 != 0 {
            pos = 0x4000 - pos;
        }
        let (i, f) = (usize::from(pos >> 8), i32::from(pos & 0xff));
        let (a, b) = (i32::from(self.sin[i]), i32::from(self.sin[i + 1]));
        let s = a + (((b - a) * f) >> 8);
        if angle & 0x8000 != 0 { -s } else { s }
    }

    fn cos(&self, angle: u16) -> i32 {
        self.sin(angle.wrapping_add(0x4000))
    }
}

/// sign(a·s) · ((|a|·|s| + round·256) >> 15): a round of $40 goes to the
/// nearest.
fn scale_rounded(a: i32, s: i32, round: u64) -> i32 {
    let product = u64::from(a.unsigned_abs()) * u64::from(s.unsigned_abs());
    let m = ((product + (round << 8)) >> 15) as i32;
    if (a < 0) != (s < 0) { -m } else { m }
}

fn scale(a: i32, s: i32) -> i32 {
    scale_rounded(a, s, 0)
}

/// One run's state.
#[derive(Clone)]
struct Model<'a> {
    c: &'a Constants,
    frame: u32,
    /// Mission clock in 1/65536 year.
    clock: u32,
    phases: [u32; PLANETS],
    at: (i32, i32),
    speed: (i32, i32),
    /// Voyager's place in 1/256 AU, its distance and the square of it.
    g: (i32, i32),
    r2: u32,
    r: u32,
    frozen: bool,
    prev: [u32; FLYBYS],
    done: [bool; FLYBYS],
    /// Frame of each turn.
    turns: [Option<u32>; FLYBYS],
    no_turn: [bool; FLYBYS],
    pixel: (i32, i32),
    off: bool,
}

impl<'a> Model<'a> {
    fn new(c: &'a Constants) -> Self {
        let [x, y, vx, vy] = c.start;
        let mut m = Model {
            c,
            frame: 0,
            clock: 0,
            phases: c.phases,
            at: (x, y),
            speed: (vx, vy),
            g: (0, 0),
            r2: 0,
            r: 0,
            frozen: false,
            prev: [u32::MAX; FLYBYS],
            done: [false; FLYBYS],
            turns: [None; FLYBYS],
            no_turn: [false; FLYBYS],
            pixel: (0, 0),
            off: false,
        };
        m.geometry();
        m.display();
        m
    }

    /// A planet's 16-bit angle, the high bits of its phase.
    fn angle(&self, planet: usize) -> u16 {
        (self.phases[planet] >> 8) as u16
    }

    /// A planet's pixel. The view is turned a quarter clockwise: an offset
    /// (dx, dy) shows as (-dy, dx).
    fn planet_pixel(&self, planet: usize) -> (i32, i32) {
        let (a, r) = (self.angle(planet), self.c.radii[planet]);
        let dy = scale_rounded(r, self.c.sin(a), 0x40);
        let dx = scale_rounded(r, self.c.cos(a), 0x40);
        (self.c.sun.0 - dy, self.c.sun.1 + dx)
    }

    /// The place of flyby planet `k` in 1/2^24 AU.
    fn planet_at(&self, k: usize) -> (i32, i32) {
        let (a, r) = (self.angle(JUPITER + k), self.c.planets[k].a as i32);
        (scale(r, self.c.cos(a)), scale(r, self.c.sin(a)))
    }

    fn planet_speed(&self, k: usize) -> (i32, i32) {
        let (a, v) = (self.angle(JUPITER + k), self.c.planets[k].v as i32);
        (-scale(v, self.c.sin(a)), scale(v, self.c.cos(a)))
    }

    fn geometry(&mut self) {
        self.g = (self.at.0 >> 16, self.at.1 >> 16);
        let (x, y) = (self.g.0.unsigned_abs(), self.g.1.unsigned_abs());
        self.r2 = x * x + y * y;
        self.r = self.r2.isqrt();
        self.frozen |= self.r >= 25600;
    }

    fn pull(&self, g: i32) -> i32 {
        let force = (self.c.kgrav / self.r2).min(0xffff);
        let share = (g.unsigned_abs() << 15) / self.r;
        let a = ((force * share) >> 11) as i32;
        if g < 0 { a } else { -a }
    }

    /// The closest-approach check for flyby planet `k`.
    fn fly_by(&mut self, k: usize) {
        if self.done[k] {
            return;
        }
        let p = self.c.planets[k];
        let (px, py) = self.planet_at(k);
        let dx = ((self.at.0 - px) >> 16).unsigned_abs();
        let dy = ((self.at.1 - py) >> 16).unsigned_abs();
        let near = self.r.abs_diff(p.grad) < self.c.gate;
        // Far away the squares may not fit, and do not count.
        let d2 = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
        if !near || d2 >= p.soi {
            self.prev[k] = u32::MAX;
        } else if d2 <= self.prev[k] {
            self.prev[k] = d2;
        } else {
            self.done[k] = true;
            if self.no_turn[k] {
                return;
            }
            let (pvx, pvy) = self.planet_speed(k);
            let (ux, uy) = (self.speed.0 - pvx, self.speed.1 - pvy);
            let (cos, sin) = p.turn;
            let nx = scale(ux, cos) - scale(uy, sin);
            let ny = scale(ux, sin) + scale(uy, cos);
            self.speed = (nx + pvx, ny + pvy);
            self.turns[k] = Some(self.frame);
        }
    }

    fn display(&mut self) {
        let s = (self.r << 8).isqrt();
        self.off = true;
        if s == 0 {
            return;
        }
        let pixels = |g: i32| {
            let p = ((g.unsigned_abs() * self.c.vscale + s / 2) / s) as i32;
            if g < 0 { -p } else { p }
        };
        let (x, y) = (
            self.c.sun.0 - pixels(self.g.1),
            self.c.sun.1 + pixels(self.g.0),
        );
        self.pixel = (x, y);
        self.off = !(0..320).contains(&x) || !(0..200).contains(&y);
    }

    /// Goes one frame on, as the 6502's step routine does.
    fn step(&mut self) {
        for (phase, step) in self.phases.iter_mut().zip(self.c.steps) {
            *phase = (*phase + step) & 0xff_ffff;
        }
        self.clock += self.c.step;
        self.frame += 1;
        if !self.frozen {
            self.speed.0 += self.pull(self.g.0);
            self.speed.1 += self.pull(self.g.1);
            self.at.0 += self.speed.0 >> 8;
            self.at.1 += self.speed.1 >> 8;
            for k in 0..FLYBYS {
                self.fly_by(k);
            }
            self.geometry();
        }
        self.display();
    }

    fn years(&self) -> f64 {
        f64::from(self.clock) / 65536.0
    }

    /// Voyager's distance to flyby planet `k` in AU.
    fn distance(&self, k: usize) -> f64 {
        let (px, py) = self.planet_at(k);
        let (dx, dy) = (self.at.0 - px, self.at.1 - py);
        f64::from(dx).hypot(f64::from(dy)) / f64::from(1 << 24)
    }

    /// A speed in AU a year.
    fn per_year(&self, (vx, vy): (i32, i32)) -> f64 {
        let frame = f64::from(vx).hypot(f64::from(vy)) / 32_f64.exp2();
        frame * 65536.0 / f64::from(self.c.step)
    }

    /// Voyager's speed past flyby planet `k`, in AU a year.
    fn relative_speed(&self, k: usize) -> f64 {
        let (vx, vy) = self.planet_speed(k);
        self.per_year((self.speed.0 - vx, self.speed.1 - vy))
    }
}

/// The real numbers of a planet to fly by.
struct Giant {
    name: &'static str,
    /// Orbit radius in AU.
    a: f64,
    /// Its mass by the Sun's.
    ratio: f64,
    /// Earth years.
    period: f64,
    /// km³/s².
    mu: f64,
    /// km.
    radius: f64,
    /// Years from launch to the real encounter.
    real: f64,
}

const GIANTS: [Giant; FLYBYS] = [
    Giant {
        name: "Jupiter",
        a: 5.2026,
        ratio: 9.5479e-4,
        period: 11.862,
        mu: 1.26686534e8,
        radius: 71492.0,
        real: 1.8837,
    },
    Giant {
        name: "Saturn",
        a: 9.5371,
        ratio: 2.8588e-4,
        period: 29.457,
        mu: 3.7931187e7,
        radius: 60268.0,
        real: 4.0164,
    },
    Giant {
        name: "Uranus",
        a: 19.1913,
        ratio: 4.3662e-5,
        period: 84.011,
        mu: 5.793939e6,
        radius: 25559.0,
        real: 8.4298,
    },
    Giant {
        name: "Neptune",
        a: 30.0690,
        ratio: 5.1514e-5,
        period: 164.79,
        mu: 6.836529e6,
        radius: 24764.0,
        real: 12.0137,
    },
];

/// Runs the example to its next frame.
fn frame(m: &mut Computer) {
    let core = &m.cpu.core;
    let pc = if core.cycles == 0 { 0x0a00 } else { core.pc };
    assert_eq!(go(m, pc).stop, Stop::Brk);
}

fn first_frame() -> Computer {
    let mut m = example("orbits.asm");
    frame(&mut m);
    m
}

/// How many pixels of a hires page have a color.
fn count(m: &mut Computer, number: u8, color: u8) -> usize {
    let pixels = &page(m, number)[..64000];
    pixels.iter().filter(|&&b| b == color).count()
}

/// The mission clock in 1/256 years.
fn clock(m: &Computer) -> usize {
    peek_word(m, 0x75)
}

/// Voyager's pixel, and whether it is off the page.
fn voyager(m: &Computer) -> ((i32, i32), bool) {
    let at = (peek_word(m, 0x5e) as i32, i32::from(peek(m, 0x60)));
    (at, peek(m, 0x79) != 0)
}

fn planet_pixel(m: &Computer, planet: usize) -> (i32, i32) {
    let low = i32::from(peek(m, 0xa4 + planet));
    let high = i32::from(peek(m, 0xaa + planet));
    (low | high << 8, i32::from(peek(m, 0x68 + planet)))
}

#[test]
fn the_first_frame() {
    let mut m = first_frame();
    // The Sun is a disk on both pages.
    for number in [1, 2] {
        let page = page(&mut m, number);
        assert_eq!(page[100 * 320 + 100], 14);
        assert_ne!(page[104 * 320 + 104], 14);
    }
    let sizes = [14, 8, 3].map(|color| count(&mut m, 1, color));
    assert!(sizes[0] > sizes[1] && sizes[1] > sizes[2], "{sizes:?}");
    // At launch Voyager is under Earth's disk, but on page 2, where the trail
    // is kept.
    assert_ne!(count(&mut m, 2, 5), 0);
    // Mercury and Venus are gone: their old palette slots are unused.
    assert_eq!([6, 7].map(|color| count(&mut m, 1, color)), [0, 0]);
    frame(&mut m);
    // The planets are drawn on page 1 only.
    for color in [3, 2, 8, 11, 9, 10] {
        assert_eq!(count(&mut m, 2, color), 0, "{color}");
        assert_ne!(count(&mut m, 1, color), 0, "{color}");
    }
}

#[test]
fn the_title_is_green_on_both_pages() {
    const TITLE: u8 = 12;
    let mut m = first_frame();
    assert_eq!(slot_color(m.cpu.bus.text(), TITLE)[1], 255);
    for number in [1, 2] {
        assert!(count(&mut m, number, TITLE) >= 40);
        let page = page(&mut m, number);
        assert!(!page[..4 * 320].contains(&TITLE));
        // 20 characters from x 8.
        assert!(!page[4 * 320 + 168..5 * 320].contains(&TITLE));
    }
}

/// Reads cells of 8×8 pixels on page 1 from (x, 188), drawn from the font with
/// slot 12 on black. A cell that is no glyph reads as '?'.
fn page_text(m: &mut Computer, x: usize, cells: usize) -> String {
    let font = m.cpu.bus.text()[FONT_BASE..].to_vec();
    let page = page(m, 1);
    let shows = |cell: usize, ch: u8| {
        let glyph = &font[usize::from(ch - 0x20) * 8..][..8];
        glyph.iter().enumerate().all(|(row, bits)| {
            let pixels = &page[(188 + row) * 320 + x + cell * 8..][..8];
            let ink = |col: usize| if bits & 0x80 >> col != 0 { 12 } else { 0 };
            pixels.iter().enumerate().all(|(col, &p)| p == ink(col))
        })
    };
    let read = |cell| (0x20..=0x7e).find(|&ch| shows(cell, ch)).unwrap_or(b'?');
    (0..cells).map(|cell| char::from(read(cell))).collect()
}

#[test]
fn the_mission_date() {
    let mut m = first_frame();
    assert_eq!(page_text(&mut m, 256, 7), "1977-08");
    // 1977-08-20 and 2 years and 100/256, then 23 years.
    for (clock, want) in [([0, 100, 2], "1980-01"), ([0, 0, 23], "2000-08")] {
        poke(&mut m, 0x74, &clock);
        frame(&mut m);
        assert_eq!(page_text(&mut m, 256, 7), want);
    }
}

/// Runs to 20 years: the lower left label names the launch and then each planet
/// with the date shown at that turn, each cleared a mission year after it was
/// drawn. Voyager ends right of the Sun and on the page.
#[test]
fn labels_and_the_way_out() {
    let mut m = example("orbits.asm");
    let mut events: Vec<(String, String, usize)> = Vec::new();
    let mut checks = vec![20 * 256, 13 * 256];
    while let Some(&check) = checks.last() {
        frame(&mut m);
        let now = clock(&m);
        if now < 14 * 256 {
            let label = page_text(&mut m, 8, 15).trim_end().to_owned();
            if events.last().is_none_or(|last| last.0 != label) {
                events.push((label, page_text(&mut m, 256, 7), now));
            }
        }
        if now >= check {
            checks.pop();
            let ((x, y), off) = voyager(&m);
            assert!(!off && (101..320).contains(&x), "at {now}/256: ({x}, {y})");
        }
    }
    let names = ["Launch", "Jupiter", "Saturn", "Uranus", "Neptune"];
    assert_eq!(events.len(), 2 * names.len(), "{events:?}");
    assert_eq!(events[0].0, "Launch 1977-08");
    for (name, [label, blank]) in names.iter().zip(events.as_chunks().0) {
        assert_eq!(label.0, format!("{name} {}", label.1));
        assert_eq!(blank.0, "");
        assert!((256..=258).contains(&(blank.2 - label.2)), "{name}");
    }
}

/// 65536/STEPL frames a year; at 1,023,000 Hz a one-minute year is 61.4 million
/// cycles, so STEPL and STEPH assume about 107,000 cycles a frame.
#[test]
fn a_frame_fits_a_one_minute_year() {
    let mut m = first_frame();
    let before = m.cpu.core.cycles;
    frame(&mut m);
    let took = m.cpu.core.cycles - before;
    assert!((98_000..=116_000).contains(&took), "{took} cycles");
    // The timer keeps the pace, also when a label is drawn (ADR 0148).
    let start = m.cpu.core.cycles;
    for n in 1..=600 {
        frame(&mut m);
        let mean = (m.cpu.core.cycles - start) / n;
        assert!(
            n < 10 || (105_930..=108_070).contains(&mean),
            "{mean} cycles"
        );
    }
}

#[test]
fn a_key_ends_the_flight() {
    let mut m = first_frame();
    poke(&mut m, 0x27, &[0x80]);
    let pc = m.cpu.core.pc;
    assert_eq!((go(&mut m, pc).stop, peek(&m, 0x28)), (Stop::Rts, 0));
}

/// Flies to 12.5 years beside the model. The 6502 must match it every frame;
/// the model then gives the distances and speeds that pixels cannot.
#[test]
fn the_mission_matches_the_model() {
    /// A planet's closest pass: its distance in AU, Voyager's pixel, and how
    /// far that is from the planet's.
    type Pass = (f64, (i32, i32), f64);
    let c = Constants::read();
    let mut model = Model::new(&c);
    let mut m = example("orbits.asm");
    let mut passes: [Pass; FLYBYS] = [(f64::INFINITY, (0, 0), 0.0); FLYBYS];
    let long = |m: &Computer, at: usize| {
        let bytes = m.cpu.core.memory[at..at + 4].try_into().unwrap();
        i32::from_le_bytes(bytes)
    };
    let mut launch = None;
    let mut last = (0, 0);
    let mut costs = Vec::new();
    loop {
        let (before, was_at) = (m.cpu.core.cycles, model.r);
        frame(&mut m);
        costs.push(m.cpu.core.cycles - before);
        let n = model.frame;
        let state = [0xb0, 0xb4, 0xb8, 0xbc].map(|at| long(&m, at));
        let want = [model.at.0, model.at.1, model.speed.0, model.speed.1];
        assert_eq!(state, want, "frame {n}");
        let (at, off) = voyager(&m);
        assert_eq!(off, model.off, "frame {n}");
        assert!(off || at == model.pixel, "frame {n}: {at:?}");
        for planet in 0..PLANETS {
            let want = model.planet_pixel(planet);
            assert_eq!(planet_pixel(&m, planet), want, "frame {n}, {planet}");
        }
        if launch.replace(launch.unwrap_or(at)).is_some() && !off {
            let jump = (at.0 - last.0).abs().max((at.1 - last.1).abs());
            assert!(jump <= 1, "frame {n}: {last:?} to {at:?}");
        }
        last = at;
        let years = model.years();
        for (k, pass) in passes.iter_mut().enumerate() {
            let near = (years - GIANTS[k].real).abs() <= 0.05;
            if near && model.distance(k) < pass.0 {
                let (px, py) = model.planet_pixel(JUPITER + k);
                let pixels = f64::from(at.0 - px).hypot(f64::from(at.1 - py));
                *pass = (model.distance(k), at, pixels);
            }
        }
        if years >= 12.5 {
            let speed = model.per_year(model.speed);
            assert!((2.72..=3.68).contains(&speed), "{speed} AU a year");
            break;
        }
        model.step();
        assert!(years < 12.4 || model.r >= was_at);
    }
    // The trail on page 2 holds the launch and the four encounters.
    let trail = page(&mut m, 2);
    let near = |(x, y): (i32, i32)| {
        let around = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (x + dx, y + dy)));
        let mut on_page = around.filter(|&(x, y)| (0..320).contains(&x) && (0..200).contains(&y));
        on_page.any(|(x, y)| trail[(y * 320 + x) as usize] == 5)
    };
    assert!(near(launch.unwrap()));
    // The disks of Jupiter to Neptune.
    for ((giant, pass), radius) in GIANTS.iter().zip(passes).zip([3.0, 2.0, 2.0, 2.0]) {
        let (au, at, pixels) = pass;
        assert!(
            au <= 0.05 && pixels <= radius + 1.0,
            "{}: {au} AU",
            giant.name
        );
        assert!(near(at), "the trail misses {}", giant.name);
    }
    assert!(model.turns.iter().all(Option::is_some));
    // Frames cost the same at 12.5 years as at the start: no trail walk.
    let grown = costs[costs.len() - 1] as f64 / costs[2] as f64 - 1.0;
    assert!(grown.abs() <= 0.05, "{grown}");
}

/// Jupiter and Saturn speed Voyager up, and every turn keeps the speed past the
/// planet.
#[test]
fn every_turn_keeps_the_relative_speed() {
    let c = Constants::read();
    let mut m = Model::new(&c);
    for (k, giant) in GIANTS.iter().enumerate() {
        let (mut before, mut relative) = (0.0, 0.0);
        while m.turns[k].is_none() {
            assert!(m.years() <= 13.0, "no flyby of {}", giant.name);
            (before, relative) = (m.per_year(m.speed), m.relative_speed(k));
            m.step();
        }
        // The turn happens inside a step; compare the speeds around it.
        let after = m.relative_speed(k);
        assert!(
            (after - relative).abs() / relative <= 0.01,
            "{}",
            giant.name
        );
        assert!(k >= 2 || m.per_year(m.speed) > before, "{}", giant.name);
    }
}

/// Neptune's whole orbit is on the page, and Voyager uses the same 17 pixels a
/// square root of an AU.
#[test]
fn distances_show_by_their_square_root() {
    let c = Constants::read();
    let mut m = Model::new(&c);
    let from_sun = |(x, y): (i32, i32)| f64::from(x - 100).hypot(f64::from(y - 100));
    for angle in (0..65536).step_by(64) {
        m.phases[NEPTUNE] = angle << 8;
        let (x, y) = m.planet_pixel(NEPTUNE);
        assert!((from_sun((x, y)) - 93.0).abs() <= 1.0, "angle {angle}");
        assert!((2..318).contains(&x) && (2..198).contains(&y));
    }
    for degrees in [0.0_f64, 37.0, 90.0, 145.0, 180.0, 270.0, 333.0] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let au = 16.0 * f64::from(1 << 24);
        m.at = ((au * cos) as i32, (au * sin) as i32);
        m.geometry();
        m.display();
        assert!((from_sun(m.pixel) - 68.0).abs() <= 1.0, "{degrees} degrees");
    }
}

#[test]
fn planets_have_their_real_periods() {
    let c = Constants::read();
    for (k, giant) in GIANTS.iter().enumerate() {
        let frames = f64::from(1 << 24) / f64::from(c.steps[JUPITER + k]);
        let years = frames * f64::from(c.step) / 65536.0;
        assert!(
            (years - giant.period).abs() / giant.period <= 0.005,
            "{}",
            giant.name
        );
    }
}

/// The pixel the display would paint now.
fn shown_pixel(m: &Computer, x: i32, y: i32) -> [u8; 4] {
    let bus = &m.cpu.bus;
    let picture = format_bitmap(bus.text(), Some(bus.shown()), Some(bus.other()));
    picture.pixel(x as usize, y as usize)
}

/// The middle of two colors, which half alpha gives.
fn is_between(got: [u8; 4], a: [u8; 4], b: [u8; 4]) -> bool {
    let middle = |i: usize| (i32::from(a[i]) + i32::from(b[i])) / 2;
    got[3] == 255 && (0..3).all(|i| (i32::from(got[i]) - middle(i)).abs() <= 2)
}

#[test]
fn planets_are_half_see_through() {
    let mut m = first_frame();
    let color = |m: &Computer, slot| slot_color(m.cpu.bus.text(), slot);
    for slot in [3, 2, 8, 11, 9, 10] {
        assert_eq!(color(&m, slot)[3], 128);
    }
    assert_eq!([14, 5].map(|slot| color(&m, slot)[3]), [255, 255]);
    assert_eq!(shown_pixel(&m, 100, 100), color(&m, 14));
    // Mars is far from the trail, so it is over black.
    let (x, y) = planet_pixel(&m, MARS);
    let at = (y * 320 + x) as usize;
    assert_eq!((page(&mut m, 1)[at], page(&mut m, 2)[at]), (2, 0));
    assert!(is_between(shown_pixel(&m, x, y), color(&m, 2), [0; 4]));
    // Showing the other page swaps the layers.
    m.store(PAGE_2, 0);
    assert_eq!(shown_pixel(&m, x, y), [0, 0, 0, 255]);
}

/// Runs to the encounter with Jupiter and finds a pixel of its disk that lies
/// over the trail.
#[test]
fn the_trail_shows_through_jupiter() {
    let mut m = example("orbits.asm");
    loop {
        frame(&mut m);
        assert!(clock(&m) < 2 * 256, "the trail never showed through");
        if clock(&m) < 460 {
            continue;
        }
        let (jx, jy) = planet_pixel(&m, JUPITER);
        let disk = (-3..=3).flat_map(|dy| (-3..=3).map(move |dx| (dx, dy)));
        let disk = disk.filter(|(dx, dy)| dx * dx + dy * dy <= 9);
        let both = disk.map(|(dx, dy)| (jx + dx, jy + dy)).find(|&(x, y)| {
            let at = (y * 320 + x) as usize;
            page(&mut m, 1)[at] == 8 && page(&mut m, 2)[at] == 5
        });
        if let Some((x, y)) = both {
            let [jupiter, trail] = [8, 5].map(|slot| slot_color(m.cpu.bus.text(), slot));
            assert!(is_between(shown_pixel(&m, x, y), jupiter, trail));
            return;
        }
    }
}

// The fit.

const AU_KM: f64 = 1.495978707e8;
const YEAR_SECONDS: f64 = 365.25 * 86400.0;
/// Mars's period in Earth years.
const MARS_YEARS: f64 = 1.8808;

/// Fills every constant that does not depend on the fit.
fn derive(c: &mut Constants) {
    let dt = f64::from(c.step) / 65536.0;
    c.kgrav = (4.0 * PI * PI * dt * dt * 44_f64.exp2()).round() as u32;
    for (i, sin) in c.sin.iter_mut().enumerate() {
        let angle = i.min(64) as f64 * PI / 128.0;
        *sin = (32767.0 * angle.sin()).round() as u16;
    }
    let frames = 65536.0 / f64::from(c.step);
    let step = |years: f64| (24_f64.exp2() / (years * frames)).round() as u32;
    c.steps[EARTH] = c.step << 8;
    c.steps[MARS] = step(MARS_YEARS);
    for (k, g) in GIANTS.iter().enumerate() {
        c.steps[JUPITER + k] = step(g.period);
        let influence = g.a * g.ratio.powf(0.4) * 256.0;
        // Speed from the model's own angular rate.
        let rate = f64::from(c.steps[JUPITER + k]) / 24_f64.exp2();
        c.planets[k] = Planet {
            a: (g.a * 24_f64.exp2()).round() as u32,
            v: (g.a * 2.0 * PI * rate * 32_f64.exp2()).round() as u32,
            soi: (influence * influence).round() as u32,
            turn: (32767, 0),
            grad: (g.a * 256.0).round() as u32,
        };
    }
    let earth = (c.phases[EARTH] >> 8) as u16;
    c.start[0] = scale(1 << 24, c.cos(earth));
    c.start[1] = scale(1 << 24, c.sin(earth));
}

fn turn_by(angle: f64) -> (i32, i32) {
    let (sin, cos) = angle.sin_cos();
    (
        (32767.0 * cos).round() as i32,
        (32767.0 * sin).round() as i32,
    )
}

/// The hyperbolic turn 2·asin(1/e) for a pass at `rp` km with a relative speed
/// in AU a year.
fn deflection(speed: f64, rp: f64, mu: f64) -> f64 {
    let v = speed * AU_KM / YEAR_SECONDS;
    2.0 * (1.0 / (1.0 + rp * v * v / mu)).asin()
}

/// Flies the model to a frame with the turns of some planets left out.
fn fly(c: &Constants, frame: u32, no_turn: [bool; FLYBYS]) -> Model<'_> {
    let mut m = Model::new(c);
    m.no_turn = no_turn;
    while m.frame < frame {
        m.step();
    }
    m
}

/// Aims the launch by Newton's method so that Voyager is at Jupiter at a frame.
fn aim(c: &mut Constants, frame: u32) -> bool {
    const H: i32 = 1 << 16;
    for _ in 0..30 {
        let m = fly(c, frame, [true; FLYBYS]);
        let (at, (px, py)) = (m.at, m.planet_at(0));
        let (ex, ey) = (f64::from(px - at.0), f64::from(py - at.1));
        if ex.hypot(ey) < f64::from(1 << 12) {
            return true;
        }
        let slope = [2, 3].map(|axis| {
            let mut moved = c.clone();
            moved.start[axis] += H;
            let near = fly(&moved, frame, [true; FLYBYS]).at;
            [near.0 - at.0, near.1 - at.1].map(|d| f64::from(d) / f64::from(H))
        });
        let [[a, b], [d, e]] = slope;
        let det = a * e - d * b;
        if det == 0.0 {
            return false;
        }
        c.start[2] += ((ex * e - ey * d) / det).round() as i32;
        c.start[3] += ((a * ey - b * ex) / det).round() as i32;
    }
    false
}

fn bytes(numbers: &[u32]) -> String {
    let all = numbers.iter().flat_map(|v| v.to_le_bytes());
    let all: Vec<String> = all.map(|b| format!("${b:02X}")).collect();
    all.join(", ")
}

/// The table section at the end of orbits.asm.
fn constant_block(c: &Constants) -> String {
    let mut out = "; ---- Generated by fit_the_constants (crates/computer/tests/orbits.rs) -----\n"
        .to_owned();
    let mut table = |label: &str, comment: &str, rows: &[String]| {
        let rows = rows.join("\n  .byte ");
        out += &format!("; {comment}\n{label}:\n  .byte {rows}\n");
    };
    table(
        "kgrav",
        "Sun's pull: GM·dt²·2^44, so kgrav / R2 is in 1/2^28 AU/frame²",
        &[bytes(&[c.kgrav])],
    );
    let start = c.start.map(i32::cast_unsigned);
    table(
        "vinit",
        "Voyager x, y (1/2^24 AU) at Earth on 1977-08-20; vx, vy (1/2^32 AU per\n; frame) fitted",
        &[bytes(&start[..2]), bytes(&start[2..])],
    );
    let two = |v: u32| format!("${:02X}, ${:02X}", v & 0xff, v >> 8);
    let radii = c.planets.map(|p| two(p.grad));
    table(
        "gradt",
        "Jupiter, Saturn, Uranus, Neptune orbit radius, 1/256 AU",
        &[radii.join(", ")],
    );
    let records = c.planets.iter().flat_map(|p| {
        let turn = u32::from(p.turn.0 as u16) | u32::from(p.turn.1 as u16) << 16;
        [bytes(&[p.a, p.v]), bytes(&[p.soi, turn])]
    });
    table(
        "pdata",
        "per flyby planet: orbit radius (1/2^24 AU), speed (1/2^32 AU/frame), sphere of\n; influence² (1/65536 AU²), flyby turn cos, sin (1/32768)",
        &records.collect::<Vec<_>>(),
    );
    for (label, shift) in [("f", 0), ("l", 8), ("h", 16)] {
        let steps = c.steps.map(|v| format!("${:02X}", v >> shift & 0xff));
        table(
            &format!("step{label}"),
            &format!(
                "Phase step per frame (2^24 per orbit), byte {label}: Earth, Mars, Jupiter .."
            ),
            &[steps.join(", ")],
        );
    }
    out += "; Quarter-wave sine, 32767·sin(i·π/128), i = 0-64, last entry repeated.\nsin16t:\n";
    for row in c.sin.chunks(6) {
        let row: Vec<String> = row.iter().map(|&v| two(v.into())).collect();
        out += &format!("  .byte {}\n", row.join(", "));
    }
    out
}

/// Solves the launch velocity and the four flyby turns and prints the table
/// block for examples/orbits.asm:
/// `cargo test --release -p six-computer --test orbits -- --ignored --nocapture`.
#[test]
#[ignore = "a tool that refits the Voyager constants"]
fn fit_the_constants() {
    let mut c = Constants::layout(&Source::read());
    derive(&mut c);
    let per_year = 65536.0 / f64::from(c.step);
    let frame_at = |years: f64| (years * per_year).round() as u32;
    // Launch guess: a multiple of Earth's orbital velocity, along it.
    let earth = (c.phases[EARTH] >> 8) as u16;
    let mut multiple = 1.4;
    let mut aimed = false;
    while multiple < 1.9 && !aimed {
        let v = 2.0 * PI * multiple / per_year * 32_f64.exp2();
        c.start[2] = (-v * f64::from(c.sin(earth)) / 32767.0) as i32;
        c.start[3] = (v * f64::from(c.cos(earth)) / 32767.0) as i32;
        aimed = aim(&mut c, frame_at(GIANTS[0].real));
        multiple += 0.02;
    }
    assert!(aimed, "the launch does not reach Jupiter");
    for (k, g) in GIANTS.iter().enumerate() {
        // The state when the turn happens, to bound it.
        let before = std::array::from_fn(|j| j >= k);
        let mut m = fly(&c, 0, before);
        while !m.done[k] && m.frame < frame_at(g.real + 0.5) {
            m.step();
        }
        let speed = m.relative_speed(k);
        let most = deflection(speed, g.radius, g.mu);
        let least = deflection(speed, 20.0 * g.radius, g.mu);
        let after = std::array::from_fn(|j| j > k);
        let mut best = (f64::INFINITY, (0, 0));
        for sign in [1.0, -1.0] {
            let mut angle = least;
            while angle <= most {
                c.planets[k].turn = turn_by(sign * angle);
                let miss = match GIANTS.get(k + 1) {
                    // How near it comes to the next planet.
                    Some(next) => {
                        let mut m = Model::new(&c);
                        m.no_turn = after;
                        let window = frame_at(next.real - 0.05)..frame_at(next.real + 0.05);
                        let mut miss = f64::INFINITY;
                        while m.frame < window.end {
                            m.step();
                            if m.frame >= window.start {
                                miss = miss.min(m.distance(k + 1));
                            }
                        }
                        miss
                    }
                    // Leave Neptune at 3.2 AU a year.
                    None => {
                        let m = fly(&c, frame_at(12.5), after);
                        (m.per_year(m.speed) - 3.2).abs()
                    }
                };
                if miss < best.0 {
                    best = (miss, c.planets[k].turn);
                }
                angle += 0.05 * PI / 180.0;
            }
        }
        c.planets[k].turn = best.1;
    }
    let block = constant_block(&c);
    print!("{block}");
    let source = std::fs::read_to_string(repository().join("examples/orbits.asm")).unwrap();
    // The example has comments of its own around the tables.
    let data = |text: &str| -> Vec<String> {
        let lines = text.lines().filter(|line| line.contains(".byte"));
        lines.map(|line| line.trim().to_owned()).collect()
    };
    let have = data(&source);
    for line in data(&block) {
        assert!(have.contains(&line), "orbits.asm lacks {line}");
    }
}
