//! quarry: what a person sees and hears of a game. Its rules have tests in C, in
//! examples/test/quarry_test.c.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use six_computer::sound::SND_CTL;
use six_examples::*;
use six_sound::VOICE_STRIDE;

const LEFT: u8 = 0x08;
const DOWN: u8 = 0x0e;
const UP: u8 = 0x10;
const RETURN: u8 = 0x0d;
const JIFFIES: u64 = 17_050;

fn row(s: &Show, y: usize) -> String {
    s.text()[y * 80..(y + 1) * 80].to_string()
}

fn shows(s: &Show, what: &str) -> bool {
    (0..24).any(|y| row(s, y).contains(what))
}

/// The blocks in the pit, as column and row.
fn pit(s: &Show) -> BTreeSet<(usize, usize)> {
    blocks(s, 28, 12, 2, 20)
}

/// The blocks of the next stone.
fn next(s: &Show) -> BTreeSet<(usize, usize)> {
    blocks(s, 57, 4, 4, 2)
}

fn blocks(s: &Show, left: usize, wide: usize, top: usize, high: usize) -> BTreeSet<(usize, usize)> {
    let mut found = BTreeSet::new();
    for y in 0..high {
        let line = row(s, top + y).into_bytes();
        for x in 0..wide {
            let two = &line[left + 2 * x..left + 2 * x + 2];
            assert_eq!(two[0], two[1], "half a block in row {y}");
            if two[0] != b' ' {
                found.insert((x, y));
            }
        }
    }
    found
}

/// The same blocks, moved to the left and the top.
fn corner(blocks: &BTreeSet<(usize, usize)>) -> BTreeSet<(usize, usize)> {
    let x = blocks.iter().map(|b| b.0).min().unwrap();
    let y = blocks.iter().map(|b| b.1).min().unwrap();
    blocks.iter().map(|b| (b.0 - x, b.1 - y)).collect()
}

fn moved(blocks: &BTreeSet<(usize, usize)>, x: isize, y: isize) -> BTreeSet<(usize, usize)> {
    let at = |b: &(usize, usize)| (b.0.strict_add_signed(x), b.1.strict_add_signed(y));
    blocks.iter().map(at).collect()
}

/// Presses a key, and goes on to the frame that shows what it did.
fn press(s: &mut Show, key: u8) {
    s.press(key);
    s.frames(1);
}

fn number(s: &Show, name: &str) -> u32 {
    let text = s.text();
    let rest = text
        .split(name)
        .nth(1)
        .unwrap_or_else(|| panic!("no {name}"));
    rest.split_whitespace().next().unwrap().parse().unwrap()
}

fn started() -> Show {
    let mut s = Show::new("quarry.c");
    press(&mut s, b' ');
    s
}

/// A game that begins with what `setup` does.
fn prepared(setup: &str) -> Show {
    Show::image(&built(setup), EVENING, Disc::default())
}

fn built(setup: &str) -> Vec<u8> {
    let source = format!(
        "#define main game\n#include \"quarry.c\"\n#undef main
        static void row_but(unsigned char y, unsigned char x)
        {{ memset(pit + SPOT(y), 3, WIDE); if (x < WIDE) pit[SPOT(y) + x] = EMPTY; }}
        int main(void) {{ k_text(); read_bests(); new_game(); start(); {setup}
        draw_pit(); draw_stone(kind); draw_numbers(); if (play()) finish(); return 0; }}"
    );
    let w = Workshop::with_source(&source);
    w.root.copy("examples/bin/quarry.c", "bin/quarry.c");
    w.build("").image()
}

#[test]
fn it_opens_with_an_empty_pit() {
    let mut s = Show::new("quarry.c");
    for _ in 0..2 {
        for what in ["QUARRY", "SCORE 0", "LEVEL 1", "ROWS 0", "SPACE"] {
            assert!(shows(&s, what), "no {what}");
        }
        assert!(pit(&s).is_empty());
        s.frames(60);
    }
    for y in 2..23 {
        let line = row(&s, y).into_bytes();
        for x in [26, 27, 52, 53] {
            assert_ne!(line[x], b' ', "no wall in row {y}");
        }
    }
    assert!(!row(&s, 22)[26..54].contains(' '), "no floor");
}

#[test]
fn the_first_key_only_starts() {
    let mut a = Show::new("quarry.c");
    press(&mut a, LEFT);
    let b = started();
    assert_eq!(pit(&a), pit(&b));
    assert_eq!(pit(&a).len(), 4);
    assert!(pit(&a).iter().all(|&(x, y)| (4..8).contains(&x) && y < 2));
    assert_eq!(next(&a).len(), 4);
}

#[test]
fn the_next_stone_is_the_one_that_falls_next() {
    let mut s = started();
    for _ in 0..4 {
        let want = corner(&next(&s));
        let before = pit(&s).len();
        press(&mut s, b' ');
        let top: BTreeSet<_> = pit(&s).into_iter().filter(|b| b.1 < 2).collect();
        assert_eq!(corner(&top), want);
        assert_eq!(pit(&s).len(), before + 4);
    }
}

#[test]
fn keys_move_and_turn_a_stone() {
    let mut s = started();
    let start = pit(&s);
    press(&mut s, b'a');
    assert_eq!(pit(&s), moved(&start, -1, 0));
    press(&mut s, b'd');
    assert_eq!(pit(&s), start);
    press(&mut s, DOWN);
    let low = moved(&start, 0, 1);
    assert_eq!(pit(&s), low);
    press(&mut s, b'x');
    assert_eq!(pit(&s), low);
    for _ in 0..4 {
        press(&mut s, UP);
        assert_eq!(pit(&s).len(), 4);
    }
    assert_eq!(pit(&s), low);
    for _ in 0..12 {
        press(&mut s, LEFT);
    }
    let left = moved(&low, -(low.iter().map(|b| b.0).min().unwrap() as isize), 0);
    assert_eq!(pit(&s), left);
}

/// The frames until the blocks of the pit change, and the cycles.
fn until_it_falls(s: &mut Show) -> (u32, u64) {
    let (start, from) = (pit(s), s.cycles());
    for n in 1..100 {
        s.frames(1);
        if pit(s) != start {
            assert_eq!(pit(s), moved(&start, 0, 1));
            return (n, s.cycles() - from);
        }
    }
    panic!("it does not fall");
}

#[test]
fn a_stone_falls_by_itself() {
    let mut s = started();
    until_it_falls(&mut s);
    let (frames, cycles) = until_it_falls(&mut s);
    assert_eq!(frames, 30);
    assert!(cycles < 36 * JIFFIES, "{cycles}");
}

/// Drawing must not make the last level much slower than its 3 jiffies.
#[test]
fn the_last_level_is_fast() {
    let mut s = prepared("rows = 90; level = 10;");
    until_it_falls(&mut s);
    let (frames, cycles) = until_it_falls(&mut s);
    assert_eq!(frames, 3);
    assert!(cycles < 6 * JIFFIES, "{cycles}");
}

#[test]
fn a_dropped_stone_lands_and_gives_points() {
    let mut s = started();
    let start = pit(&s);
    let high = 1 + start.iter().map(|b| b.1).max().unwrap();
    press(&mut s, b' ');
    let fell = moved(&start, 0, 20 - high as isize);
    assert!(pit(&s).is_superset(&fell));
    assert_eq!(pit(&s).len(), 8);
    assert_eq!(number(&s, "SCORE"), 20 - high as u32);
}

/// On the floor it can still be moved, until its time ends or Down is pressed.
#[test]
fn a_stone_that_rests_can_move() {
    let mut s = started();
    while pit(&s).iter().all(|b| b.1 < 19) {
        press(&mut s, DOWN);
    }
    let rests = pit(&s);
    press(&mut s, b'a');
    assert_eq!(pit(&s), moved(&rests, -1, 0));
    press(&mut s, DOWN);
    assert_eq!(pit(&s).len(), 8, "it has not landed");
    assert_eq!(number(&s, "SCORE"), 0);
}

/// The long stone, upright at the right, fills two rows around one with two gaps.
const TWO_ROWS: &str = "row_but(16, 11); row_but(17, 11); row_but(18, 11); row_but(19, 11);
    pit[SPOT(17) + 2] = EMPTY; pit[SPOT(18) + 2] = EMPTY;
    kind = 1; turn = 1; spot = SPOT(0) + 9;";

#[test]
fn full_rows_are_marked_and_go() {
    let mut s = prepared(&format!("{TWO_ROWS} rows = 9;"));
    s.press(b' ');
    s.frame();
    let marked = row(&s, 18);
    assert!(marked[28..52].bytes().all(|b| b == marked.as_bytes()[28]));
    assert_eq!(number(&s, "ROWS"), 9, "they go at once");
    s.frames(3);
    assert_eq!(number(&s, "ROWS"), 11);
    assert_eq!(number(&s, "LEVEL"), 2);
    assert_eq!(number(&s, "SCORE"), 16 + 30);
    let low: BTreeSet<_> = pit(&s).into_iter().filter(|b| b.1 > 4).collect();
    let want = (0..12).filter(|&x| x != 2).flat_map(|x| [(x, 18), (x, 19)]);
    assert_eq!(low, want.collect());
}

#[test]
fn it_is_heard() {
    let voice = |s: &mut Show, n: u16| s.load(SND_CTL + n * VOICE_STRIDE as u16);
    let mut s = started();
    assert_eq!(voice(&mut s, 0), 0);
    press(&mut s, b' ');
    assert_eq!(voice(&mut s, 0), 0x81, "a landing is noise");

    let mut s = prepared(TWO_ROWS);
    s.press(b' ');
    s.frames(4);
    assert_eq!(voice(&mut s, 0), 0x41, "rows are a pulse");
    assert_eq!(voice(&mut s, 1), 0, "no new level");

    let mut s = prepared(&format!("{TWO_ROWS} rows = 9;"));
    s.press(b' ');
    s.frames(4);
    assert_eq!(voice(&mut s, 1), 0x11, "a level is a triangle");
}

#[test]
fn a_pause_hides_the_pit_and_brings_it_back() {
    let mut s = started();
    press(&mut s, b' ');
    let before = pit(&s);
    press(&mut s, b'p');
    assert!(shows(&s, "PAUSED"));
    s.frames(100);
    assert!(pit(&s).is_empty());
    press(&mut s, b' ');
    assert!(!shows(&s, "PAUSED"));
    assert_eq!(pit(&s), before);
}

/// Drops stones until one has no room.
fn lose(s: &mut Show) {
    for _ in 0..60 {
        if shows(s, "GAME OVER") {
            return;
        }
        press(s, b' ');
    }
    panic!("it goes on");
}

#[test]
fn a_full_pit_ends_the_game() {
    let mut s = started();
    lose(&mut s);
    assert_eq!(s.load(SND_CTL), 0x21, "the end is a saw");
    s.frames(40);
    press(&mut s, 0x1b); // no name
    press(&mut s, b'x');
    assert!(shows(&s, "GAME OVER"));
    press(&mut s, RETURN);
    assert!(!shows(&s, "GAME OVER"));
    assert!(pit(&s).is_empty());
    assert_eq!(number(&s, "SCORE"), 0);
    s.press(b'q');
    assert!(!s.frame(), "it goes on");
}

const BEST: &[u8] = b"/lib/quarry.best";

fn file(s: &Show) -> Option<Vec<u8>> {
    s.disc.borrow().saves.as_ref()?.get(BEST).cloned()
}

fn disc_with(data: Vec<u8>) -> Disc {
    Disc {
        saves: Some([(BEST.to_vec(), data)].into()),
        ..Disc::default()
    }
}

/// A pit whose next stone has no room. Built once, as many tests end it.
static ALMOST_FULL: LazyLock<Vec<u8>> = LazyLock::new(|| {
    built(
        "score = 240; level = 3; row_but(0, 0); row_but(1, 0); row_but(2, 0); row_but(3, 0);
        kind = 2; spot = SPOT(5) + 4;",
    )
});

/// A game that has ended, on this disc.
fn ended(disc: Disc) -> Show {
    let mut s = Show::image(&ALMOST_FULL, EVENING, disc);
    press(&mut s, b' ');
    s.frames(3);
    assert!(shows(&s, "GAME OVER"));
    s
}

fn types(s: &mut Show, keys: &[u8]) {
    for &key in keys {
        press(s, key);
    }
}

/// The file after a game with a name for its score.
fn file_of(name: &[u8], disc: Disc) -> Vec<u8> {
    let mut s = ended(disc);
    types(&mut s, name);
    press(&mut s, RETURN);
    file(&s).expect("no file")
}

#[test]
fn a_name_is_kept_for_the_next_time() {
    let mut s = ended(Disc::default());
    assert!(shows(&s, "YOUR NAME"));
    // Spaces that were meant for the game do not begin a name, Backspace takes
    // one character back, and the ninth is too many.
    types(&mut s, b"  adb\x08a qux");
    assert!(shows(&s, "ada qux"), "{}", row(&s, 23));
    types(&mut s, b"zy");
    press(&mut s, 0x7f);
    press(&mut s, RETURN);
    let want = row(&s, 10);
    assert!(want.contains("1 ada qux "), "{want}");
    assert_eq!(number(&s, "ada qux"), number(&s, "SCORE"));
    assert!(!shows(&s, "NOT SAVED"));

    let kept = file(&s).expect("no file");
    let mut s = Show::image(&image(&bin("quarry.c")), EVENING, disc_with(kept));
    assert_eq!(row(&s, 10)[..26], want[..26]);
    s.press(0x1b);
    assert!(!s.frame());
}

#[test]
fn a_score_without_a_name_is_nobodys() {
    let mut s = ended(Disc::default());
    press(&mut s, RETURN);
    assert!(row(&s, 10).contains("1 nobody "), "{}", row(&s, 10));
}

#[test]
fn escape_leaves_a_score_out() {
    let mut s = ended(Disc::default());
    types(&mut s, b"ada\x1b");
    assert!(!shows(&s, "YOUR NAME"));
    assert!(shows(&s, "RETURN"));
    assert_eq!(file(&s), None);
    assert!(!shows(&s, "1 ada"));
}

#[test]
fn a_low_score_has_no_name() {
    let mut disc = Disc::default();
    for _ in 0..8 {
        disc = disc_with(file_of(b"ada", disc));
    }
    let full = disc.saves.as_ref().unwrap()[BEST].clone();
    // The same score again comes behind all eight.
    let s = ended(disc);
    assert!(!shows(&s, "YOUR NAME"));
    assert_eq!(file(&s), Some(full));
    assert!(row(&s, 17).contains("8 ada"));
}

#[test]
fn a_damaged_file_is_an_empty_list() {
    let good = file_of(b"ada", Disc::default());
    let mut many = good.clone();
    many[4] = 9;
    for damaged in [vec![], vec![7; 500], good[..good.len() - 1].to_vec(), many] {
        let s = Show::image(&image(&bin("quarry.c")), EVENING, disc_with(damaged));
        assert!(shows(&s, "QUARRY"));
        assert_eq!(row(&s, 10)[..26].trim(), "");
    }
}

#[test]
fn a_list_that_cannot_be_written_is_shown() {
    let disc = Disc {
        saves: None,
        ..Disc::default()
    };
    let mut s = ended(disc);
    types(&mut s, b"ada\r");
    assert!(shows(&s, "NOT SAVED"));
    assert!(shows(&s, "1 ada"));
    s.press(RETURN);
    assert!(!s.frame(), "Return does not go on"); // to main, which ends here
}
