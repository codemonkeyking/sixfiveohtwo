//! realms: what a person sees of the game, its saved games, and how the machine
//! plays. Its map, its rules and its minds have tests in C, in
//! examples/test/realms_*_test.c.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::LazyLock;

use six_examples::*;

const LEFT: u8 = 0x08;
const DOWN: u8 = 0x0e;
const UP: u8 = 0x10;
const RIGHT: u8 = 0x15;
const RETURN: u8 = 0x0d;
const ESC: u8 = 0x1b;

/// The color of the cursor.
const HERE: u8 = 0x0f;
const GAME: &[u8] = b"/lib/realms/game";

/// Worlds for the tests, by number: plains with the town of the person, who leads
/// humans, at 30, 20, and those of elves, dwarves and orcs in the corners.
const WORLDS: &str = r#"
#define main game
#include "realms.c"
#undef main
#pragma paged
#define AT(x, y) ((y) * WIDE + (x))
static struct sector one;
static void place(unsigned spot, unsigned char c, unsigned people)
{
    ground[spot] = c;
    one.people = people;
    one.soil = 7;
    one.ore = TERRAIN(c) >= HILLS ? 5 : 0;
    put_sector(spot, &one);
}
static void army(unsigned char i, unsigned spot, unsigned men)
{
    armies[i].spot = spot;
    armies[i].men = men;
    armies[i].moves = MOVES;
}
static void world(int n)
{
    static const unsigned towns[4] = { AT(30, 20), AT(5, 5), AT(58, 5), AT(5, 34) };
    unsigned at;
    unsigned char i, x;

    seed = 1234;
    memset(ground, PLAIN, SPOTS);
    for (at = 0; at < SPOTS; ++at) {
        x = at & 63;
        if (x == 0 || x == 63 || at < WIDE || at >= SPOTS - WIDE) {
            ground[at] = WATER;
        }
        place(at, n == 2 && ground[at] == PLAIN ? PLAIN | FARM | (1 + (at >> 4 & 3)) << 3 : ground[at], n == 2 ? 500 : 20);
    }
    mm_fill(STORE, KNOWN, SPOTS, UNSEEN);
    for (i = 0; i < REALMS; ++i) {
        homes[i] = towns[i];
        realms[i].kind = i;
        realms[i].alive = 1;
        realms[i].food = 1000;
        realms[i].gold = 1000;
        place(towns[i], PLAIN | TOWN | (i + 1) << 3, 400);
    }
    season = 1;
    place(AT(31, 20), HILLS | 1 << 3, 100);
    place(AT(29, 20), FOREST, 20);
    place(AT(30, 21), PLAIN | FARM | 1 << 3, 100);
    switch (n) {
    case 1:
        army(0, AT(30, 20), 200);
        army(3, AT(32, 18), 50);
        army(16, AT(34, 20), 60);
        break;
    case 2:
        for (i = 0; i < REALMS * ARMIES; ++i) {
            army(i, AT(2 + (i & 15) * 3 + (i >> 4), 3 + (i & 7) * 4 + (i >> 5)), 300);
        }
        break;
    case 3:                             /* one more town, and the world is ours */
        army(0, AT(6, 5), 900);
        place(AT(6, 5), PLAIN | 1 << 3, 20);
        realms[2].alive = 0;
        realms[3].alive = 0;
        break;
    case 4:                             /* the last town falls */
        army(16, AT(30, 19), 900);
        break;
    case 7:                             /* nothing to eat, and no pay */
        army(0, AT(30, 20), 4000);
        realms[0].food = 0;
        realms[0].gold = 0;
        break;
    case 5:
        season = SEASONS;
        break;
    case 6:                             /* a farm, a mine and a town stand still */
        place(AT(31, 20), HILLS | MINE | 1 << 3, 100);
        for (i = 1; i < REALMS; ++i) {
            realms[i].alive = i == 1;
        }
        realms[1].food = 0;
        realms[1].gold = 0;
        break;
    }
    take_stock();
    look_around();
    here = homes[0];
    top = 9;
    view = 0;
}
#pragma resident
int main(int argc, char* argv[])
{
    k_text();
    k_setcol(C_TEXT);
    k_cls();
    world(atoi(argv[1]));
    hand = NONE;
    spy(NOWHERE);
    draw_page();
    play();
    return 0;
}
"#;

fn world(n: u8) -> Show {
    static IMAGE: LazyLock<Vec<u8>> = LazyLock::new(|| {
        let w = Workshop::with_source(WORLDS);
        w.root.copy("examples/bin/realms.c", "bin/realms.c");
        w.build("").image()
    });
    let mut s = Show::with_args(&IMAGE, EVENING, Disc::default(), &n.to_string());
    s.frames(1);
    s
}

/// The program as the shell starts it.
fn started(disc: Disc) -> Show {
    let mut s = Show::image(&image(&bin("realms.c")), EVENING, disc);
    s.frames(1);
    s
}

fn row(s: &Show, y: usize) -> String {
    let line: String = s.text().chars().skip(80 * y).take(80).collect();
    line.trim_end().to_owned()
}

/// A line of the panel.
fn panel(s: &Show, y: usize) -> String {
    let line: String = s.text().chars().skip(80 * y + 65).take(15).collect();
    line.trim_end().to_owned()
}

fn cell(s: &Show, x: usize, y: usize) -> char {
    s.text().chars().nth(80 * y + x).unwrap()
}

fn ink(s: &Show, x: usize, y: usize) -> u8 {
    s.m.cpu.bus.text()[0x0b80 + 80 * y + x]
}

/// Where the cursor is, on the page.
fn cursor(s: &Show) -> Vec<(usize, usize)> {
    (0..22 * 80)
        .map(|n| (n % 80, n / 80))
        .filter(|&(x, y)| ink(s, x, y) == HERE)
        .collect()
}

fn keys(s: &mut Show, keys: &[u8]) {
    for &key in keys {
        s.press(key);
        s.frames(2);
    }
}

/// Presses keys until the game wants orders again.
fn end_season(s: &mut Show) -> Vec<String> {
    let mut news = Vec::new();
    keys(s, b"E");
    news.push(row(s, 22));
    while row(s, 23).starts_with("Any key:") {
        keys(s, b" ");
        news.push(row(s, 22));
    }
    news
}

/// What a program prints that has the rules and minds.
fn played(body: &str) -> String {
    let source = format!(
        "#include <stdio.h>\n#include <string.h>\n#include <six.h>\n\
         #include \"../lib/realms/land.h\"\n#include \"../lib/realms/rules.h\"\n\
         #include \"../lib/realms/minds.h\"\nint main(void)\n{{\n{body}\nreturn 0;\n}}\n"
    );
    let w = Workshop::with_source(&source);
    w.build("").enter("./prog")
}

/// Left to the machine alone, realms grow and fight.
#[test]
fn realms_of_the_machine_grow_and_fight() {
    let out = played(
        "unsigned char n; unsigned battles = 0;
        seed = 1286;
        new_game(1);
        while (season <= 40) {
            begin_end();
            for (n = 0; n < REALMS; ++n) { think(n + season & 3); }
            fight_all();
            for (n = 0; n < noted; ++n) { battles += notes[n].kind <= N_LOST; }
            end_season();
        }
        for (n = 0; n < REALMS; ++n) { printf(\"%d %u,\", realms[n].alive, realms[n].sectors); }
        printf(\"%u;\\n\", battles);",
    );
    let line = out.lines().find(|line| line.ends_with(';')).unwrap();
    let parts: Vec<&str> = line.trim_end_matches(';').split(',').collect();
    let mut alive = 0;
    for realm in &parts[..4] {
        let (is, sectors) = realm.split_once(' ').unwrap();
        if is == "1" {
            alive += 1;
            assert!(sectors.parse::<u32>().unwrap() > 5, "{line}");
        }
    }
    assert!(alive > 1, "{line}");
    assert!(parts[4].parse::<u32>().unwrap() > 0, "{line}");
}

#[test]
fn a_new_game_begins_at_the_town() {
    let mut s = started(Disc::default());
    assert!(row(&s, 12).contains("dwarves"));
    assert!((0..24).all(|y| row(&s, y).len() < 80));
    keys(&mut s, b"d");
    assert_eq!(panel(&s, 0), "SEASON 1");
    assert_eq!(panel(&s, 1), "of the dwarves");
    assert_eq!(
        (panel(&s, 11), panel(&s, 12)),
        ("yours".into(), "town".into())
    );
    let at = cursor(&s);
    assert_eq!(at.len(), 1);
    assert_eq!(cell(&s, at[0].0, at[0].1), 'D');
    // Little is known of the world.
    let known = (0..22 * 80).filter(|n| n % 80 < 64 && cell(&s, n % 80, n / 80) != ' ');
    assert!((20..60).contains(&known.count()));
}

#[test]
fn two_games_have_two_maps() {
    let page = |frames| {
        let mut s = started(Disc::default());
        s.frames(frames);
        keys(&mut s, b"h");
        s.text()
    };
    assert_ne!(page(1), page(2));
}

#[test]
fn the_cursor_moves_and_stops() {
    let mut s = world(1);
    assert_eq!(cursor(&s), [(30, 11)]);
    keys(&mut s, b"hj");
    assert_eq!(cursor(&s), [(29, 12)]);
    keys(&mut s, &[UP, UP, RIGHT, DOWN, LEFT]);
    assert_eq!(cursor(&s), [(29, 11)]);
    keys(&mut s, b"lk");
    assert_eq!(cursor(&s), [(30, 10)]);
    keys(&mut s, b"HHHHH");
    assert_eq!(cursor(&s), [(0, 10)]);
    keys(&mut s, b"h");
    assert_eq!(cursor(&s), [(0, 10)]);
    keys(&mut s, b"LLLLLLLLL");
    assert_eq!(cursor(&s), [(63, 10)]);
}

#[test]
fn the_map_scrolls_with_the_cursor() {
    let mut s = world(1);
    let town = |s: &Show| (0..22).find(|&y| cell(s, 31, y) == 'n');
    assert_eq!(town(&s), Some(11));
    keys(&mut s, b"jjjjjjjjjj");
    assert_eq!(cursor(&s), [(30, 21)]);
    assert_eq!(town(&s), Some(11));
    keys(&mut s, b"j");
    assert_eq!(cursor(&s), [(30, 21)]);
    assert_eq!(town(&s), Some(10));
    keys(&mut s, b"JJJ");
    assert_eq!(cursor(&s), [(30, 21)]);
    assert_eq!(town(&s), Some(2)); // the last row of the map is 39
    keys(&mut s, b"KKKKKK");
    assert_eq!(cursor(&s), [(30, 0)]);
    assert_eq!(town(&s), Some(20));
    // What came by scrolling is what a page that is drawn anew has.
    let scrolled = s.text();
    keys(&mut s, b"? ");
    assert_eq!(s.text(), scrolled);
}

#[test]
fn a_cursor_key_is_answered_at_once() {
    let mut slowest = 0;
    for n in [1, 2] {
        let mut s = world(n);
        keys(&mut s, b"jjjjjjjjjj");
        // Within the page, by a row and by eight, down and up, on known land and not.
        for key in *b"hjjlkJJKKKKKKjkkJLjjjjkHHH" {
            let from = s.cycles();
            s.press(key);
            s.frames(1);
            let took = s.cycles() - from;
            println!("{n} {} {took}", char::from(key));
            slowest = slowest.max(took);
        }
    }
    assert!(slowest < HZ / 10, "{slowest}");
}

#[test]
fn the_panel_tells_of_the_sector() {
    let mut s = world(1);
    let lines = |s: &Show| (10..20).map(|y| panel(s, y)).collect::<Vec<_>>();
    assert_eq!(
        lines(&s),
        [
            "plain",
            "yours",
            "town",
            "people 400",
            "soil 7",
            "ore 0",
            "",
            "your army",
            "200 men",
            "6 moves"
        ]
    );
    keys(&mut s, b"l");
    assert_eq!(
        lines(&s)[..6],
        ["hills", "yours", "wild", "people 100", "soil 7", "ore 5"]
    );
    keys(&mut s, b"lll");
    assert_eq!(lines(&s)[7..], ["army of elves", "60 men", ""]);
    keys(&mut s, b"L");
    assert_eq!(lines(&s)[..3], ["unknown", "", ""]);
}

#[test]
fn views_have_signs_for_all() {
    let mut s = world(1);
    let at = |s: &Show| [28, 29, 31, 34].map(|x| cell(s, x, 11));
    assert_eq!(at(&s), ['.', '%', 'n', 'E']);
    assert_eq!(cell(&s, 30, 11), 'H');
    keys(&mut s, b"jV");
    assert_eq!(cell(&s, 30, 11), 't');
    assert_eq!(cell(&s, 30, 12), 'f');
    assert_eq!(at(&s), ['-', '-', '-', '-']);
    keys(&mut s, b"V");
    assert_eq!(cell(&s, 30, 11), 'h');
    assert_eq!(at(&s), ['-', '-', 'h', '-']);
    keys(&mut s, b"V");
    assert_eq!(at(&s), ['.', '%', 'n', 'E']);
}

#[test]
fn sectors_get_their_use() {
    let mut s = world(1);
    keys(&mut s, b"F");
    assert_eq!(row(&s, 22), "A town stays a town");
    keys(&mut s, b"lM");
    assert_eq!((row(&s, 22), panel(&s, 12)), (String::new(), "mine".into()));
    assert_eq!(panel(&s, 5), "gold 900");
    keys(&mut s, b"T");
    assert_eq!(panel(&s, 12), "town");
    assert_eq!(panel(&s, 5), "gold 400");
    assert_eq!(cursor(&s), [(31, 11)]);
    assert_eq!(cell(&s, 31, 11), '#');
    keys(&mut s, b"jF");
    assert_eq!(row(&s, 22), "That sector is not yours");
    keys(&mut s, b"hM");
    assert_eq!(row(&s, 22), "The land there is not right for it");
    keys(&mut s, b"l");
    keys(&mut s, b"hT");
    assert_eq!(row(&s, 22), "That costs 1000 gold, and you do not have it");
    assert_eq!(panel(&s, 5), "gold 400");
}

#[test]
fn soldiers_are_raised() {
    let mut s = world(1);
    keys(&mut s, b"R");
    assert_eq!(row(&s, 23), "Raise how many soldiers? _");
    keys(&mut s, b"1x05");
    assert_eq!(row(&s, 23), "Raise how many soldiers? 105_");
    keys(&mut s, &[LEFT, b'0', RETURN]);
    assert_eq!(row(&s, 23), "");
    assert_eq!(
        (panel(&s, 13), panel(&s, 18)),
        ("people 300".into(), "300 men".into())
    );
    assert_eq!(
        (panel(&s, 5), panel(&s, 19)),
        ("gold 800".into(), "0 moves".into())
    );
    keys(&mut s, &[b'R', b'9', ESC]);
    assert_eq!(panel(&s, 13), "people 300");
    keys(&mut s, b"R300\r");
    assert!(row(&s, 22).starts_with("A town has to keep"));
    keys(&mut s, b"jR");
    assert_eq!(row(&s, 22), "Soldiers are raised in a town of yours");
}

#[test]
fn an_army_is_led() {
    let mut s = world(1);
    keys(&mut s, b"jm");
    assert_eq!(row(&s, 22), "No army of yours is here");
    keys(&mut s, b"km");
    assert!(row(&s, 23).starts_with("200 soldiers, 6 moves left"));
    keys(&mut s, b"l");
    assert_eq!(cursor(&s), [(31, 11)]);
    assert!(row(&s, 23).starts_with("200 soldiers, 4 moves left"));
    assert_eq!(cell(&s, 30, 11), '#');
    // Half of them go on.
    keys(&mut s, b"s150\rj");
    assert!(row(&s, 23).starts_with("150 soldiers, 3 moves left"));
    keys(&mut s, &[RETURN, b'k']);
    assert_eq!(
        (row(&s, 23), panel(&s, 18)),
        (String::new(), "50 men".into())
    );
    keys(&mut s, b"s51\r");
    assert_eq!(row(&s, 22), "They are not so many");
    // Into the enemy, where it ends.
    keys(&mut s, b"lll");
    assert_eq!(cursor(&s), [(34, 11)]);
    assert_eq!(row(&s, 22), "They will fight when the season ends");
    assert_eq!(row(&s, 23), "");
}

#[test]
fn no_way_leads_over_water() {
    let mut s = world(1);
    // Seven steps up is more than there are moves.
    keys(&mut s, b"mkkkkkkk");
    assert_eq!(row(&s, 22), "They have not enough moves left");
    assert_eq!(cursor(&s), [(30, 5)]);
    // From 6, 5 it is four steps to the last land in the north.
    let mut s = world(3);
    keys(&mut s, b"wmkkkk");
    assert_eq!(row(&s, 22), "");
    keys(&mut s, b"k");
    assert_eq!(row(&s, 22), "There is no way over water");
    assert_eq!(cursor(&s), [(6, 0)]); // the map has scrolled by a row
}

#[test]
fn the_next_army_is_found() {
    let mut s = world(1);
    keys(&mut s, b"jw");
    let first = cursor(&s);
    keys(&mut s, b"w");
    let second = cursor(&s);
    assert_ne!(first, second);
    for at in [&first, &second] {
        assert!([vec![(30, 11)], vec![(32, 9)]].contains(at));
    }
    keys(&mut s, b"b");
    assert_eq!(cursor(&s), first);
}

/// Enemies are on the page only while somebody is near.
#[test]
fn armies_come_into_sight() {
    let mut s = world(1);
    assert_eq!(cell(&s, 34, 11), 'E');
    keys(&mut s, b"wwm"); // one of the two at 32, 18 or at home
    if cursor(&s) == [(30, 11)] {
        keys(&mut s, b"\rwm");
    }
    assert_eq!(cursor(&s), [(32, 9)]);
    keys(&mut s, b"hhkkk"); // away from 34, 20
    assert_eq!(cell(&s, 34, 11), '.');
}

#[test]
fn a_season_passes_as_forecast() {
    let mut s = world(6);
    let number = |s: &Show, y| -> i32 {
        let line = panel(s, y);
        line.rsplit([' ', '+']).next().unwrap().parse().unwrap()
    };
    for season in 2..5 {
        let want = [3, 5].map(|y| number(&s, y) + number(&s, y + 1));
        end_season(&mut s);
        assert_eq!(panel(&s, 0), format!("SEASON {season}"));
        assert_eq!([3, 5].map(|y| number(&s, y)), want);
    }
}

#[test]
fn battles_are_told() {
    let mut s = world(1);
    keys(&mut s, b"mllll");
    keys(&mut s, b"E");
    let mut news = vec![row(&s, 22)];
    while row(&s, 23).starts_with("Any key:") {
        keys(&mut s, b" ");
        news.push(row(&s, 22));
    }
    let all = news.join("\n");
    // The machine may have led the elves away before.
    assert!(all.contains("You have"), "{all}");
    assert!(!row(&s, 23).contains("more"));
    keys(&mut s, b"h");
    assert_eq!(cursor(&s).len(), 1);
}

/// While they think, a line says which realm does.
#[test]
fn who_thinks_is_named() {
    let mut s = world(1);
    let seen = Rc::new(RefCell::new(BTreeSet::new()));
    let names = seen.clone();
    let mut stores = 0u32;
    s.watch = Some(Box::new(move |cpu, _, _| {
        stores += 1;
        if stores.is_multiple_of(20) {
            let line = &cpu.bus.text()[0x0400 + 22 * 80..][..80];
            let line = String::from_utf8_lossy(line).trim_end().to_owned();
            names.borrow_mut().insert(line);
        }
    }));
    keys(&mut s, b"E");
    for people in ["elves", "dwarves", "orcs"] {
        let line = format!("The {people} are thinking ...");
        assert!(seen.borrow().contains(&line), "{:?}", seen.borrow());
    }
}

#[test]
fn a_full_world_takes_no_more_than_20_seconds() {
    let mut s = world(2);
    let from = s.cycles();
    s.press(b'E');
    s.frames(1);
    // Then it waits for a key, or shows the next of what it tells.
    let took = s.cycles() - from;
    println!("{took} cycles");
    assert!(took < 20 * HZ, "{took} cycles");
}

#[test]
fn the_last_other_town_wins() {
    let mut s = world(3);
    let saves = |s: &Show| s.disc.borrow().saves.clone().unwrap().len();
    keys(&mut s, b":w\r");
    assert_eq!(saves(&s), 1);
    keys(&mut s, b"wmhE");
    let mut news = Vec::new();
    while !row(&s, 4).contains("GAME IS OVER") {
        news.push(row(&s, 22));
        keys(&mut s, b" ");
    }
    assert!(
        news.contains(&"The realm of the elves is gone".into()),
        "{news:?}"
    );
    assert!(row(&s, 6).contains("You have won"));
    assert!(row(&s, 9).contains("humans"));
    assert!(row(&s, 10).ends_with("gone"));
    assert_eq!(saves(&s), 0); // a game that is over cannot go on
    s.press(b' ');
    s.finish();
}

#[test]
fn a_realm_without_a_town_is_lost() {
    let mut s = world(4);
    let mut news = Vec::new();
    for _ in 0..4 {
        news.extend(end_season(&mut s));
        if row(&s, 23) == "Any key" {
            break;
        }
    }
    assert!(
        news.iter()
            .any(|line| line.contains("have taken a town of yours")),
        "{news:?}"
    );
    keys(&mut s, b" ");
    assert!(row(&s, 6).contains("Your realm is gone"));
    assert!((9..13).any(|y| row(&s, y).contains("humans") && row(&s, y).ends_with("gone")));
}

#[test]
fn a_game_has_100_seasons() {
    let mut s = world(5);
    end_season(&mut s);
    keys(&mut s, b" ");
    assert!(
        row(&s, 6).contains("All seasons are over") || row(&s, 6).contains("100 seasons are over")
    );
    let points: Vec<u32> = (9..13)
        .map(|y| {
            row(&s, y)
                .split_whitespace()
                .nth(2)
                .unwrap()
                .parse()
                .unwrap()
        })
        .collect();
    assert!(points.is_sorted_by(|a, b| a >= b), "{points:?}");
}

#[test]
fn commands_leave_or_do_not() {
    let mut s = world(1);
    keys(&mut s, b":z\r");
    assert_eq!(row(&s, 22), "There is no command :z");
    keys(&mut s, b"lM:q\r");
    assert!(row(&s, 22).contains("not saved") && row(&s, 22).contains(":q!"));
    s.press(b':');
    s.frames(2);
    keys(&mut s, b"q!");
    s.press(RETURN);
    s.finish();
    s.left_the_shell_alone();
    let mut s = world(1);
    keys(&mut s, b":q");
    s.press(RETURN); // nothing has changed
    s.finish();
}

/// What was saved, and a way to start with it again.
fn saves(s: &Show) -> Disc {
    Disc {
        saves: s.disc.borrow().saves.clone(),
        ..Disc::default()
    }
}

#[test]
fn a_saved_game_goes_on_as_if_it_had_not_been_left() {
    let mut s = started(Disc::default());
    keys(&mut s, b"e");
    end_season(&mut s);
    keys(&mut s, b"llV:w\r");
    assert_eq!(row(&s, 22), "The game is saved");
    let mut t = started(saves(&s));
    assert!(row(&t, 23).starts_with("Go on with the saved game?"));
    keys(&mut t, b"xy");
    keys(&mut s, b"wb");
    keys(&mut t, b"wb");
    for _ in 0..2 {
        assert_eq!(s.text(), t.text());
        end_season(&mut s);
        end_season(&mut t);
    }
    assert_eq!(s.text(), t.text());
    // Nothing has changed after :w, so :q leaves; :wq saves again.
    keys(&mut s, b":wq");
    s.press(RETURN);
    s.finish();
    assert_eq!(saves(&s).saves.unwrap().len(), 1);
    // No is a new game.
    let mut t = started(saves(&s));
    keys(&mut t, b"n");
    assert!(row(&t, 6).contains("Which people"));
}

#[test]
fn a_damaged_game_is_refused() {
    let mut s = started(Disc::default());
    keys(&mut s, b"o:w\r");
    let good = saves(&s).saves.unwrap()[GAME].clone();
    let with = |data: Vec<u8>| {
        let mut disc = Disc::default();
        disc.saves.as_mut().unwrap().insert(GAME.to_vec(), data);
        started(disc)
    };
    let asked = |s: &Show| row(s, 23).starts_with("Go on");
    assert!(asked(&with(good.clone())));
    let mut changed = good.clone();
    changed[9000] ^= 4;
    let mut other = good.clone();
    other[2] = b'9';
    let mut longer = good.clone();
    longer.push(0);
    let half = good[..good.len() / 2].to_vec();
    for bad in [half, changed, other, longer, Vec::new()] {
        let mut s = with(bad);
        assert!(!asked(&s));
        assert_eq!(row(&s, 22), "The saved game cannot be used");
        assert!(row(&s, 6).contains("Which people"));
        keys(&mut s, b"h");
        assert_eq!(panel(&s, 0), "SEASON 1");
    }
}

#[test]
fn a_disk_that_refuses_keeps_the_game() {
    let mut s = started(Disc::default());
    keys(&mut s, b"h");
    s.disc.borrow_mut().saves = None;
    keys(&mut s, b":w\r");
    assert_eq!(row(&s, 22), "The game cannot be saved");
    keys(&mut s, b":wq\r");
    assert_eq!(row(&s, 22), "The game cannot be saved");
    assert_eq!(panel(&s, 0), "SEASON 1");
}

#[test]
fn a_full_disk_leaves_the_older_game() {
    let mut s = started(Disc::default());
    keys(&mut s, b"h:w\r");
    let old = saves(&s).saves;
    end_season(&mut s);
    for room in [0, 5000, 24_000] {
        s.disc.borrow_mut().room = room;
        keys(&mut s, b":w\r");
        assert_eq!(row(&s, 22), "The game cannot be saved", "{room}");
        assert!(saves(&s).saves == old, "{room}");
    }
    s.disc.borrow_mut().room = usize::MAX;
    keys(&mut s, b":w\r");
    assert_eq!(row(&s, 22), "The game is saved");
    assert!(saves(&s).saves != old);
}

#[test]
fn hunger_and_debt_are_told_one_by_one() {
    let mut s = world(7);
    let news = end_season(&mut s);
    let at = |what: &str| news.iter().position(|line| line.contains(what));
    assert!(
        at("starved") < at("without pay") && at("starved").is_some(),
        "{news:?}"
    );
    assert_eq!(
        (panel(&s, 3), panel(&s, 5)),
        ("food 0".into(), "gold 0".into())
    );
}

#[test]
fn help_has_the_keys() {
    let mut s = world(1);
    let before = s.text();
    keys(&mut s, b"?");
    let page = s.text();
    for key in [
        "h j k l",
        "w  b",
        "V ",
        "F  M  T",
        "R ",
        "m ",
        "s ",
        "E ",
        ":w  :q  :wq  :q!",
    ] {
        assert!(page.contains(key), "{key}");
    }
    keys(&mut s, b"x");
    assert_eq!(s.text(), before);
}

#[test]
fn the_shell_gets_its_colors_back() {
    let w = Workshop::with_source(
        "#define main game\n#include \"realms.c\"\n#undef main\n\
         int main(int argc, char* argv[])\n{\nk_setcol(0x2E);\nreturn game(argc, argv);\n}\n",
    );
    w.root.copy("examples/bin/realms.c", "bin/realms.c");
    let image = w.build("").image();
    for left in ["\x1b", "h:q!\r"] {
        let mut s = Show::image(&image, EVENING, Disc::default());
        s.frames(1);
        let (last, first) = left.as_bytes().split_last().unwrap();
        keys(&mut s, first);
        s.press(*last);
        s.finish();
        assert!(s.text().trim().is_empty());
        assert!((0..24 * 80).all(|n| ink(&s, n % 80, n / 80) == 0x2e));
    }
}
