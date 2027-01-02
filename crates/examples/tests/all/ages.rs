//! ages: what a person sees of the game, its saved games, and how the machine plays.
//! Its map, its rules and its minds have tests in C, in examples/test/ages_*_test.c.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs;
use std::rc::Rc;
use std::sync::LazyLock;
use std::thread;

use six_computer::bank::HIRES_1;
use six_cpu::Cpu;
use six_examples::*;

const LEFT: u8 = 0x08;
const DOWN: u8 = 0x0e;
const UP: u8 = 0x10;
const RIGHT: u8 = 0x15;
const RETURN: u8 = 0x0d;
const ESC: u8 = 0x1b;

/// The color behind the text.
const PAPER: u8 = 160;
const GAME: &[u8] = b"/lib/ages/game";

/// Worlds for the tests, by number, and with 10 more a unit that can go far: grass with water around it. The person has
/// settlers at 30, 20, and the rival a city at 5, 5.
const WORLDS: &str = r#"
#define main game
#include "ages.c"
#undef main
#include <stdlib.h>
#pragma paged
#define AT(x, y) ((y) * WIDE + (x))
static unsigned char city(unsigned char who, unsigned spot, unsigned char size)
{
    unsigned char k;

    order_found(add_unit(who, SETTLERS, spot));
    k = find_city(spot);
    cities[k].size = size;
    return k;
}
static void world(int n)
{
    unsigned char i, k;

    seed = 1234;
    memset(ground, GRASS, SPOTS);
    memset(ground, WATER, WIDE);
    memset(ground + SPOTS - WIDE, WATER, WIDE);
    for (i = 0; i < DEEP; ++i) {
        ground[i * WIDE] = WATER;
        ground[i * WIDE + WIDE - 1] = WATER;
    }
    memset(units, 0, sizeof(units));
    memset(cities, 0, sizeof(cities));
    mm_fill(STORE, KNOWN, SPOTS, UNSEEN);
    homes[0] = AT(30, 20);
    homes[1] = AT(5, 5);
    homes[2] = AT(50, 5);
    homes[3] = AT(50, 30);
    judge_land();
    begin_rules();
    if (n % 10 != 2) {                  /* only one rival is there */
        peoples[2].gone = peoples[3].gone = 1;
    }
    ground[AT(30, 19)] = HILLS | RICH;
    ground[AT(29, 21)] = WATER;
    if (n % 10 != 2 && n != 3) {
        add_unit(RIVAL, SPEARMEN, AT(5, 5));
        city(RIVAL, AT(5, 5), 3);
    }
    switch (n % 10) {
    case 1:
        add_unit(PERSON, SETTLERS, AT(30, 20));
        add_unit(PERSON, CHARIOTS, AT(31, 20));
        add_unit(PERSON, ARCHERS, AT(30, 21));
        add_unit(RIVAL, SPEARMEN, AT(33, 20));
        break;
    case 2:                             /* as full as a world can be */
        for (k = 0; k < PEOPLES; ++k) {
            for (i = 0; i < MOST_CITIES; ++i) {
                city(k, AT(3 + i * 5, 4 + k * 9), 12);
            }
            for (i = 1; i < DISCOVERIES; ++i) {
                learn(k, i);
            }
            for (i = 0; i < MOST_UNITS; ++i) {
                add_unit(k, i & 1 ? KNIGHTS : MUSKETEERS, AT(2 + i % 12 * 5, 7 + k * 9 + i / 12 * 2));
            }
        }
        for (i = 0; i < ALL_UNITS - RAIDERS; ++i) {
            add_unit(BARBARIANS, KNIGHTS, AT(6 + i * 6, 11));
        }
        homes[0] = AT(33, 12);
        memset(roads, 255, sizeof(roads));
        for (i = 0; i < DEEP; ++i) {    /* all is known */
            mm_stash(ground + i * WIDE, STORE, KNOWN + i * WIDE, WIDE);
        }
        break;
    case 3:                             /* the last city of the rival is open */
        city(PERSON, AT(30, 20), 4);
        city(RIVAL, AT(33, 20), 1);
        add_unit(PERSON, SWORDSMEN, AT(32, 20));
        break;
    case 4:                             /* the rival is about to make a steam engine */
        city(PERSON, AT(30, 20), 4);
        learn(RIVAL, WATERMILL);
        learn(RIVAL, LENSES);
        learn(RIVAL, GUNPOWDER);
        peoples[RIVAL].learning = STEAM;
        peoples[RIVAL].knowledge = know_cost(STEAM);
        break;
    case 5:
        city(PERSON, AT(30, 20), 4);
        turn = TURNS;
        break;
    case 6:                             /* news from a city */
        k = city(PERSON, AT(30, 20), 4);
        cities[k].making = WARRIORS;
        cities[k].work = 100;
        learn(PERSON, FARMING);
        learn(PERSON, BRONZE);
        peoples[PERSON].learning = POTTERY;
        peoples[PERSON].knowledge = know_cost(POTTERY);
        break;
    case 9:                             /* land that was worked on, and roads */
        add_unit(PERSON, SETTLERS, AT(30, 20));
        k = add_unit(PERSON, ARCHERS, AT(33, 20));
        units[k].health = 4;
        learn(PERSON, WHEEL);
        ground[AT(24, 16)] = GRASS | FIXED;
        ground[AT(25, 16)] = PLAIN | FIXED;
        ground[AT(26, 16)] = DESERT | FIXED;
        ground[AT(27, 16)] = HILLS | FIXED;
        ground[AT(28, 16)] = PEAKS | FIXED;
        ground[AT(24, 17)] = GRASS;
        ground[AT(25, 17)] = PLAIN;
        ground[AT(26, 17)] = DESERT;
        ground[AT(27, 17)] = HILLS;
        ground[AT(28, 17)] = PEAKS;
        for (i = 0; i < 5; ++i) {       /* a cross, and one that leads over a corner */
            make_road(AT(23 + i, 21));
            make_road(AT(25, 19 + i));
        }
        make_road(AT(28, 22));
        city(PERSON, AT(37, 24), 2);
        for (i = 0; i < DEEP; ++i) {
            mm_stash(ground + i * WIDE, STORE, KNOWN + i * WIDE, WIDE);
        }
        break;
    case 8:                             /* a battle that is won */
        add_unit(PERSON, KNIGHTS, AT(30, 20));
        add_unit(RIVAL, WARRIORS, AT(31, 20));
        break;
    case 7:                             /* nobody defends the only city */
        city(PERSON, AT(30, 20), 1);
        add_unit(RIVAL, WARRIORS, AT(5, 5));
        add_unit(RIVAL, SWORDSMEN, AT(31, 20));
        break;
    }
    if (n > 10) {
        for (i = 0; i < UNITS; ++i) {
            units[i].moves = 0;
        }
        units[1].moves = 250;
    }
    look_around();
}
#pragma resident
int main(int argc, char* argv[])
{
    if (!open_screen()) {
        return 1;
    }
    world(atoi(argv[1]));
    begin_page();
    play();
    close_screen();
    return 0;
}
"#;

fn disc() -> Disc {
    let others = ["pictures", "names", "words"].map(|name| {
        let place = format!("/lib/ages/{name}");
        let file = repository().join(format!("examples{place}"));
        (place.into_bytes(), fs::read(file).unwrap())
    });
    Disc {
        others: others.into(),
        ..Disc::default()
    }
}

fn world(n: u8) -> Show {
    static IMAGE: LazyLock<Vec<u8>> = LazyLock::new(|| {
        let w = Workshop::with_source(WORLDS);
        w.root.copy("examples/bin/ages.c", "bin/ages.c");
        w.build("").image()
    });
    let mut s = Show::with_args(&IMAGE, EVENING, disc(), &n.to_string());
    until_ready(&mut s);
    s
}

/// The program as the shell starts it.
fn started(disc: Disc) -> Show {
    let mut s = Show::image(&image(&bin("ages.c")), EVENING, disc);
    until_ready(&mut s);
    s
}

/// Until it waits for a key, with its last line written.
fn until_ready(s: &mut Show) {
    until(s, |s| !row(s, 24).is_empty());
    s.frames(2);
}

/// Until something is on the page. It fails after half a minute of the machine.
fn until(s: &mut Show, is: impl Fn(&Show) -> bool) {
    for _ in 0..1800 {
        if is(s) {
            return;
        }
        s.frames(1);
    }
    let page: Vec<String> = (0..25).map(|y| row(s, y)).collect();
    panic!("it does not come: {page:?}");
}

/// A line of text, read with the font: 25 on the page.
fn row(s: &Show, row: usize) -> String {
    line_of(s.page(), &s.m.cpu.bus.text()[0xf800..0xfb00], row)
}

fn line_of(page: &[u8], font: &[u8], row: usize) -> String {
    let line: String = (0..40)
        .map(|c| {
            let glyph: Vec<u8> = (0..8)
                .map(|y| {
                    (0..8).fold(0, |bits, x| {
                        let p = page[(row * 8 + y) * 320 + c * 8 + x];
                        bits << 1 | u8::from(p != PAPER && p != 0)
                    })
                })
                .collect();
            let n = font.chunks(8).position(|g| g == glyph);
            n.map_or('?', |n| char::from(n as u8 + 32))
        })
        .collect();
    line.trim_end().to_string()
}

fn keys(s: &mut Show, keys: &[u8]) {
    for &key in keys {
        s.press(key);
        s.frames(3);
    }
}

/// The pixels of a sector of the map as it is on the page.
fn cell(s: &Show, x: usize, y: usize) -> Vec<u8> {
    (0..16)
        .flat_map(|r| s.page()[(y * 16 + r) * 320 + x * 16..][..16].to_vec())
        .collect()
}

/// The map without the panel.
fn map(s: &Show) -> Vec<u8> {
    s.page()[..160 * 320].to_vec()
}

const FRAME: u8 = 79;

/// The sectors with the frame of the cursor.
fn cursor(s: &Show) -> Vec<(usize, usize)> {
    (0..200)
        .map(|n| (n % 20, n / 20))
        .filter(|&(x, y)| {
            let c = cell(s, x, y);
            [0, 1, 14, 15, 240, 255].iter().all(|&at| c[at] == FRAME)
        })
        .collect()
}

/// Ends the turn, and gives what the line of news showed until a key is taken.
fn seen(s: &mut Show) -> BTreeSet<String> {
    let texts = Rc::new(RefCell::new(BTreeSet::new()));
    let lines = texts.clone();
    let mut stores = 0u32;
    s.watch = Some(Box::new(move |cpu, _, _| {
        stores += 1;
        if stores.is_multiple_of(100) {
            let page = &cpu.bus.bank(HIRES_1).unwrap()[..64000];
            lines
                .borrow_mut()
                .insert(line_of(page, &cpu.bus.text()[0xf800..0xfb00], 22));
        }
    }));
    s.press(b'E');
    s.frames(1);
    s.watch = None;
    texts.take()
}

/// Ends the turn, and reads what is told until the game wants orders again.
fn end_turn(s: &mut Show) -> Vec<String> {
    let mut news = Vec::new();
    s.press(b'E');
    until_key(s);
    while row(s, 24).starts_with("Any key goes") || row(s, 24).starts_with("Any key:") {
        news.push(row(s, 22));
        assert!(news.len() <= 40, "{news:?}");
        s.press(b' ');
        s.frames(1);
        until_key(s);
    }
    if row(s, 0).starts_with("Discoveries") {
        s.press(ESC);
        s.frames(1);
        until_key(s);
    }
    news
}

/// Until the program has nothing more to do: the page is the same for some frames,
/// and nobody is thinking.
fn until_key(s: &mut Show) {
    let mut before = Vec::new();
    for _ in 0..450 {
        s.frames(4);
        let page = s.page().to_vec();
        if page == before && !row(s, 22).contains("thinking") {
            return;
        }
        before = page;
    }
    panic!("it goes on: {}", row(s, 22));
}

/// The three brightness levels that a person without colors sees.
fn gray(s: &Show, slot: u8) -> u32 {
    let [r, g, b, _] = s.color(slot).map(u32::from);
    (30 * r + 59 * g + 11 * b) / 100
}

#[test]
fn the_pictures_match_their_source_and_differ() {
    let dir = repository().join("examples/lib/ages");
    let mut c = Cpu::new();
    six_assemble::assemble(&mut c, &fs::read(dir.join("pictures.asm")).unwrap()).unwrap();
    let file = fs::read(dir.join("pictures")).unwrap();
    let (load, pictures) = file.split_at(2);
    assert!(
        load == [0, 0] && pictures == &c.core.memory[..pictures.len()],
        "enter asm lib/ages/pictures.asm in the shell"
    );
    assert_eq!(pictures.len(), 58 * 128);
    let all: BTreeSet<&[u8]> = pictures.chunks(128).collect();
    assert_eq!(all.len(), 58);
}

/// A sentence for each discovery, that fits below the news, and then the help.
#[test]
fn every_discovery_has_its_words() {
    let words = fs::read_to_string(repository().join("examples/lib/ages/words")).unwrap();
    let lines: Vec<&str> = words.lines().collect();
    let (sentences, help) = lines.split_at(20);
    for s in sentences {
        assert!(
            s.len() > 20 && s.len() < 80 && s.ends_with(['.', '?']),
            "{s}"
        );
        let first = s[..s.len().min(40)].rfind(' ').unwrap_or(0);
        assert!(s.len() <= 39 || s.len() - first - 1 <= 39, "{s}");
    }
    assert_eq!(sentences.iter().collect::<BTreeSet<_>>().len(), 20);
    assert!(help.len() <= 23);
    for h in help {
        assert!(h.replace(['{', '}'], "").len() <= 40, "{h}");
    }
}

/// Names and short lines that fit in a line of the page.
#[test]
fn names_are_short() {
    let names = fs::read_to_string(repository().join("examples/lib/ages/names")).unwrap();
    for n in names.lines() {
        assert!(!n.is_empty() && n.len() <= 39, "{n}");
    }
}

/// Left to the machine alone, the peoples found cities and learn.
#[test]
fn the_machine_plays_20_games() {
    let source = "#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n#include <six.h>\n\
         #include \"../lib/ages/land.h\"\n#include \"../lib/ages/rules.h\"\n\
         #include \"../lib/ages/minds.h\"\n#pragma paged\nint main(int argc, char* argv[])\n{\n\
         unsigned char who;\nseed = atoi(argv[1]);\nbegin_game();\n\
         do { for (who = 0; who < PEOPLES; ++who) { think(who); } raid(); finish_turn(); k_frame(); } while (turn <= 100 && !over());\n\
         for (who = 0; who < PEOPLES; ++who) { printf(\"%d %d,\", peoples[who].cities, peoples[who].known); }\n\
         puts(\"\");\nreturn 0;\n}\n";
    let image = Workshop::with_source(source).build("").image();
    thread::scope(|scope| {
        for group in 0..4 {
            let image = &image;
            scope.spawn(move || {
                for seed in (1..=20).filter(|n| n % 4 == group) {
                    let mut s =
                        Show::with_args(image, EVENING, Disc::default(), &(seed * 100).to_string());
                    s.finish();
                    let text = s.text().replace('\0', " ");
                    let mut large = 0;
                    for people in text.trim().trim_end_matches(',').split(',') {
                        let (cities, known) = people.split_once(' ').unwrap();
                        let (cities, known): (u32, u32) =
                            (cities.parse().unwrap(), known.parse().unwrap());
                        assert!(cities == 0 || known >= 8, "{seed}: {text}");
                        large += u32::from(cities >= 2);
                    }
                    assert!(large >= 3, "{seed}: {text}");
                }
            });
        }
    });
}

/// The rivals build roads, and work on the land.
#[test]
fn rivals_make_roads_and_fields() {
    let source = "#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n#include <six.h>\n\
         #include \"../lib/ages/land.h\"\n#include \"../lib/ages/rules.h\"\n\
         #include \"../lib/ages/minds.h\"\n#pragma paged\nint main(int argc, char* argv[])\n{\n\
         unsigned char who;\nunsigned at, n = 0, f = 0;\nseed = atoi(argv[1]);\nbegin_game();\n\
         do { for (who = 0; who < PEOPLES; ++who) { think(who); } raid(); finish_turn(); k_frame(); } while (turn <= 100 && !over());\n\
         for (at = 0; at < SPOTS; ++at) { n += road_at(at) != 0; f += (ground[at] & FIXED) != 0; }\n\
         printf(\"%u %u\", n, f);\nreturn 0;\n}\n";
    let image = Workshop::with_source(source).build("").image();
    let made: Vec<(u32, u32)> = thread::scope(|scope| {
        let games: Vec<_> = (1..=4)
            .map(|seed| {
                let image = &image;
                scope.spawn(move || {
                    let seed = (seed * 100).to_string();
                    let mut s = Show::with_args(image, EVENING, Disc::default(), &seed);
                    s.finish();
                    let text = s.text().replace('\0', " ");
                    let (roads, fields) = text.trim().split_once(' ').unwrap();
                    (roads.parse().unwrap(), fields.parse().unwrap())
                })
            })
            .collect();
        games.into_iter().map(|g| g.join().unwrap()).collect()
    });
    println!("roads and worked land: {made:?}");
    assert!(made.iter().all(|m| m.0 >= 20 && m.1 >= 10), "{made:?}");
}

/// With 24 units on their way around nothing, a turn is still short.
#[test]
fn sent_units_take_little_time() {
    let source = WORLDS.replace(
        "    world(atoi(argv[1]));\n    begin_page();\n    play();\n",
        "    world(2);\n    memset(roads, 0, sizeof(roads));\n\
         for (i = UNITS; i < ALL_UNITS; ++i) { units[i].kind = 0; }\n\
         for (i = 0; i < CITIES; ++i) { if (cities[i].owner > 1) { cities[i].owner = 0; } }\n\
         for (i = 0; i < MOST_UNITS; ++i) { units[i].goal = AT(60, 37) | SENT; }\n\
         if (argc > 1) { travel_all(); }\n",
    );
    let source = source.replace(
        "char* argv[])\n{\n    if (!open",
        "char* argv[])\n{\n    unsigned char i;\n    if (!open",
    );
    let w = Workshop::with_source(&source);
    w.root.copy("examples/bin/ages.c", "bin/ages.c");
    let image = w.build("").image();
    let took = ["", "x"].map(|args| {
        let mut s = Show::with_args(&image, EVENING, disc(), args);
        s.finish();
        s.cycles()
    });
    println!("24 sent units: {} cycles", took[1] - took[0]);
    assert!(took[1] - took[0] < 3 * HZ, "{took:?}");
}

/// Peoples meet early, and fight. Every battle costs a unit, so they can be counted.
#[test]
fn peoples_meet_and_fight_by_turn_30() {
    let source = "#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n#include <six.h>\n\
         #include \"../lib/ages/land.h\"\n#include \"../lib/ages/rules.h\"\n\
         #include \"../lib/ages/minds.h\"\n#pragma paged\n\
         static unsigned char met, fought;\n\
         static void look(void)\n{\nunsigned char i;\n\
         for (i = FIRST(RIVAL); i < RAIDERS && !met; ++i) { if (units[i].kind && in_sight(units[i].spot)) { met = turn; } }\n\
         for (i = 0; i < CITIES && !met; ++i) { if (cities[i].owner > PERSON + 1 && in_sight(cities[i].spot)) { met = turn; } }\n}\n\
         static unsigned char soldiers(void)\n{\nunsigned char i, n = 0;\n\
         for (i = 0; i < ALL_UNITS; ++i) { n += units[i].kind && units[i].kind != SETTLERS; }\nreturn n;\n}\n\
         int main(int argc, char* argv[])\n{\nunsigned char who, n;\n\
         seed = atoi(argv[1]);\nbegin_game();\n\
         do {\nnoted = 0;\nn = soldiers();\nthink(PERSON);\nlook();\n\
         if (!fought && soldiers() < n) { fought = turn; }\n\
         for (who = RIVAL; who < PEOPLES; ++who) { think(who); look(); }\nraid();\n\
         for (n = 0; n < noted; ++n) { if (!fought && (notes[n].kind == N_LOST || notes[n].kind == N_HELD)) { fought = turn; } }\n\
         finish_turn();\nk_frame();\n} while (turn <= 30 && !over());\n\
         printf(\"%d %d\", met, fought);\nreturn 0;\n}\n";
    let image = Workshop::with_source(source).build("").image();
    let games: Vec<(u32, u32, u32)> = thread::scope(|scope| {
        let groups: Vec<_> = (0..4)
            .map(|group| {
                let image = &image;
                scope.spawn(move || {
                    let play = |seed: u32| {
                        let seed_text = (seed * 100).to_string();
                        let mut s = Show::with_args(image, EVENING, Disc::default(), &seed_text);
                        s.finish();
                        let text = s.text().replace('\0', " ");
                        let (met, fought) = text.trim().split_once(' ').unwrap();
                        (seed, met.parse().unwrap(), fought.parse().unwrap())
                    };
                    (1..=20)
                        .filter(|n| n % 4 == group)
                        .map(play)
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        groups.into_iter().flat_map(|g| g.join().unwrap()).collect()
    });
    println!("met and fought: {games:?}");
    let good = games.iter().filter(|g| g.1 > 0 && g.2 > 0).count();
    assert!(good >= 16, "{good} of 20: {games:?}");
}

#[test]
fn a_new_game_begins_at_the_settlers() {
    let s = started(disc());
    println!("ready after {} cycles", s.cycles());
    assert_eq!(cursor(&s).len(), 1);
    assert!(row(&s, 20).starts_with("Your settlers"), "{}", row(&s, 20));
    assert!(row(&s, 20).ends_with("Turn 1"));
    assert!(row(&s, 24).contains("B found"), "{}", row(&s, 24));
    // Little is known: 25 sectors at most, and all else is black.
    let black = (0..200).filter(|n| cell(&s, n % 20, n / 20).iter().all(|&p| p == 65));
    assert!((175..=185).contains(&black.count()));
}

#[test]
fn two_games_have_two_maps() {
    let page = |second| {
        let mut s = Show::image(&image(&bin("ages.c")), after(second), disc());
        until_ready(&mut s);
        map(&s)
    };
    assert_ne!(page(1), page(2));
}

#[test]
fn without_its_files_it_says_so() {
    for file in ["pictures", "names"] {
        let mut disc = disc();
        disc.others
            .remove(format!("/lib/ages/{file}").as_bytes())
            .unwrap();
        let mut s = Show::image(&image(&bin("ages.c")), EVENING, disc);
        s.finish();
        let want = format!("ages: cannot read /lib/ages/{file}");
        assert!(s.text().contains(&want), "{}", s.text());
    }
}

#[test]
fn everything_has_its_picture() {
    let mut s = world(1);
    keys(&mut s, b"kkk"); // the cursor away
    let at = |x: usize, y: usize| cell(&s, x - 20, y - 15);
    let kinds = [at(30, 20), at(31, 20), at(30, 21), at(33, 20)];
    let all: BTreeSet<_> = kinds.iter().collect();
    assert_eq!(all.len(), 4);
    assert_ne!(at(30, 19), at(29, 20));
    assert_ne!(at(29, 21), at(29, 20));
    // The marks of all peoples differ without colors.
    let marks: BTreeSet<Vec<bool>> = (1..6)
        .map(|who| {
            let slots = [10, 11, 15, 14].map(|part| 0x40 + who * 16 + part);
            slots.iter().map(|&slot| gray(&s, slot) > 128).collect()
        })
        .collect();
    assert_eq!(marks.len(), 5);
    let mark = |c: &[u8]| c[17] >> 4;
    assert_eq!((mark(&at(31, 20)), mark(&at(33, 20))), (5, 6));
    let clothes: BTreeSet<[u8; 4]> = (1..6).map(|who| s.color(0x43 + who * 16)).collect();
    assert_eq!(clothes.len(), 5);
    // A city shows its size.
    let four = world(6);
    let three = {
        let mut s = world(6);
        keys(&mut s, b"kkk");
        s
    };
    assert!(cell(&four, 10, 5) != cell(&three, 10, 5)); // the cursor is there
    let digits = |c: Vec<u8>| -> Vec<bool> { c[9 * 16..].iter().map(|&p| p == 161).collect() };
    let shown = digits(cell(&three, 10, 5));
    assert!(shown.contains(&true));
    assert!(digits(cell(&four, 10, 5)) == shown); // and it can be read there
}

#[test]
fn the_cursor_moves_and_stops() {
    let mut s = world(1);
    assert_eq!(cursor(&s), [(10, 5)]);
    keys(&mut s, b"hj");
    assert_eq!(cursor(&s), [(9, 6)]);
    keys(&mut s, &[UP, UP, RIGHT, DOWN, LEFT]);
    assert_eq!(cursor(&s), [(9, 5)]);
    keys(&mut s, b"unyb");
    assert_eq!(cursor(&s), [(9, 5)]);
    keys(&mut s, b"n");
    assert_eq!(cursor(&s), [(10, 6)]);
    keys(&mut s, b"hhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhh");
    assert_eq!(cursor(&s), [(0, 6)]);
    assert_eq!(
        row(&s, 20).trim_end_matches("Turn 1").trim(),
        "Unknown land"
    );
}

#[test]
fn a_map_that_scrolled_is_a_map_drawn_anew() {
    let mut s = world(1);
    for way in [
        &b"llllllllllll"[..],
        b"jjjjjjjj",
        b"hhhhhhhhhhhhhhhhhhhhhhh",
        b"kkkkkkkkkkkkkk",
        b"nnnnnnnnnnnn",
        b"yyyyyyyyyyyyyy",
    ] {
        keys(&mut s, way);
        assert_eq!(cursor(&s).len(), 1);
        let scrolled = map(&s);
        keys(&mut s, b"?");
        assert!(map(&s) != scrolled);
        keys(&mut s, b" ");
        s.frames(15);
        assert!(map(&s) == scrolled, "{}", String::from_utf8_lossy(way));
    }
}

#[test]
fn keys_are_answered_at_once() {
    for n in [1, 2] {
        let mut s = world(n);
        let mut took = |key: u8, wait: u32| {
            let from = s.cycles();
            s.press(key);
            s.frames(1);
            let cycles = s.cycles() - from;
            s.frames(wait);
            (cycles, char::from(key))
        };
        let ways = b"hjklyubnkkkkkkkkhhhhhhhhhhhhhjjjjjjjjjjjjjjjlllllllllllllllllllllllnnnnnnnyyyyyyyyyyyy";
        let cursor = ways.iter().map(|&key| took(key, 0)).max().unwrap();
        // A unit goes as far, and the map scrolls under it.
        let mut s = world(n + 10);
        keys(&mut s, b"w");
        s.frames(30);
        let ways = b"llllllllllllnnnnnjjjjjhhhhhhhhhhhhhhhhyyyyyyykkkkkuuuuubbbbbbbb";
        let mut led = (0, ' ');
        let mut drawn = 0;
        for &key in ways {
            let from = s.cycles();
            s.press(key);
            s.frames(1);
            led = led.max((s.cycles() - from, char::from(key)));
            if row(&s, 22).contains("y or n") {
                keys(&mut s, b"n");
            } else if n == 1 {
                // What is drawn is what a new picture has.
                let page = map(&s);
                keys(&mut s, b"?");
                until_key(&mut s);
                keys(&mut s, b" ");
                until_key(&mut s);
                assert!(map(&s) == page, "after {}", char::from(key));
                keys(&mut s, b"m");
                until_key(&mut s);
                drawn += 1;
            }
        }
        assert!(n != 1 || drawn > 50);
        println!("{n}: {cursor:?}, led {led:?}");
        // A tenth of a second, also when there are roads everywhere.
        assert!(cursor.0 < 102_300, "{cursor:?}");
        assert!(led.0 < 102_300, "{led:?}");
    }
}

#[test]
fn the_panel_tells_of_the_sector() {
    let mut s = world(1);
    assert!(row(&s, 20).starts_with("Your settlers"));
    keys(&mut s, b"k");
    assert!(row(&s, 20).starts_with("Hills, rich"), "{}", row(&s, 20));
    assert!(row(&s, 21).contains("4 work"), "{}", row(&s, 21));
    keys(&mut s, b"jlll");
    assert!(
        row(&s, 20).starts_with("Spearmen of the Tamur"),
        "{}",
        row(&s, 20)
    );
    let mut s = world(6);
    assert!(
        row(&s, 20).starts_with("Riverside, 4 citizens"),
        "{}",
        row(&s, 20)
    );
    assert!(row(&s, 24).contains("Return"));
    keys(&mut s, b"lll");
    assert!(row(&s, 23).contains("pottery"), "{}", row(&s, 23));
}

#[test]
fn settlers_found_a_city_by_key() {
    let mut s = world(1);
    keys(&mut s, b"kB");
    assert!(row(&s, 22).contains("no settlers"), "{}", row(&s, 22));
    keys(&mut s, b"jB");
    assert!(
        row(&s, 20).starts_with("Riverside, 1 citizen"),
        "{}",
        row(&s, 20)
    );
    assert!(row(&s, 22).contains("Riverside"), "{}", row(&s, 22));
}

#[test]
fn units_are_led_by_keys() {
    let mut s = world(1);
    keys(&mut s, b"m");
    keys(&mut s, b"b"); // water
    assert!(row(&s, 22).contains("water"), "{}", row(&s, 22));
    assert_eq!(cursor(&s), [(10, 5)]);
    keys(&mut s, b"h");
    assert_eq!(cursor(&s), [(9, 5)]);
    assert!(row(&s, 20).starts_with("Your settlers"));
    // It has no moves left, so the keys lead the cursor again.
    keys(&mut s, b"h");
    assert!(!row(&s, 20).starts_with("Your settlers"));
    // The next ones: chariots, then archers, who guard; the chariots skip.
    keys(&mut s, b"w");
    assert!(row(&s, 20).starts_with("Your chariots"), "{}", row(&s, 20));
    keys(&mut s, b"s");
    keys(&mut s, b"w");
    assert!(row(&s, 20).starts_with("Your archers"), "{}", row(&s, 20));
    keys(&mut s, b"g");
    keys(&mut s, b"w");
    assert!(row(&s, 22).contains("No unit"), "{}", row(&s, 22));
}

#[test]
fn an_attack_is_asked_first() {
    let mut s = world(1);
    keys(&mut s, b"w");
    for _ in 0..3 {
        if !row(&s, 20).starts_with("Your chariots") {
            keys(&mut s, b"w");
        }
    }
    keys(&mut s, b"l");
    assert_eq!(cursor(&s), [(12, 5)]);
    let before = map(&s);
    keys(&mut s, b"l");
    let asked = row(&s, 22);
    assert!(
        asked.contains("spearmen") && asked.contains("y or n"),
        "{asked}"
    );
    assert!(asked.contains("won") || asked.contains("lost") || asked.contains("open"));
    keys(&mut s, b"n");
    assert!(map(&s) == before);
    keys(&mut s, b"ly");
    until(&mut s, |s| row(s, 22).contains("have "));
    until_key(&mut s);
    assert!(
        row(&s, 22).contains("won") || row(&s, 22).contains("lost"),
        "{}",
        row(&s, 22)
    );
    assert!(map(&s) != before);
}

/// In cycles. A frame of the program takes none, so frames do not measure time.
const SECOND: u64 = 1_023_000;

/// The health that the bars of both show, in points.
fn bars(s: &Show) -> [usize; 2] {
    [(161, 163), (169, 162)].map(|(y, color)| {
        let from = y * 320 + 240;
        let page = s.page();
        page[from..from + 80]
            .iter()
            .filter(|&&p| p == color)
            .count()
            / 8
    })
}

/// World 1 with the question before an attack.
fn before_battle() -> Show {
    let mut s = world(1);
    for _ in 0..4 {
        if !row(&s, 20).starts_with("Your chariots") {
            keys(&mut s, b"w");
        }
    }
    keys(&mut s, b"ll");
    assert!(row(&s, 22).contains("y or n"), "{}", row(&s, 22));
    s
}

#[test]
fn a_battle_is_shown_round_by_round() {
    let mut s = before_battle();
    assert!(row(&s, 20).starts_with("For you: "), "{}", row(&s, 20));
    assert!(
        row(&s, 21).starts_with("For them: spears"),
        "{}",
        row(&s, 21)
    );
    assert!(
        row(&s, 22).starts_with("Attack spearmen? "),
        "{}",
        row(&s, 22)
    );
    s.press(b'y');
    let mut seen = vec![];
    let from = s.cycles();
    while !row(&s, 22).contains("have ") {
        s.frames(1);
        assert!(s.cycles() - from <= 3 * SECOND, "three seconds");
        if row(&s, 21).starts_with("Spearmen of the Tamur") && seen.last() != Some(&bars(&s)) {
            seen.push(bars(&s));
        }
    }
    assert!(seen.len() >= 6, "{seen:?}");
    let took = s.cycles() - from;
    assert!(took >= SECOND, "{took} cycles are too few to see it");
    assert!(
        seen.windows(2)
            .all(|w| w[1][0] <= w[0][0] && w[1][1] <= w[0][1]),
        "{seen:?}"
    );
    let last = seen.last().unwrap();
    assert!(last.contains(&0) && *last != [0, 0], "{seen:?}");
    assert_eq!(last[0] > 0, row(&s, 22).contains("have won"));
}

#[test]
fn who_wins_is_called_a_veteran() {
    let mut s = world(8);
    keys(&mut s, b"wly");
    until(&mut s, |s| row(s, 22).contains("have "));
    until_key(&mut s);
    assert!(
        row(&s, 22).contains("Your knights have won"),
        "{}",
        row(&s, 22)
    );
    keys(&mut s, b"\x1B");
    assert!(
        row(&s, 20).starts_with("Your veteran knights"),
        "{}",
        row(&s, 20)
    );
}

#[test]
fn a_key_skips_to_the_end_of_a_battle() {
    let mut s = before_battle();
    let at = cursor(&s);
    s.press(b'y');
    s.frames(20);
    assert!(!row(&s, 22).contains("have "));
    s.press(b'h');
    s.frames(12);
    assert!(row(&s, 22).contains("have "), "{}", row(&s, 22));
    until_key(&mut s);
    assert_eq!(cursor(&s), at); // the key did nothing else
}

/// What a sector of world 9 looks like, by its place on the map.
fn on_map(s: &Show, x: usize, y: usize) -> Vec<u8> {
    cell(s, x - 20, y - 15)
}

#[test]
fn roads_and_worked_land_are_shown() {
    let s = world(9);
    for x in 24..29 {
        assert!(on_map(&s, x, 16) != on_map(&s, x, 17), "{x}");
    }
    // A pixel of the road in the middle of each side: north, east, south, west.
    let light = 0x4a;
    let sides = |x, y| {
        let c = on_map(&s, x, y);
        [7, 7 * 16 + 15, 15 * 16 + 7, 7 * 16].map(|at| c[at] == light)
    };
    assert_eq!(sides(25, 21), [true; 4]);
    assert_eq!(sides(24, 21), [false, true, false, true]);
    assert_eq!(sides(23, 21), [false, true, false, false]);
    assert_eq!(sides(25, 19), [false, false, true, false]);
    // And in the corners, when nothing else joins them.
    let corners = |x, y| {
        let c = on_map(&s, x, y);
        [15, 255, 240, 0].map(|at| c[at] == light)
    };
    assert_eq!(corners(27, 21), [false, true, false, false]);
    assert_eq!(corners(28, 22), [false, false, false, true]);
    assert_eq!(corners(25, 21), [false; 4]);
    assert_eq!(corners(24, 21), [false; 4]);
}

#[test]
fn settlers_work_by_key() {
    let mut s = world(9);
    keys(&mut s, b"lO");
    assert!(row(&s, 22).contains("Only settlers"), "{}", row(&s, 22));
    keys(&mut s, b"hI");
    assert!(row(&s, 22).contains("farming"), "{}", row(&s, 22));
    keys(&mut s, b"O");
    assert!(row(&s, 22).contains("road"), "{}", row(&s, 22));
    assert!(
        row(&s, 20).starts_with("Your settlers: road, 2 turns"),
        "{}",
        row(&s, 20)
    );
    keys(&mut s, b"w");
    assert!(row(&s, 20).starts_with("Your archers"), "{}", row(&s, 20));
    keys(&mut s, &[ESC]);
    keys(&mut s, b"hhh");
    let before = on_map(&s, 30, 20);
    end_turn(&mut s);
    assert!(
        row(&s, 20).starts_with("Your settlers: road, 1 turn "),
        "{}",
        row(&s, 20)
    );
    assert!(on_map(&s, 30, 20) == before);
    end_turn(&mut s);
    assert!(row(&s, 20).starts_with("Your settlers  "));
    keys(&mut s, b"mhh");
    assert!(on_map(&s, 30, 20) != before); // they have left the road
    keys(&mut s, b"ll");
    assert!(row(&s, 20).starts_with("Grass, road"), "{}", row(&s, 20));
}

#[test]
fn who_is_hurt_rests_by_key() {
    let mut s = world(9);
    keys(&mut s, b"lll");
    assert!(row(&s, 21).contains("health 4/10"), "{}", row(&s, 21));
    assert!(row(&s, 24).contains("r rest"), "{}", row(&s, 24));
    keys(&mut s, b"r");
    assert!(
        row(&s, 20).starts_with("Your archers: resting"),
        "{}",
        row(&s, 20)
    );
    for health in ["6/10", "8/10", "10/10"] {
        end_turn(&mut s);
        assert!(row(&s, 21).contains(health), "{}", row(&s, 21));
    }
    assert!(row(&s, 20).starts_with("Your archers  "), "{}", row(&s, 20));
    keys(&mut s, b"r");
    assert!(row(&s, 22).contains("healthy"), "{}", row(&s, 22));
}

#[test]
fn a_unit_is_sent_by_key() {
    let mut s = world(9);
    keys(&mut s, b"lllG");
    assert!(row(&s, 22).starts_with("Where to?"), "{}", row(&s, 22));
    keys(&mut s, b"lln");
    keys(&mut s, &[ESC]);
    assert_eq!(cursor(&s), [(13, 5)]); // back at the unit
    keys(&mut s, b"Gnnnn");
    keys(&mut s, &[RETURN]);
    until_key(&mut s);
    assert_eq!(cursor(&s), [(14, 6)]);
    assert!(
        row(&s, 20).starts_with("Your archers: going"),
        "{}",
        row(&s, 20)
    );
    assert!(end_turn(&mut s).is_empty());
    assert!(end_turn(&mut s).is_empty());
    let news = end_turn(&mut s);
    assert_eq!(news, ["Your archers: they are there"]);
    keys(&mut s, b"w");
    keys(&mut s, b"w");
    assert!(row(&s, 21).contains("health"), "{}", row(&s, 21));
}

#[test]
fn a_city_has_a_page() {
    let mut s = world(6);
    keys(&mut s, &[RETURN]);
    until_key(&mut s);
    let page = |s: &Show| (0..25).map(|y| row(s, y)).collect::<Vec<_>>();
    let first = page(&s);
    assert!(first[0].starts_with("Riverside"), "{first:?}");
    assert!(first.iter().any(|l| l.contains("spearmen")));
    assert!(first[1].ends_with("of 24"), "{}", first[1]);
    assert!(!first.iter().any(|l| l.contains("archers")));
    let number = |line: &str| -> i32 {
        let digits: String = line
            .chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(char::is_ascii_digit)
            .collect();
        digits.parse().unwrap()
    };
    keys(&mut s, b"W");
    until_key(&mut s);
    let work = page(&s);
    keys(&mut s, b"F");
    until_key(&mut s);
    let food = page(&s);
    assert!(work[4].contains("work") && food[4].contains("food"));
    assert!(number(&food[1]) >= number(&work[1]), "{food:?} {work:?}");
    assert!(number(&work[2]) >= number(&food[2]));
    let line = food.iter().find(|l| l.contains("spearmen")).unwrap();
    let letter = line.trim_start().as_bytes()[0];
    keys(&mut s, &[letter]);
    until_key(&mut s);
    assert!(row(&s, 6).contains("spearmen"), "{}", row(&s, 6));
    keys(&mut s, b"c"); // archers are not known
    until_key(&mut s);
    assert!(row(&s, 6).contains("spearmen"));
    keys(&mut s, &[ESC]);
    until_key(&mut s);
    assert_eq!(cursor(&s), [(10, 5)]);
}

#[test]
fn the_tree_tells_what_is_needed() {
    let mut s = world(6);
    keys(&mut s, b"T");
    until_key(&mut s);
    assert!((1..21).any(|y| row(&s, y).contains("steam engine")));
    for _ in 0..20 {
        if row(&s, 21).contains("Gunpowder") {
            break;
        }
        keys(&mut s, b"j");
    }
    assert!(
        row(&s, 21).contains("paper") && row(&s, 21).contains("stirrup"),
        "{}",
        row(&s, 21)
    );
    assert!(row(&s, 22).contains("musketeers"), "{}", row(&s, 22));
    keys(&mut s, b"jjj");
    assert_eq!(row(&s, 23), "Who makes it first has won");
    keys(&mut s, b"kkk");
    // What each one gives fits in the line.
    for _ in 0..20 {
        assert!(row(&s, 22).len() < 40, "{}", row(&s, 22));
        keys(&mut s, b"k");
    }
    assert!(
        row(&s, 22).starts_with("Cities can build archers"),
        "{}",
        row(&s, 22)
    );
    keys(&mut s, b"j");
    assert_eq!(row(&s, 22), "Grass gives 1 food more");
    assert_eq!(row(&s, 23), "Settlers can make fields");
    keys(&mut s, b"jjjjjjjjjjjjjjj");
    assert!(row(&s, 21).contains("Gunpowder"), "{}", row(&s, 21));
    keys(&mut s, &[RETURN]); // not possible yet
    assert!(row(&s, 0).contains("iscover"));
    for _ in 0..20 {
        keys(&mut s, b"k");
    }
    assert!(row(&s, 21).contains("Archery"));
    keys(&mut s, &[RETURN]);
    until_key(&mut s);
    assert!(row(&s, 23).contains("archery"), "{}", row(&s, 23));
}

#[test]
fn a_turn_brings_news() {
    let mut s = world(6);
    s.press(b'E');
    let lines = seen(&mut s);
    assert!(
        lines.iter().any(|l| l == "The Tamur are thinking ..."),
        "{lines:?}"
    );
    until_key(&mut s);
    let mut told = Vec::new();
    while row(&s, 24).starts_with("Any key") && told.len() < 40 {
        told.push([20, 21, 22].map(|y| row(&s, y)));
        keys(&mut s, b" ");
        until_key(&mut s);
    }
    assert!(
        told.iter()
            .any(|t| t[2].contains("Riverside has built warriors")),
        "{told:?}"
    );
    let last = told.last().unwrap();
    assert!(
        last[0] == "You have discovered pottery" && last[1].contains("Clay"),
        "{told:?}"
    );
    // Then the tree asks for the next one.
    assert!(row(&s, 0).contains("iscover"));
    keys(&mut s, &[ESC]);
    until_key(&mut s);
    assert!(row(&s, 20).ends_with("Turn 2"), "{}", row(&s, 20));
}

#[test]
fn a_full_world_takes_no_more_than_10_seconds() {
    let mut s = world(2);
    let from = s.cycles();
    s.press(b'E');
    s.frames(1);
    until(&mut s, |s| !row(s, 24).is_empty());
    let took = s.cycles() - from;
    println!("{took} cycles");
    assert!(took < 10 * HZ, "{took} cycles");
}

#[test]
fn the_last_city_of_the_rival_wins() {
    let mut s = world(3);
    keys(&mut s, b":w\r");
    until_key(&mut s);
    assert_eq!(saves(&s).saves.unwrap().len(), 1);
    keys(&mut s, b"wl");
    until_key(&mut s);
    end_turn(&mut s);
    assert!((0..25).any(|y| row(&s, y).contains("You have won")));
    assert!((0..25).any(|y| row(&s, y).contains("points")));
    assert_eq!(saves(&s).saves.unwrap().len(), 0); // a game that is over cannot go on
    s.press(b' ');
    s.finish();
}

#[test]
fn games_can_be_lost() {
    for (n, why) in [(4, "steam engine"), (7, "no city"), (5, "200 turns")] {
        let mut s = world(n);
        end_turn(&mut s);
        let page: Vec<String> = (0..25).map(|y| row(&s, y)).collect();
        assert!(page.iter().any(|l| l.contains(why)), "{n}: {page:?}");
        assert_eq!(
            page.iter().filter(|l| l.contains("points,")).count(),
            4,
            "{page:?}"
        );
        let lost = page.iter().any(|l| l.contains("The Tamur have won"));
        assert!(lost || n == 5, "{page:?}");
    }
}

/// What was saved, and a way to start with it again.
fn saves(s: &Show) -> Disc {
    Disc {
        saves: s.disc.borrow().saves.clone(),
        ..disc()
    }
}

#[test]
fn commands_leave_or_do_not() {
    let mut s = world(1);
    keys(&mut s, b":z\r");
    assert_eq!(row(&s, 22), "There is no command :z");
    keys(&mut s, b"B:q\r");
    assert!(row(&s, 22).contains("not saved"), "{}", row(&s, 22));
    keys(&mut s, b":q!");
    s.press(RETURN);
    s.finish();
    s.left_the_shell_alone();
    let mut s = world(1);
    keys(&mut s, b":q");
    s.press(RETURN); // nothing has changed
    s.finish();
}

#[test]
fn a_saved_game_goes_on_as_if_it_had_not_been_left() {
    let mut s = started(disc());
    keys(&mut s, b"B");
    end_turn(&mut s);
    keys(&mut s, b":w\r");
    until_key(&mut s);
    assert_eq!(row(&s, 22), "The game is saved");
    let mut t = started(saves(&s));
    assert!(
        row(&t, 24).starts_with("Go on with the saved game?"),
        "{}",
        row(&t, 24)
    );
    t.press(b'y');
    t.frames(40);
    until_key(&mut t);
    for _ in 0..12 {
        keys(&mut s, b"h");
        keys(&mut t, b"h");
        assert!(map(&s) == map(&t));
        assert_eq!(row(&s, 20), row(&t, 20));
        assert_eq!(end_turn(&mut s), end_turn(&mut t));
    }
    keys(&mut s, b":wq");
    s.press(RETURN);
    s.finish();
    keys(&mut t, b":wq");
    t.press(RETURN);
    t.finish();
    assert!(saves(&s).saves == saves(&t).saves);
    // No is a new game.
    let mut t = started(saves(&s));
    t.press(b'n');
    t.frames(5);
    until(&mut t, |t| row(t, 24).contains("B found"));
    assert!(row(&t, 20).ends_with("Turn 1"));
}

/// Roads, work that is half done, and a unit on its way.
#[test]
fn a_saved_game_keeps_roads_and_orders() {
    let mut s = world(9);
    keys(&mut s, b"OlllGnnnn");
    keys(&mut s, &[RETURN]);
    until_key(&mut s);
    end_turn(&mut s);
    keys(&mut s, b":w\r");
    until_key(&mut s);
    assert_eq!(row(&s, 22), "The game is saved");
    let mut t = started(saves(&s));
    t.press(b'y');
    t.frames(40);
    until_key(&mut t);
    for _ in 0..3 {
        assert_eq!(end_turn(&mut s), end_turn(&mut t));
        let drawn = |s: &mut Show| {
            keys(s, b"?");
            until_key(s);
            keys(s, b" ");
            until_key(s);
            keys(s, b"w");
            until_key(s);
            (cursor(s), map(s))
        };
        assert!(drawn(&mut s) == drawn(&mut t));
    }
}

#[test]
fn a_damaged_game_is_refused() {
    let mut s = started(disc());
    keys(&mut s, b":w\r");
    until_key(&mut s);
    let good = saves(&s).saves.unwrap()[GAME].clone();
    let with = |data: Vec<u8>| {
        let mut disc = disc();
        disc.saves.as_mut().unwrap().insert(GAME.to_vec(), data);
        started(disc)
    };
    let asked = |s: &Show| row(s, 24).starts_with("Go on");
    assert!(asked(&with(good.clone())));
    let mut changed = good.clone();
    changed[5000] ^= 4;
    let mut other = good.clone();
    other[2] = b'9';
    let mut longer = good.clone();
    longer.push(0);
    let half = good[..good.len() / 2].to_vec();
    thread::scope(|scope| {
        for bad in [half, changed, other, longer, Vec::new()] {
            scope.spawn(|| {
                let s = with(bad);
                assert!(!asked(&s));
                assert_eq!(row(&s, 22), "The saved game cannot be used");
                assert!(row(&s, 20).ends_with("Turn 1"));
            });
        }
    });
}

#[test]
fn a_full_disk_leaves_the_older_game() {
    let mut s = started(disc());
    keys(&mut s, b":w\r");
    until_key(&mut s);
    let old = saves(&s).saves;
    keys(&mut s, b"B");
    for room in [0, 3000, 11_000] {
        s.disc.borrow_mut().room = room;
        keys(&mut s, b":w\r");
        until_key(&mut s);
        assert_eq!(row(&s, 22), "The game cannot be saved", "{room}");
        assert!(saves(&s).saves == old, "{room}");
    }
    s.disc.borrow_mut().room = usize::MAX;
    keys(&mut s, b":w\r");
    until_key(&mut s);
    assert_eq!(row(&s, 22), "The game is saved");
    assert!(saves(&s).saves != old);
    s.disc.borrow_mut().saves = None;
    keys(&mut s, b":wq\r");
    until_key(&mut s);
    assert_eq!(row(&s, 22), "The game cannot be saved");
}

#[test]
fn help_has_the_keys() {
    let mut s = world(1);
    let before = map(&s);
    keys(&mut s, b"?");
    until_key(&mut s);
    let page: String = (0..25).map(|y| row(&s, y) + "\n").collect();
    for key in [
        "h j k l y u b n",
        "m ",
        "w ",
        "s ",
        "g ",
        "r ",
        "G ",
        "O ",
        "I ",
        "B ",
        "Return",
        "T ",
        "E ",
        ":w :q :wq :q!",
    ] {
        assert!(page.contains(key), "{key}: {page}");
    }
    keys(&mut s, b"x");
    until_key(&mut s);
    assert!(map(&s) == before);
}

#[test]
fn the_shell_gets_its_colors_back() {
    let w = Workshop::with_source(
        "#define main game\n#include \"ages.c\"\n#undef main\n\
         int main(int argc, char* argv[])\n{\nk_setcol(0x2E);\nreturn game(argc, argv);\n}\n",
    );
    w.root.copy("examples/bin/ages.c", "bin/ages.c");
    let mut s = Show::image(&w.build("").image(), EVENING, disc());
    let colors: Vec<_> = (0..16).map(|slot| s.color(slot)).collect();
    until_ready(&mut s);
    keys(&mut s, b":q!");
    s.press(RETURN);
    s.finish();
    assert!(s.text().trim().is_empty());
    let ink = &s.m.cpu.bus.text()[0x0b80..0x1300];
    assert!(ink.iter().all(|&i| i == 0x2e));
    assert_eq!(
        colors,
        (0..16).map(|slot| s.color(slot)).collect::<Vec<_>>()
    );
}
