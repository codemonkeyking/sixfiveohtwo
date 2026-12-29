//! sudoku: what a person sees of a game. Its solver, its puzzles and its rules have
//! tests in C, in examples/test/sudoku_test.c.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use six_examples::*;

/// The colors of sudoku.c.
const EMPTY: u8 = 16;
const GIVEN: u8 = 17;
const MARKED: u8 = 18;
const FOUND: u8 = 19;
const RULE: u8 = 20;
const DARK: u8 = 21;
const BLUE: u8 = 22;
const SMALL: u8 = 23;
const CURSOR: u8 = 24;
const RED: u8 = 25;
const PAPER: u8 = 26;

/// The keys that the kernal makes of the arrows, and others.
const LEFT: u8 = 0x08;
const DOWN: u8 = 0x0e;
const UP: u8 = 0x10;
const RIGHT: u8 = 0x15;
const ESC: u8 = 0x1b;

/// Where rows and columns begin, and how large a cell is.
const EDGE: [usize; 9] = [4, 25, 46, 69, 90, 111, 134, 155, 176];
const SIZE: usize = 20;

const EASY: &str =
    "5..8.6.........2.7..1.....3...6...19.5..3..7.84...7...9.....4..7.8.........3.9..2";
const SOLVED: &str =
    "573826941684193257291475683327648519156932874849517326962751438738264195415389762";
const PAIR: &str =
    "..618.5..8....9......4...7..2..1..4.4.78.51.9.8..2..6..7...1......5....3..1.489..";
const GUESS: &str =
    ".4......3....437.....91.....83........9.72..1..6.9.8...1...7.4..2.15...9.......8.";

/// The game with a puzzle, as from a file. It is built once, with a place for the puzzle.
fn game(puzzle: &str) -> Show {
    static IMAGE: LazyLock<Vec<u8>> = LazyLock::new(|| {
        let source = format!(
            "#define main game\n#include \"sudoku.c\"\n#undef main
            static const char cells[] = \"{}\";
            int main(void) {{ unsigned char i; set_up(); TMRPER = JIFFY; TMRCTL = TMRRUN;
            for (i = 0; i < 81; ++i) {{ puzzle[i] = cells[i] == '.' ? 0 : cells[i] - '0'; }}
            start(puzzle); solutions(); memcpy(answer, solved, 81); start(puzzle);
            level = grade(); open_page(); begin_game(); play(); return 0; }}",
            "?".repeat(81)
        );
        let w = Workshop::with_source(&source);
        w.root.copy("examples/bin/sudoku.c", "bin/sudoku.c");
        w.build("").image()
    });
    let mut image = IMAGE.clone();
    let at = image.windows(81).position(|w| w == [b'?'; 81]).unwrap();
    image[at..at + 81].copy_from_slice(puzzle.as_bytes());
    let mut s = Show::image(&image, EVENING, Disc::default());
    s.ready();
    while text(&s, 23) != "New     Quit" {
        s.frames(1);
    }
    s.frames(2);
    s
}

/// The program as the shell starts it, when it asks for a grade.
fn asked() -> Show {
    let mut s = Show::new("sudoku.c");
    s.ready();
    while text(&s, 9) != "3 Hard" {
        s.frames(1);
    }
    s
}

fn press(s: &mut Show, key: u8) {
    s.press(key);
    s.frames(3);
}

fn keys(s: &mut Show, keys: &[u8]) {
    for &key in keys {
        press(s, key);
    }
}

/// The pixels of a cell.
fn cell(s: &Show, at: usize) -> Vec<u8> {
    let (x, y) = (EDGE[at % 9], EDGE[at / 9]);
    (0..SIZE * SIZE)
        .map(|i| s.page()[(y + i / SIZE) * 320 + x + i % SIZE])
        .collect()
}

/// The ground of a cell, inside of its frames and below its digit.
fn ground(s: &Show, at: usize) -> u8 {
    cell(s, at)[16 * SIZE + 3]
}

/// The shape of the large digit in a cell, and its color.
fn shape(s: &Show, at: usize) -> Option<(Vec<bool>, u8)> {
    let pixels = cell(s, at);
    let color = *pixels.iter().find(|p| [DARK, BLUE].contains(p))?;
    // Without the last rows, where the mark of a clash is.
    Some((
        pixels[..15 * SIZE].iter().map(|&p| p == color).collect(),
        color,
    ))
}

/// What each digit looks like, from the digits that EASY gives.
fn shapes() -> BTreeMap<Vec<bool>, char> {
    let s = game(EASY);
    let mut known = BTreeMap::new();
    for (at, c) in EASY.chars().enumerate().filter(|(_, c)| *c != '.') {
        let (shape, color) = shape(&s, at).unwrap();
        assert_eq!(color, DARK);
        assert_eq!(*known.entry(shape).or_insert(c), c, "cell {at}");
    }
    assert_eq!(known.len(), 9);
    known
}

/// The digits on the board, with a dot for an empty cell.
fn board(s: &Show, shapes: &BTreeMap<Vec<bool>, char>) -> String {
    (0..81)
        .map(|at| shape(s, at).map_or('.', |(shape, _)| shapes[&shape]))
        .collect()
}

/// The small digits in a cell.
fn notes(s: &Show, at: usize) -> Vec<usize> {
    let pixels = cell(s, at);
    (1..10)
        .filter(|d| {
            let (x, y) = (3 + (d - 1) % 3 * 6, 2 + (d - 1) / 3 * 6);
            (0..15).any(|i| pixels[(y + i / 3) * SIZE + x + i % 3] == SMALL)
        })
        .collect()
}

fn cursor(s: &Show) -> Vec<usize> {
    (0..81).filter(|&at| cell(s, at)[0] == CURSOR).collect()
}

/// A line of the panel, read with the font.
fn text(s: &Show, row: usize) -> String {
    let font = &s.m.cpu.bus.text()[0xf800..0xfb00];
    let line: String = (0..15)
        .map(|c| {
            let glyph: Vec<u8> = (0..8)
                .map(|y| {
                    (0..8).fold(0, |bits, x| {
                        let p = s.page()[(row * 8 + y) * 320 + 200 + c * 8 + x];
                        bits << 1 | u8::from(p != PAPER)
                    })
                })
                .collect();
            let n = font.chunks(8).position(|g| g == glyph);
            n.map_or('?', |n| char::from(n as u8 + 32))
        })
        .collect();
    line.trim_end().to_string()
}

fn click(s: &mut Show, x: usize, y: usize) {
    let pad = s.m.cpu.bus.pad();
    pad.point(Some((x as f64 / 320.0, y as f64 / 200.0)));
    pad.press_button(1);
    s.frames(3);
    s.m.cpu.bus.pad().release_button(1);
    s.frames(3);
}

#[test]
fn the_board_shows_the_puzzle() {
    let shapes = shapes();
    let s = game(PAIR);
    assert_eq!(board(&s, &shapes), PAIR);
    for (at, c) in PAIR.chars().enumerate() {
        assert_eq!(ground(&s, at), if c == '.' { EMPTY } else { GIVEN });
    }
    assert_eq!(cursor(&s), [40]);
    assert_eq!(text(&s, 0), "SUDOKU");
    assert_eq!(text(&s, 2), "MEDIUM");
    assert_eq!(text(&s, 3), "DIGITS");
}

#[test]
fn given_and_entered_digits_differ_also_in_gray() {
    let s = game(EASY);
    let apart = |a, b| (s.level(a) as i32 - s.level(b) as i32).abs();
    assert!(apart(EMPTY, GIVEN) > 80);
    assert!(apart(EMPTY, DARK) > 300 && apart(GIVEN, DARK) > 300);
    assert!(apart(EMPTY, BLUE) > 300 && apart(EMPTY, SMALL) > 300);
}

#[test]
fn digits_are_entered_and_emptied() {
    let shapes = shapes();
    let mut s = game(EASY);
    keys(&mut s, &[UP, UP, UP, UP, LEFT, LEFT, LEFT]);
    assert_eq!(cursor(&s), [1]);
    press(&mut s, b'7');
    assert_eq!(shape(&s, 1).unwrap().1, BLUE);
    assert_eq!(&board(&s, &shapes)[..3], "57.");
    press(&mut s, b'0');
    assert_eq!(board(&s, &shapes), EASY);
    keys(&mut s, b"7.");
    assert_eq!(board(&s, &shapes), EASY);
    keys(&mut s, &[b'7', 0x7f]);
    assert_eq!(board(&s, &shapes), EASY);
    keys(&mut s, &[LEFT, b'3']); // 5 was given
    assert_eq!(board(&s, &shapes), EASY);
    keys(&mut s, &[LEFT]);
    assert_eq!(cursor(&s), [8]);
    keys(&mut s, &[UP, RIGHT, DOWN]);
    assert_eq!(cursor(&s), [0]);
}

#[test]
fn a_click_chooses_a_cell() {
    let mut s = game(EASY);
    click(&mut s, EDGE[7] + 10, EDGE[2] + 10);
    assert_eq!(cursor(&s), [2 * 9 + 7]);
    click(&mut s, 250, 100);
    assert_eq!(cursor(&s), [2 * 9 + 7]);
}

#[test]
fn candidates_have_their_places() {
    let mut s = game(EASY);
    keys(&mut s, &[UP, UP, UP, UP]);
    assert_eq!(cursor(&s), [4]);
    keys(&mut s, b"p37");
    assert_eq!(text(&s, 3), "CANDIDATES");
    assert_eq!(notes(&s, 4), [3, 7]);
    press(&mut s, b'3');
    assert_eq!(notes(&s, 4), [7]);
    keys(&mut s, b"p2");
    assert_eq!(text(&s, 3), "DIGITS");
    assert!(shape(&s, 4).is_some());
    press(&mut s, b'u');
    assert_eq!((shape(&s, 4), notes(&s, 4)), (None, vec![7]));
    press(&mut s, b'a');
    assert_eq!(notes(&s, 1), [2, 3, 7, 9]);
    press(&mut s, b'u');
    assert_eq!((notes(&s, 1), notes(&s, 4)), (vec![], vec![7]));
}

#[test]
fn a_digit_is_highlighted() {
    let mut s = game(EASY);
    press(&mut s, b'a');
    press(&mut s, b'f');
    assert_eq!(text(&s, 5), "FIND");
    press(&mut s, b'7');
    assert_eq!(text(&s, 5), "");
    for (at, c) in EASY.chars().enumerate() {
        assert_eq!(ground(&s, at) == FOUND, c == '7', "cell {at}");
    }
    // the small 7 of the second cell stands in a block
    let block = |s: &Show| cell(s, 1)[13 * SIZE + 2] == RULE;
    assert!(block(&s));
    keys(&mut s, b"f0");
    assert!(!block(&s));
    assert!((0..81).all(|at| ground(&s, at) != FOUND));
}

#[test]
fn wrong_entries_are_marked() {
    let mut s = game(EASY);
    keys(&mut s, &[UP, UP, UP, UP, LEFT, LEFT, LEFT]);
    let red = |s: &Show, at| cell(s, at).iter().filter(|&&p| p == RED).count();
    press(&mut s, b'5'); // beside a 5
    let clash = red(&s, 1);
    assert!(clash > 0);
    assert_eq!(red(&s, 0), clash);
    press(&mut s, b'3'); // wrong, but not yet to be seen
    assert_eq!((red(&s, 0), red(&s, 1)), (0, 0));
    press(&mut s, b'c');
    assert!(red(&s, 1) > 0);
    press(&mut s, b'7');
    press(&mut s, b'c');
    assert_eq!(red(&s, 1), 0);
}

#[test]
fn a_change_draws_only_its_cells() {
    let mut s = game(EASY);
    let before: Vec<_> = (0..81).map(|at| cell(&s, at)).collect();
    // What is drawn again would lose this mark.
    let marked: Vec<usize> = (0..81).filter(|&at| at != 40 && at != 41).collect();
    let page = |at: usize| EDGE[at / 9] * 320 + 320 + EDGE[at % 9] + 1;
    for &at in &marked {
        s.m.cpu.bus.bank_mut(2).unwrap()[page(at)] = 99;
    }
    press(&mut s, RIGHT);
    press(&mut s, b'2');
    for &at in &marked {
        assert_eq!(s.page()[page(at)], 99, "cell {at}");
    }
    assert_ne!(cell(&s, 41), before[41]);
}

#[test]
fn a_hint_tells_and_then_does_it() {
    let shapes = shapes();
    let mut s = game(EASY);
    press(&mut s, b'h');
    assert_eq!(text(&s, 5), "ONLY PLACE");
    assert_eq!(text(&s, 6), "In box 2 one");
    assert_eq!(text(&s, 11), "H: do it");
    for at in 0..81 {
        let in_box = at / 27 == 0 && at % 9 / 3 == 1;
        assert_eq!(ground(&s, at) == MARKED, in_box, "cell {at}");
    }
    assert_eq!(board(&s, &shapes), EASY);
    press(&mut s, b'h');
    assert_eq!(text(&s, 5), "");
    assert_eq!(board(&s, &shapes).chars().nth(14), Some('3'));
    assert!((0..81).all(|at| ground(&s, at) != MARKED));
}

#[test]
fn another_command_drops_a_hint() {
    let shapes = shapes();
    let mut s = game(EASY);
    keys(&mut s, b"hc");
    assert_eq!(text(&s, 5), "");
    press(&mut s, b'h');
    assert_eq!(text(&s, 5), "ONLY PLACE");
    assert_eq!(board(&s, &shapes), EASY);
}

#[test]
fn a_hint_finds_an_error() {
    let mut s = game(EASY);
    keys(&mut s, &[UP, UP, UP, UP, LEFT, LEFT, LEFT, b'3', b'h']);
    assert_eq!(text(&s, 5), "WRONG ENTRY");
    assert!(!cell(&s, 1).contains(&RED));
    press(&mut s, b'h');
    assert!(cell(&s, 1).contains(&RED));
}

#[test]
fn a_guess_is_told() {
    let mut s = game(GUESS);
    assert_eq!(text(&s, 2), "GUESS");
    for _ in 0..200 {
        press(&mut s, b'h');
        if text(&s, 5) == "NO STEP HELPS" {
            return;
        }
    }
    panic!("it never needs a guess");
}

#[test]
fn the_machine_solves_to_the_end() {
    let shapes = shapes();
    let mut s = game(EASY);
    keys(&mut s, &[UP, UP, UP, UP, LEFT, LEFT, LEFT, b'3']);
    let from = s.cycles();
    press(&mut s, b's');
    assert_eq!(text(&s, 11), "Any key stops");
    assert_eq!(text(&s, 5), "ONLY PLACE");
    assert_ne!(shape(&s, 1).map(|(shape, _)| shapes[&shape]), Some('3'));
    while text(&s, 5) != "SOLVED" {
        s.frames(1);
        assert!(s.cycles() - from < 100 * HZ, "{}", board(&s, &shapes));
    }
    assert_eq!(board(&s, &shapes), SOLVED);
    assert!(s.cycles() - from > 50 * HZ, "a step a second");
}

#[test]
fn a_key_stops_the_machine() {
    let shapes = shapes();
    let mut s = game(EASY);
    press(&mut s, b's');
    s.frames(150);
    press(&mut s, b' ');
    let stopped = board(&s, &shapes);
    let set = |b: &str| b.chars().filter(|&c| c != '.').count();
    assert!((2..6).contains(&(set(&stopped) - set(EASY))), "{stopped}");
    s.frames(150);
    assert_eq!(board(&s, &shapes), stopped);
    assert_eq!(text(&s, 5), "");
    press(&mut s, b'u'); // all of it
    assert_eq!(board(&s, &shapes), EASY);
}

#[test]
fn the_last_digit_solves_it() {
    let mut s = game(&format!("{}...{}", &SOLVED[..39], &SOLVED[42..]));
    keys(
        &mut s,
        &[
            SOLVED.as_bytes()[40],
            RIGHT,
            SOLVED.as_bytes()[41],
            LEFT,
            LEFT,
        ],
    );
    assert_eq!(text(&s, 5), "");
    press(&mut s, SOLVED.as_bytes()[39]);
    assert_eq!(text(&s, 5), "SOLVED");
}

/// Waits for a puzzle and gives the seconds that it took.
fn wait_for(s: &mut Show, grade: &str) -> u64 {
    let from = s.cycles();
    while text(s, 2) != grade {
        s.frames(1);
        assert!(s.cycles() - from <= 60 * HZ, "no puzzle in time");
    }
    (s.cycles() - from) / HZ
}

#[test]
fn each_grade_has_its_puzzle_in_time() {
    let shapes = shapes();
    let mut s = asked();
    let mut last = String::new();
    for (key, grade) in [
        (b'1', "EASY"),
        (b'2', "MEDIUM"),
        (b'3', "HARD"),
        (b'3', "HARD"),
    ] {
        s.press(key);
        println!("{grade}: {} s", wait_for(&mut s, grade));
        s.frames(3);
        let now = board(&s, &shapes);
        let set = now.chars().filter(|&c| c != '.').count();
        assert!((17..=50).contains(&set), "{now}");
        assert_ne!(now, last);
        last = now;
        press(&mut s, b'n');
        assert_eq!(text(&s, 5), "NEW PUZZLE");
        assert_eq!(text(&s, 7), "1 Easy");
        assert_eq!(board(&s, &shapes), ".".repeat(81));
    }
}

#[test]
fn it_shows_that_it_works_and_esc_stops_it() {
    let mut s = asked();
    s.press(b'2');
    let mut dots = Vec::new();
    while dots.len() < 4 {
        s.frames(1);
        let now = text(&s, 6);
        if text(&s, 5) == "MAKING ONE" && dots.last() != Some(&now) {
            dots.push(now);
        }
    }
    assert!(dots.iter().any(|d| d == "..."), "{dots:?}");
    let from = s.cycles();
    s.press(ESC);
    while text(&s, 5) != "NEW PUZZLE" {
        s.frames(1);
    }
    assert!(s.cycles() - from < 2 * HZ);
}

#[test]
fn q_and_esc_give_the_shell_its_page_back() {
    for (key, playing) in [(b'q', false), (ESC, false), (b'q', true), (ESC, true)] {
        let mut s = asked();
        if playing {
            s.press(b'3');
            wait_for(&mut s, "HARD");
            s.frames(3);
        }
        s.press(key);
        s.finish();
        assert_eq!(s.memory(0x28), 0, "text mode");
        assert_eq!(s.load(0x0890), 0, "the timer");
        assert!(s.text().trim().is_empty());
        s.left_the_shell_alone();
    }
}
