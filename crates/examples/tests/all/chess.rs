//! chess: what a person sees of a game. Its rules and its opponent have tests in C,
//! in examples/test/chess_test.c.

use six_examples::*;

/// The colors of chess.c.
const LIGHT: u8 = 16;
const EDGE: u8 = 24;
const WHITE: [u8; 2] = [25, 26];
const BLACK: [u8; 2] = [27, 28];

/// The pixels of a square of the board as the person sees it, from the top left.
fn square(s: &Show, column: usize, row: usize) -> Vec<u8> {
    let page = s.page();
    (0..24 * 24)
        .map(|i| page[(row * 24 + i / 24) * 320 + column * 24 + i % 24])
        .collect()
}

/// The shape of a piece without its colors, and whether it is white.
fn piece(pixels: &[u8]) -> Option<(Vec<u8>, bool)> {
    let white = pixels.iter().any(|p| WHITE.contains(p));
    let body = if white { WHITE } else { BLACK };
    let shape: Vec<u8> = pixels
        .iter()
        .map(|&p| match p {
            EDGE => 1,
            p if p == body[0] => 2,
            p if p == body[1] => 3,
            _ => 0,
        })
        .collect();
    shape.contains(&2).then_some((shape, white))
}

fn level(s: &Show, slot: u8) -> i32 {
    s.level(slot) as i32
}

#[test]
fn the_board_stands_as_it_begins() {
    let mut s = Show::new("chess.c");
    s.frames(2);
    let at = |c, r| piece(&square(&s, c, r));
    let mut kinds = Vec::new();
    for c in 0..8 {
        let (white, black) = (at(c, 7).unwrap(), at(c, 0).unwrap());
        assert_eq!(white.0, black.0, "column {c}");
        assert!(white.1 && !black.1);
        assert_eq!(at(c, 6), Some((at(0, 6).unwrap().0, true)));
        assert_eq!(at(c, 1), Some((at(0, 6).unwrap().0, false)));
        for r in 2..6 {
            assert_eq!(at(c, r), None, "column {c} row {r}");
        }
        assert_eq!(white == at(7 - c, 7).unwrap(), c != 3 && c != 4);
        if c < 5 {
            kinds.push(white.0);
        }
    }
    kinds.push(at(0, 6).unwrap().0);
    kinds.sort();
    kinds.dedup();
    assert_eq!(kinds.len(), 6);
    assert_eq!(square(&s, 0, 7)[0], LIGHT + 1, "a1 is dark");
    assert_eq!(square(&s, 7, 7)[0], LIGHT, "h1 is light");
}

#[test]
fn sides_differ_from_the_squares_also_in_gray() {
    let mut s = Show::new("chess.c");
    s.frames(2);
    for ground in LIGHT..LIGHT + 8 {
        for body in [WHITE[0], BLACK[0]] {
            let apart = (level(&s, ground) - level(&s, body)).abs();
            assert!(apart > 80, "slots {ground} and {body}: {apart}");
        }
    }
}

/// The keys that the kernal makes of the arrows.
const LEFT: u8 = 0x08;
const DOWN: u8 = 0x0e;
const UP: u8 = 0x10;
const RIGHT: u8 = 0x15;
const RETURN: u8 = 0x0d;
/// The ways to mark a square.
const PLAIN: u8 = 0;
const MOVED: u8 = 2;
const TARGET: u8 = 4;
const CHOSEN: u8 = 6;
const FRAME: u8 = 34;

/// A program that begins as chess does, but with the pieces that `setup` puts on an
/// empty board, white to move, and no chance in it.
fn prepared(hires: bool, setup: &str) -> Show {
    let source = format!(
        "#define main game\n#include \"chess.c\"\n#undef main
        #define AT(c, r) SQUARE((c) - 'a', (r) - 1)
        int main(void) {{ hires = {}; open_page(); chance = 0; clear_board(); rights = 0;
        {setup} begin(); play(); return 0; }}",
        u8::from(hires)
    );
    let w = Workshop::with_source(&source);
    w.root.copy("examples/bin/chess.c", "bin/chess.c");
    let mut s = Show::image(&w.build("").image(), EVENING, Disc::default());
    s.ready();
    s.frames(3);
    s
}

fn text_board(args: &str) -> Show {
    let mut s = Show::with_args(&image(&bin("chess.c")), EVENING, Disc::default(), args);
    s.ready();
    s.frames(3);
    s
}

fn hires_board() -> Show {
    text_board("")
}

fn row(s: &Show, y: usize) -> String {
    s.text()[y * 80..(y + 1) * 80].to_string()
}

/// Presses a key and goes on to the page that shows what it did.
fn press(s: &mut Show, key: u8) {
    s.press(key);
    s.frames(3);
}

fn enter(s: &mut Show, line: &str) {
    for key in line.bytes() {
        press(s, key);
    }
    press(s, RETURN);
}

/// Has the machine move now, and waits for it.
fn hurry(s: &mut Show) {
    press(s, b' ');
    s.frames(5);
}

/// The last lines of the state of the game.
fn state(s: &Show) -> (String, String) {
    let part = |y| row(s, y)[42..57].trim().to_string();
    (part(7), part(8))
}

/// How a square of the hires board is marked. h1 is light.
fn mark(s: &Show, square_name: &str) -> u8 {
    let name = square_name.as_bytes();
    let (c, r) = (usize::from(name[0] - b'a'), usize::from(b'8' - name[1]));
    let pixels = square(s, c, r);
    let ground = pixels[2 * 24 + 2]; // the cursor's frame is outside of it
    (ground - LIGHT) & !1
}

fn cursor(s: &Show) -> Vec<(usize, usize)> {
    let all = (0..8).flat_map(|r| (0..8).map(move |c| (c, r)));
    all.filter(|&(c, r)| square(s, c, r)[0] == FRAME).collect()
}

fn occupied(s: &Show, name: &str) -> Option<bool> {
    let name = name.as_bytes();
    let (c, r) = (usize::from(name[0] - b'a'), usize::from(b'8' - name[1]));
    piece(&square(s, c, r)).map(|(_, white)| white)
}

#[test]
fn mate_ends_the_game_and_can_be_taken_back() {
    let setup = "put(AT('g', 8), KING | SIDE); put(AT('f', 7), PAWN | SIDE);
        put(AT('g', 7), PAWN | SIDE); put(AT('h', 7), PAWN | SIDE);
        put(AT('g', 1), KING); put(AT('a', 1), ROOK);";
    let mut s = prepared(false, setup);
    enter(&mut s, "a1a8");
    assert_eq!(state(&s), ("CHECKMATE".into(), "WHITE WINS".into()));
    assert!(row(&s, 10).contains("1. a1a8"));
    enter(&mut s, "a8a1");
    assert_eq!(state(&s).0, "CHECKMATE", "it goes on");
    enter(&mut s, "u");
    assert_eq!(state(&s), (String::new(), "YOUR MOVE".into()));
    enter(&mut s, "a1b1");
    assert_eq!(state(&s).1, "THINKING");
}

#[test]
fn stalemate_is_a_draw() {
    let setup = "put(AT('h', 8), KING | SIDE); put(AT('a', 1), KING); put(AT('f', 1), QUEEN);";
    let mut s = prepared(false, setup);
    enter(&mut s, "f1f7");
    assert_eq!(state(&s), ("DRAW".into(), "STALEMATE".into()));
}

#[test]
fn two_kings_are_too_few() {
    let setup =
        "put(AT('h', 8), KING | SIDE); put(AT('a', 1), KING); put(AT('a', 2), QUEEN | SIDE);";
    let mut s = prepared(false, setup);
    assert_eq!(state(&s).0, "CHECK");
    enter(&mut s, "a1a2");
    assert_eq!(state(&s), ("DRAW".into(), "TOO FEW PIECES".into()));
}

#[test]
fn a_pawn_becomes_what_is_typed() {
    let setup = "put(AT('h', 6), KING | SIDE); put(AT('a', 1), KING); put(AT('e', 7), PAWN);
        put(AT('a', 7), PAWN | SIDE);";
    let mut s = prepared(false, setup);
    enter(&mut s, "e7e8k");
    assert!(row(&s, 23).contains("No: e7e8k"));
    enter(&mut s, "e7e8n");
    assert_eq!(row(&s, 2)[4 + 17..].chars().next(), Some('N'));
}

#[test]
fn text_marks_the_last_move() {
    let mut s = text_board("-t");
    let color = |s: &Show, c: usize, r: usize| {
        s.m.cpu.bus.text()[0x0b80 + (2 + 2 * r) * 80 + 4 + 4 * c] & 15
    };
    let (light, dark) = (color(&s, 0, 0), color(&s, 1, 0));
    assert_ne!(light, dark);
    assert_eq!(color(&s, 0, 7), dark, "a1");
    enter(&mut s, "e2e4");
    assert_eq!(color(&s, 4, 6), color(&s, 4, 4));
    assert!(![light, dark].contains(&color(&s, 4, 4)));
    hurry(&mut s);
    assert_eq!(color(&s, 4, 6), light);
    let list = row(&s, 10)[42..57].to_string();
    assert!(list.starts_with("1. e2e4 "), "{list}");
    assert_eq!(list.trim().len(), 12, "{list}");
}

#[test]
fn it_answers_in_time() {
    let mut s = text_board("-t");
    enter(&mut s, "l3");
    enter(&mut s, "e2e4");
    let from = s.cycles();
    while state(&s).1 == "THINKING" {
        s.frames(1);
    }
    let took = s.cycles() - from;
    assert!(took <= 16 * HZ, "{} s", took / HZ);
    assert!(took > HZ, "{took} cycles");
    assert!(row(&s, 5).contains("BLACK   0:0") || row(&s, 5).contains("BLACK   0:1"));
}

#[test]
fn space_has_it_move_now_and_q_quits() {
    let mut s = text_board("-t");
    enter(&mut s, "l6");
    enter(&mut s, "e2e4");
    let from = s.cycles();
    while s.cycles() - from < 10 * HZ {
        s.press(b'x'); // no key for it
        s.frames(1);
    }
    assert_eq!(state(&s).1, "THINKING");
    assert!(row(&s, 5).contains(">BLACK   0:"), "{}", row(&s, 5));
    assert!(!row(&s, 5).contains("0:00"));
    let pressed = s.cycles();
    s.press(b' ');
    while state(&s).1 == "THINKING" {
        s.frames(1);
    }
    assert!(s.cycles() - pressed <= HZ / 2);
    enter(&mut s, "d2d4");
    s.frames(20);
    let pressed = s.cycles();
    s.press(b'q');
    s.finish();
    assert!(s.cycles() - pressed <= HZ / 2);
}

#[test]
fn the_keys_choose_squares() {
    let mut s = hires_board();
    assert_eq!(cursor(&s), [(4, 6)]);
    press(&mut s, RETURN);
    let marks = ["e2", "e3", "e4", "e5", "d3"].map(|n| mark(&s, n));
    assert_eq!(marks, [CHOSEN, TARGET, TARGET, PLAIN, PLAIN]);
    press(&mut s, UP);
    press(&mut s, UP);
    assert_eq!(cursor(&s), [(4, 4)]);
    press(&mut s, RETURN);
    assert_eq!((occupied(&s, "e2"), occupied(&s, "e4")), (None, Some(true)));
    let marks = ["e2", "e3", "e4"].map(|n| mark(&s, n));
    assert_eq!(marks, [MOVED, PLAIN, MOVED]);
    hurry(&mut s);
    assert_eq!(mark(&s, "e4"), PLAIN);
}

#[test]
fn a_choice_can_be_dropped_or_changed() {
    let mut s = hires_board();
    press(&mut s, RETURN);
    for _ in 0..4 {
        press(&mut s, UP);
    }
    press(&mut s, RETURN); // e6
    assert_eq!(mark(&s, "e2"), PLAIN);
    assert_eq!(occupied(&s, "e2"), Some(true));
    press(&mut s, RETURN); // an empty square chooses nothing
    assert_eq!(mark(&s, "e6"), PLAIN);
    press(&mut s, UP);
    press(&mut s, RETURN); // neither does a black piece
    assert_eq!(mark(&s, "e7"), PLAIN);
    // over the edge to e1, and to d1
    for key in [UP, UP, LEFT, RETURN] {
        press(&mut s, key);
    }
    assert_eq!(mark(&s, "d1"), CHOSEN);
    for key in [RIGHT, RIGHT, RIGHT, RETURN] {
        press(&mut s, key);
    }
    assert_eq!(
        ["d1", "g1", "f3"].map(|n| mark(&s, n)),
        [PLAIN, CHOSEN, TARGET]
    );
    press(&mut s, 0x1b);
    assert_eq!(mark(&s, "g1"), PLAIN);
}

/// Clicks with the left button on a pixel of the bitmap.
fn click(s: &mut Show, x: f64, y: f64) {
    let pad = s.m.cpu.bus.pad();
    pad.point(Some((x / 320.0, y / 200.0)));
    pad.press_button(1);
    s.frames(3);
    s.m.cpu.bus.pad().release_button(1);
    s.frames(3);
}

#[test]
fn the_mouse_chooses_squares() {
    let mut s = hires_board();
    click(&mut s, 4.5 * 24.0, 6.5 * 24.0);
    assert_eq!(mark(&s, "e2"), CHOSEN);
    click(&mut s, 250.0, 100.0); // beside the board
    assert_eq!(mark(&s, "e2"), CHOSEN);
    click(&mut s, 4.5 * 24.0, 4.5 * 24.0);
    assert_eq!(occupied(&s, "e4"), Some(true));
}

#[test]
fn black_sees_the_board_from_its_side() {
    let mut s = hires_board();
    let before = square(&s, 7, 7);
    press(&mut s, b's');
    assert_eq!(square(&s, 0, 0), before, "h1 is at the top left");
    let queen = piece(&square(&s, 4, 7)).unwrap();
    assert!(!queen.1);
    assert_eq!(cursor(&s), [(3, 1)]);
    hurry(&mut s);
    let white = (0..16).filter(|i| piece(&square(&s, i % 8, i / 8)).is_some());
    assert_eq!(white.count(), 15, "white has made its first move");
}

#[test]
fn a_move_draws_only_its_squares() {
    let mut s = hires_board();
    for key in [RETURN, UP, UP] {
        press(&mut s, key);
    }
    // A spot on each square, which goes away when it is drawn.
    let page = s.m.cpu.bus.bank_mut(2).unwrap();
    for i in 0..64 {
        page[(i / 8 * 24 + 12) * 320 + i % 8 * 24 + 23] = 99;
    }
    press(&mut s, RETURN);
    let drawn: Vec<_> = (0..64)
        .filter(|i| square(&s, i % 8, i / 8)[12 * 24 + 23] != 99)
        .collect();
    assert_eq!(drawn, [36, 44, 52], "e4, e3 and e2");
}

#[test]
fn a_promotion_asks_for_the_piece() {
    let setup = "put(AT('h', 6), KING | SIDE); put(AT('a', 1), KING); put(AT('e', 7), PAWN);
        put(AT('a', 7), PAWN | SIDE); cursor = AT('e', 7);";
    let mut s = prepared(true, setup);
    let line = |s: &Show| s.page()[184 * 320..192 * 320].to_vec();
    let empty = line(&s);
    for key in [RETURN, UP, RETURN] {
        press(&mut s, key);
    }
    assert_ne!(line(&s), empty, "no question");
    press(&mut s, b'x');
    assert_eq!(line(&s), empty);
    assert_eq!((occupied(&s, "e7"), mark(&s, "e7")), (Some(true), PLAIN));
    for key in [DOWN, RETURN, UP, RETURN, b'r'] {
        press(&mut s, key);
    }
    let rook = piece(&square(&s, 4, 0)).unwrap();
    let start = hires_board();
    assert_eq!(rook, piece(&square(&start, 0, 7)).unwrap());
}

#[test]
fn quitting_leaves_the_text_page_as_it_was() {
    let mut s = hires_board();
    let fresh = six_computer::Computer::new();
    let colors = |bank: &[u8]| bank[0x1300..0x1340].to_vec();
    s.press(b'q');
    s.finish();
    assert_eq!(s.memory(0x28), 0, "VIDMOD");
    assert_eq!(
        colors(&s.m.cpu.bus.text()[..]),
        colors(&fresh.cpu.bus.text()[..])
    );
    assert!(s.text().trim().is_empty());
    s.left_the_shell_alone();
}

/// Counts that would take the suite in C too long, from
/// https://www.chessprogramming.org/Perft_Results.
#[test]
fn moves_are_counted_right_to_depth_three() {
    // The squares from a8 on, the rights to castle, and the count.
    let positions = [
        (
            "r...k..r/p.ppqpb./bn..pnp./...PN.../.p..P.../..N..Q.p/PPPBBPPP/R...K..R",
            15,
            97_862,
        ),
        (
            "rnbq.k.r/pp.Pbppp/..p...../......../..B...../......../PPP.NnPP/RNBQK..R",
            3,
            62_379,
        ),
        (
            "r....rk./.pp.qppp/p.np.n../..b.p.B./..B.P.b./P.NP.N../.PP.QPPP/R....RK.",
            0,
            89_890,
        ),
    ];
    std::thread::scope(|scope| {
        for (board, rights, want) in positions {
            let board = board.replace('/', "");
            assert_eq!(board.len(), 64);
            let source = format!(
                "#include <stdio.h>\n#include <string.h>\n#include <six.h>
                #include \"../lib/chess/game.h\"
                static void watch(void) {{ }}
                static unsigned long count_all(unsigned char depth, unsigned char* at) {{
                  unsigned char* end = generate(at, 0); unsigned long n = 0;
                  for (; at != end; at += 4) {{ make(at); if (depth > 1) k_frame();
                    if (legal()) {{ if (depth > 1) n += count_all(depth - 1, end); else ++n; }}
                    undo(); }}
                  return n; }}
                int main(void) {{ unsigned char i; const char* s = \"{board}\";
                  static const char kinds[] = \".PNBRQK..pnbrqk\";
                  set_up(); clear_board(); rights = {rights};
                  for (i = 0; i < 64; ++i) if (s[i] != '.')
                    put(SQUARE(i & 7, 7 - (i >> 3)), strchr(kinds, s[i]) - kinds);
                  begin(); k_text(); k_cls(); printf(\"%lu.\", count_all(3, moves)); return 0; }}"
            );
            scope.spawn(move || {
                let image = Workshop::with_source(&source).build("").image();
                let mut s = Show::image(&image, EVENING, Disc::default());
                s.finish();
                assert!(s.text().starts_with(&format!("{want}.")), "{}", row(&s, 0));
            });
        }
    });
}

/// Lets the machine answer. The result is whether the game goes on.
fn answered(s: &mut Show, thinks: impl Fn(&Show) -> bool, over: impl Fn(&Show) -> bool) -> bool {
    s.frames(5);
    while thinks(s) {
        s.frames(5);
    }
    s.frames(3);
    !over(s)
}

#[test]
fn a_whole_game_in_text() {
    let mut s = text_board("-t");
    enter(&mut s, "l1");
    // Likely moves first, then all.
    let near = (-2..=1).flat_map(|y| (-2..=2).map(move |x| (x, y)));
    let steps: Vec<(i32, i32)> = near
        .chain((-7..8).flat_map(|y| (-7..8).map(move |x| (x, y))))
        .collect();
    for turn in 0..200usize {
        let board: Vec<Vec<u8>> = (0..8)
            .map(|r| {
                (0..8)
                    .map(|c| row(&s, 2 + 2 * r).as_bytes()[5 + 4 * c])
                    .collect()
            })
            .collect();
        let list = |s: &Show| {
            (10..17)
                .map(|y| row(s, y)[42..57].to_string())
                .collect::<String>()
        };
        let before = list(&s);
        let mut tries =
            (0..64 * steps.len()).map(|i| (i / 64) + (i * 37 + turn * 11) % 64 * steps.len());
        loop {
            let i = tries
                .next()
                .expect("no move is legal, but the game goes on");
            let (at, (x, y)) = (i / steps.len(), steps[i % steps.len()]);
            let (c, r) = (at % 8, at / 8);
            let (to_c, to_r) = (c as i32 + x, r as i32 + y);
            if !board[r][c].is_ascii_uppercase()
                || !(0..8).contains(&to_c)
                || !(0..8).contains(&to_r)
            {
                continue;
            }
            let name = |c: usize, r: usize| format!("{}{}", char::from(b'a' + c as u8), 8 - r);
            enter(&mut s, &(name(c, r) + &name(to_c as usize, to_r as usize)));
            if list(&s) != before {
                break;
            }
        }
        if !answered(
            &mut s,
            |s| state(s).1 == "THINKING",
            |s| state(s).1 != "YOUR MOVE",
        ) {
            let end = state(&s);
            assert!(end.0 == "CHECKMATE" || end.0 == "DRAW", "{end:?}");
            println!("text: {end:?} after {} moves", turn + 1);
            return;
        }
    }
    panic!("the game does not end");
}

#[test]
fn a_whole_game_in_hires() {
    let mut s = hires_board();
    press(&mut s, b'l');
    press(&mut s, b'1');
    let line = |s: &Show, n: usize| {
        s.page()[n * 8 * 320..(n + 1) * 8 * 320]
            .chunks(320)
            .flat_map(|r| r[200..].to_vec())
            .collect::<Vec<_>>()
    };
    let yours = line(&s, 8);
    let center = |i: usize| ((i % 8) as f64 * 24.0 + 12.0, (i / 8) as f64 * 24.0 + 12.0);
    let ground = |s: &Show, i: usize| (square(s, i % 8, i / 8)[2 * 24 + 2] - LIGHT) & !1;
    for turn in 0..200usize {
        let mut played = false;
        for from in (0..64).map(|i| (i * 13 + turn * 29) % 64) {
            if !piece(&square(&s, from % 8, from / 8)).is_some_and(|(_, white)| white) {
                continue;
            }
            let (x, y) = center(from);
            click(&mut s, x, y);
            let targets: Vec<_> = (0..64).filter(|&i| ground(&s, i) == TARGET).collect();
            if let Some(&to) = targets.get(turn % targets.len().max(1)) {
                let (x, y) = center(to);
                click(&mut s, x, y);
                let paper = s.page()[63999];
                if line(&s, 23).iter().any(|&p| p != paper) {
                    press(&mut s, b'q'); // it asks for the piece
                }
                played = true;
                break;
            }
        }
        assert!(played, "no move is legal, but the game goes on");
        let thinking = |s: &Show| {
            line(s, 5).contains(&30) && line(s, 8) != yours && line(s, 7).iter().all(|&p| p != 33)
        };
        if !answered(&mut s, thinking, |s| line(s, 8) != yours) {
            println!("hires: over after {} moves", turn + 1);
            return;
        }
    }
    panic!("the game does not end");
}
