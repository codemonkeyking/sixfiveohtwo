//! examples/life.asm beside a model of its rules, and the sound and text of
//! examples/ttt.asm.

mod common;

use std::cell::RefCell;
use std::io::Read;
use std::rc::Rc;

use common::*;
use six_computer::sound::SoundSink;
use six_computer::{Computer, HostedOptions};
use six_cpu::Stop;

const WIDE: usize = 50;
const HIGH: usize = 24;

fn cell(m: &Computer, x: usize, y: usize) -> (u8, u8) {
    let text = m.cpu.bus.text();
    let at = y * 80 + x;
    (text[0x0400 + at], text[0x0b80 + at])
}

fn row(m: &Computer, y: usize, from: usize, to: usize) -> String {
    (from..to)
        .map(|x| char::from(cell(m, x, y).0.max(b' ')))
        .collect()
}

/// Runs to the next frame, and gives the cycles it took.
fn frame(m: &mut Computer) -> u64 {
    let before = m.cpu.core.cycles;
    let pc = if before == 0 { 0x0a00 } else { m.cpu.core.pc };
    assert_eq!(go(m, pc).stop, Stop::Brk);
    m.cpu.core.cycles - before
}

/// How long each cell has been alive, 0 for a dead one, up to 15.
type Board = [[u8; WIDE]; HIGH];

fn next(old: &Board) -> Board {
    let alive = |x: Option<usize>, y: usize| {
        let row = old.get(y).filter(|_| y > 0);
        let age = x.and_then(|x| row?.get(x).copied());
        u8::from(age.unwrap_or(0) != 0)
    };
    let mut new = *old;
    for (y, line) in new.iter_mut().enumerate().skip(1) {
        for (x, age) in line.iter_mut().enumerate() {
            let columns = [x.checked_sub(1), Some(x), Some(x + 1)];
            let rows = [y - 1, y, y + 1];
            let block = rows.map(|v| columns.map(|u| alive(u, v)).iter().sum::<u8>());
            let near = block.iter().sum::<u8>() - alive(Some(x), y);
            *age = match (*age, near) {
                (0, 3) => 1,
                (1.., 2 | 3) => (*age + 1).min(15),
                _ => 0,
            };
        }
    }
    new
}

fn shown(m: &Computer) -> Board {
    let mut board = [[0; WIDE]; HIGH];
    for (y, line) in board.iter_mut().enumerate().skip(1) {
        for (x, age) in line.iter_mut().enumerate() {
            let (glyph, color) = cell(m, x, y);
            assert!(
                matches!((glyph, color), (b'O', 0x10..) | (b' ', 0)),
                "{x},{y}: {glyph:02X} {color:02X}"
            );
            assert_eq!(color & 15, 0);
            *age = color >> 4;
        }
    }
    board
}

#[test]
fn life_follows_its_rules() {
    let mut m = example("life.asm");
    frame(&mut m);
    let mut board = shown(&m);
    assert_eq!(board.iter().flatten().filter(|&&v| v == 1).count(), 36);
    let panel: Vec<String> = (0..HIGH).map(|y| row(&m, y, 50, 80)).collect();
    assert!(panel[0].starts_with("| Conway's Game of Life"));
    let mut slowest = 0;
    for generation in 1..=150 {
        slowest = slowest.max(frame(&mut m));
        board = next(&board);
        assert!(shown(&m) == board, "generation {generation}");
        assert_eq!(row(&m, 0, 14, 35), "press any key to exit");
        for (y, line) in panel.iter().enumerate() {
            assert_eq!(&row(&m, y, 50, 80), line);
            assert_eq!(cell(&m, 50, y), (b'|', 0x80));
        }
    }
    println!("a generation takes up to {slowest} cycles");
    assert!(slowest < 330_000, "{slowest}");
}

/// Plays keys until the program waits for more, and gives what it stored to the
/// sound device: a register and a value each.
fn press(m: &mut Computer, heard: &Rc<RefCell<Vec<(u8, u8)>>>, key: u8) -> Vec<(u8, u8)> {
    heard.borrow_mut().clear();
    m.cpu.core.memory[0x27] = key | 0x80;
    let mut options = HostedOptions::limit(16_000_000);
    m.run_hosted(0xffff, &mut options);
    heard.borrow().clone()
}

struct Sounds(Rc<RefCell<Vec<(u8, u8)>>>);

impl SoundSink for Sounds {
    fn store(&mut self, _: u64, reg: u8, value: u8) {
        self.0.borrow_mut().push((reg, value));
    }
    fn reset(&mut self, _: u64) {}
    fn queue(&mut self, _: u64, _: &[u8]) {}
    fn file(&mut self, _: u64, _: Box<dyn Read>, _: u64) {}
}

/// Which voices a list of stores starts.
fn started(stores: &[(u8, u8)]) -> usize {
    let gates = stores.iter();
    gates
        .filter(|(reg, v)| reg & 15 == 0 && *reg < 0x30 && v & 1 == 1)
        .count()
}

#[test]
fn ttt_sounds_and_shows_its_board() {
    let mut m = example("ttt.asm");
    let heard = Rc::<RefCell<Vec<_>>>::default();
    m.cpu.bus.set_sound(Some(Box::new(Sounds(heard.clone()))));
    // The seed decides who starts.
    poke(&mut m, 0x0c, &[1, 0]);
    go(&mut m, 0x0a00);
    assert_eq!(row(&m, 1, 31, 50), "Example Tic Tac Toe");
    assert_eq!(row(&m, 10, 34, 45), "---+---+---");
    let marks = |m: &Computer| {
        let cells = (0..9).map(|n| cell(m, 35 + n % 3 * 4, 9 + n / 3 * 2).0);
        cells.filter(|v| matches!(v, b'X' | b'O')).count()
    };
    let mut before = marks(&m);
    let mut ended = false;
    for key in b"123456789" {
        let stores = press(&mut m, &heard, *key);
        let now = marks(&m);
        ended = row(&m, 18, 36, 50) == "PLAY AGAIN Y/N";
        if ended {
            assert!(started(&stores) >= 4, "a mark and a chord of three");
            break;
        }
        // X and the answer of O each have a note, and a taken cell has none.
        assert_eq!(started(&stores), now - before, "key {}", key - b'0');
        before = now;
    }
    assert!(ended);
    let result = row(&m, 16, 36, 42);
    assert!(
        ["X WINS", "O WINS", "DRAW  "].contains(&&result[..]),
        "{result}"
    );
    let score = row(&m, 1, 66, 75);
    let want = match &result[..1] {
        "X" => "X:01 O:00",
        "O" => "X:00 O:01",
        _ => "X:00 O:00",
    };
    assert_eq!(score, want);
}
