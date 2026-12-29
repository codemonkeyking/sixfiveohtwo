//! The Lunar New Year card, examples/bin/lunar.c (ADR 0167).

use std::collections::HashSet;
use std::thread;

use six_computer::rtc::LocalTime;
use six_computer::timer::TMR_CTL;
use six_examples::*;
use six_soundtest::Note;

/// A tune as note:length, how many ticks a unit of length takes, and how often it
/// is played.
struct Tune {
    title: &'static str,
    tempo: u64,
    rounds: usize,
    notes: &'static str,
}

const TUNES: [Tune; 5] = [
    Tune {
        title: "Fengyang Flower Drum",
        tempo: 7,
        rounds: 2,
        notes: "
            A#4:2 G4:2 F4:2 G4:2 A#4:8 G4:2 A#4:2 C5:2 D#5:2 A#4:8 A#4:2 A#4:4 D#5:2
            C5:4 A#4:2 G4:2 F4:2 A#4:2 G4:2 F4:2 D#4:8 D#4:2 D#4:4 C4:2 A#4:4 A#4:2
            G4:2 F4:2 F4:2 F4:2 G4:2 A#4:8 A#4:2 A#4:4 D#5:2 C5:4 A#4:2 G4:2 F4:2
            A#4:2 G4:2 F4:2 D#4:8 A#4:4 A#4:1 G4:1 F4:2 D#4:2 F4:2 G4:2 A#4:2 F4:2
            D#4:2 C4:2 F4:2 D#4:8 A#4:4 G4:2 F4:2 D#4:2 C4:2 D#4:4 A#4:4 G4:2 F4:2
            D#4:2 C4:2 D#4:4 A#4:4 G4:2 R:2 A#4:4 G4:2 R:2 A#4:2 D#4:2 A#4:2 D#4:2
            D#4:2 C4:2 D#4:4 D#4:2 D#4:2 D#4:2 C4:2 D#4:8
        ",
    },
    Tune {
        title: "Bai Xinnian",
        tempo: 8,
        rounds: 2,
        notes: "
            D5:2 D5:1 F5:1 D5:2 A4:2 D5:2 D5:1 F5:1 D5:2 A4:2 C5:2 A4:2 C5:2
            D5:2 A4:8 C5:2 F4:2 G4:4 C5:2 A4:2 G4:4 C5:2 A4:2 G4:2 F4:2 D4:8
            D5:2 A4:2 C5:4 A4:2 C5:2 A4:4 C5:2 A4:2 G4:2 G4:2 A4:8 G4:2 A4:2
            G4:2 D4:2 A4:2 G4:2 A4:4 C5:2 A4:2 G4:2 F4:2 D4:8
        ",
    },
    Tune {
        title: "Mo Li Hua",
        tempo: 21,
        rounds: 1,
        notes: "
            A4:2 A4:1 C5:1 D5:1 F5:1 D5:1 F5:1 C5:2 C5:1 D5:1 C5:4 A4:2 A4:1
            C5:1 D5:1 F5:1 D5:1 F5:1 C5:2 C5:1 D5:1 C5:4 C5:2 C5:2 C5:2 A4:1
            C5:1 D5:2 D5:2 C5:4 A4:2 G4:1 A4:1 C5:2 A4:1 G4:1 F4:2 F4:1 G4:1
            F4:4 A4:1 G4:1 F4:1 A4:1 G4:3 A4:1 C5:2 D5:1 F5:1 C5:4 G4:2 A4:1
            C5:1 G4:1 A4:1 F4:1 D4:1 C5:4 D4:2 D4:1 F4:1 G4:3 A4:1 F4:1 G4:1
            F4:1 D4:1 C4:4 D4:2 D4:1 F4:1 G4:3 A4:1 F4:1 G4:1 F4:1 D4:1 F4:4
        ",
    },
    Tune {
        title: "Ying Xinnian",
        tempo: 7,
        rounds: 2,
        notes: "
            G4:2 E5:2 D5:2 D5:1 E5:1 C5:2 C5:1 D5:1 A4:2 G4:2 A4:2 D5:2 C5:1
            D5:1 C5:1 A4:1 G4:3 E4:1 G4:4 D5:2 C5:1 D5:1 E5:2 G5:1 E5:1 D5:2
            D5:2 D5:2 C5:1 A4:1 D5:1 C5:1 A4:2 G4:3 E4:1 G4:4 A4:2 D5:2 C5:4
            A4:2 D5:2 C5:4 E4:1 G4:1 E4:1 G4:1 A4:1 G4:1 A4:1 C5:1 G4:2 G4:1
            E4:1 G4:4 E5:3 C5:1 D5:2 C5:2 C5:2 E4:4 D4:1 E4:1 G4:1 E4:1 E4:1
            D4:1 C4:4 G4:3 E4:1 E5:3 D5:1 C5:2 A4:2 G4:4 E5:3 C5:1 D5:2 C5:2
            C5:2 E4:4 D4:1 E4:1 G4:1 E4:1 E4:1 D4:1 C4:4
        ",
    },
    Tune {
        title: "Zizhu Diao",
        tempo: 5,
        rounds: 1,
        notes: "
            G4:6 A4:2 C5:4 D5:4 A4:4 G4:4 E4:8 G4:4 D4:4 E4:4 G4:4 G4:4 C4:12
            E4:4 G4:4 E4:4 G4:4 D4:2 E4:2 D4:2 C4:2 C4:8 C4:4 G3:12 D5:4 D5:2
            C5:2 A4:2 G4:2 E4:4 G4:16 E4:3 G4:1 E4:2 G4:2 A4:2 G4:2 A4:2 C5:2
            G4:16 G4:6 A4:2 C5:4 D5:4 A4:4 G4:4 G4:2 E4:2 D4:4 G4:4 D4:4 E4:4
            G4:4 G4:4 C4:12 C4:6 A3:2 G4:4 G4:2 E4:2 D4:2 E4:2 D4:2 C4:2 D4:8
            E4:4 E4:2 G4:2 G4:4 A3:4 C4:6 D4:2 B3:2 A3:2 G3:4 A3:16 C4:6 A3:2
            G4:4 G4:2 E4:2 D4:2 E4:2 D4:2 C4:2 D4:8 A4:4 C5:4 A4:2 C5:6 D5:8
            C5:4 C5:2 G4:2 A4:4 D5:4 D5:2 C5:2 A4:4 G4:16
        ",
    },
];

/// The slots of the palette that the pictures are made of.
const GOLD: u8 = 22;
const RED: u8 = 23;

/// The period of a note such as F#4 in cycles.
fn period(name: &str) -> f64 {
    let (name, octave) = name.split_at(name.len() - 1);
    let names = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let step = names.iter().position(|n| *n == name).unwrap() as f64;
    let octave: f64 = octave.parse().unwrap();
    let hertz = 440.0 * 2_f64.powf((step - 9.0) / 12.0 + octave - 4.0);
    HZ as f64 / hertz
}

/// Takes a tune from the front of what was heard, and checks each note's pitch
/// and time.
fn check(tune: &Tune, heard: &mut &[Note]) {
    let title = tune.title;
    let begin = heard[0].start;
    let mut units = 0;
    for (i, note) in tune.notes.split_whitespace().cycle().enumerate() {
        if i == tune.notes.split_whitespace().count() * tune.rounds {
            break;
        }
        let (name, length) = note.split_once(':').unwrap();
        if name != "R" {
            let (first, rest) = heard.split_first().unwrap();
            *heard = rest;
            let off = f64::from(first.period) / period(name) - 1.0;
            assert!(
                off.abs() < 0.01,
                "{title}, note {i}: {name} is {off:+.3} off"
            );
            let late = first.start as i64 - (begin + units * tune.tempo * JIFFY) as i64;
            let most = JIFFY as i64 / 3;
            assert!(late.abs() < most, "{title}, note {i}: {late} cycles late");
        }
        units += length.parse::<u64>().unwrap();
    }
}

/// The whole show: the doors open, the tunes play in turn, and the doors close.
#[test]
fn the_card_plays_its_tunes() {
    let mut s = Show::new("lunar.c");
    let door = s.page().to_vec();
    let red = door.iter().filter(|&&b| b == RED).count();
    assert!(red > 32000, "the doors have {red} red pixels");
    let (mut last, mut slow, mut passes) = (0, 0, 0);
    let mut open = false;
    while s.frame() {
        // The couplet is there when the doors have left.
        let banner = s.page()[25 * 320 + 10] == GOLD && s.page()[25 * 320 + 290] == GOLD;
        if banner && open {
            passes += 1;
            let ticks = (s.cycles() - last) / JIFFY;
            assert!(ticks <= 6, "a pass takes {ticks} ticks");
            slow += u32::from(ticks > 4);
        }
        (open, last) = (banner, s.cycles());
    }
    assert!(s.page() == door, "the doors are not closed");
    assert!(passes > 3000 && slow < passes / 50, "{slow} of {passes}");
    assert_eq!((s.load(TMR_CTL), s.memory(0x28)), (0, 0));
    let ears = s.ears.borrow();
    assert_eq!(ears.notes.on, [false; 3]);
    let [melody, plucked, drums] = &ears.notes.notes;
    let mut heard = &melody[..];
    for tune in &TUNES {
        check(tune, &mut heard);
    }
    assert!(heard.is_empty(), "{} notes too many", heard.len());
    assert!(plucked.len() > 300 && drums.len() > 300);
}

/// What the card shows: a goat of gold on red, fireworks that light up, and a
/// dragon in the lower rows that comes and goes on both sides.
#[test]
fn the_square_is_alive() {
    let mut s = Show::new("lunar.c");
    while s.page()[25 * 320 + 10] != GOLD {
        s.frames(1);
    }
    s.frames(20);
    let gold = |s: &Show| {
        let rows = s.page()[60 * 320..110 * 320].chunks(320);
        let count = rows.flat_map(|row| &row[125..200]).filter(|&&b| b == GOLD);
        count.count()
    };
    assert!((1000..2600).contains(&gold(&s)), "{}", gold(&s));
    let still = s.page_2().to_vec();
    let (mut lit, mut left, mut right) = (0, 0, 0);
    for _ in 0..400 {
        s.frames(1);
        lit += u32::from((32..64).any(|slot| s.level(slot) > 600));
        let moved = |x: usize| (150..190).any(|y| s.page()[y * 320 + x] != still[y * 320 + x]);
        left += u32::from(moved(20));
        right += u32::from(moved(300));
    }
    assert!(s.page_2() == still, "something was drawn on the clean page");
    assert!(lit > 40, "fireworks in {lit} passes");
    assert!(left > 40 && right > 40, "{left} {right}");
}

/// The disc with the animal on the clean page, row by row.
fn disc(page: &[u8]) -> Vec<u8> {
    let rows = page[31 * 320..138 * 320].chunks(320);
    rows.flat_map(|row| &row[107..214]).copied().collect()
}

/// The goat of 2027 is the one that the first card had.
#[test]
fn the_goat_stays_as_it_was() {
    let mut s = Show::new("lunar.c");
    s.ready();
    let hash = disc(s.page_2())
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, &b| {
            (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    assert_eq!(hash, 0xfbc1_fd31_063a_8b08, "{hash:#x}");
}

/// The card at its first frame, for what is typed after its name.
fn card(args: &str) -> Show {
    let mut s = Show::with_args(&image(&bin("lunar.c")), EVENING, Disc::default(), args);
    s.ready();
    s
}

/// The place in the couplet that has the character of the animal.
fn is_sign(x: usize, y: usize) -> bool {
    (7..36).contains(&x) && (28..56).contains(&y)
}

/// Each animal has a picture and a character of its own, and nothing else below
/// the greeting changes with the year.
#[test]
fn twelve_years_have_twelve_animals() {
    let cards: Vec<_> = (2026..2038)
        .map(|year| thread::spawn(move || card(&year.to_string()).page_2().to_vec()))
        .collect();
    let (mut discs, mut signs, mut rest) = (HashSet::new(), HashSet::new(), HashSet::new());
    for (i, page) in cards.into_iter().enumerate() {
        let mut page = page.join().unwrap();
        let animal = disc(&page);
        let gold = animal.iter().filter(|&&b| b == GOLD).count();
        assert!((1500..5000).contains(&gold), "animal {i} has {gold}");
        discs.insert(animal);
        let mut sign = Vec::new();
        for y in 0..200 {
            for x in 0..320 {
                let b = &mut page[y * 320 + x];
                if is_sign(x, y) {
                    sign.push(*b);
                }
                let in_disc = {
                    let (dx, dy) = (x as i32 - 160, y as i32 - 84);
                    dx * dx + dy * dy < 54 * 54
                };
                if y < 22 || in_disc || is_sign(x, y) {
                    *b = 0;
                }
            }
        }
        signs.insert(sign);
        rest.insert(page);
    }
    assert_eq!((discs.len(), signs.len(), rest.len()), (12, 12, 1));
}

/// Without an argument the clock chooses, and with one it does not matter.
#[test]
fn the_clock_or_an_argument_chooses() {
    let after_the_festival = LocalTime {
        year: 2027,
        month: 2,
        day: 21,
        ..EVENING
    };
    let mut later = Show::image(&image(&bin("lunar.c")), after_the_festival, Disc::default());
    later.ready();
    let goat = card("");
    assert!(goat.page_2() == card("2027").page_2());
    assert!(later.page_2() == card("2028").page_2());
    assert!(goat.page_2() != later.page_2());
}

#[test]
fn an_unknown_year_is_an_error() {
    let mut w = Workshop::new(&repository().join("examples/bin/lunar.c")).build("");
    for (args, want) in [
        ("2061", "lunar: 2061 is not a year from 2026 to 2060"),
        ("2025", "lunar: 2025 is not a year from 2026 to 2060"),
        ("goat", "lunar: goat is not a year from 2026 to 2060"),
        ("2030 2031", "lunar: 2031"),
    ] {
        let out = w.enter(&format!("./prog {args}"));
        assert!(out.contains(want), "{args}: {out}");
        // The status is not 0, so the shell goes to lib and back.
        let out = w.enter(&format!("./prog {args} || cd lib"));
        assert!(out.ends_with("/lib$ "), "{out}");
        w.enter("cd ..");
    }
}

/// Past the table the clock's year is the one that is not known, and nothing is
/// drawn or played.
#[test]
fn the_table_ends() {
    let last = LocalTime {
        year: 2060,
        ..EVENING
    };
    let mut s = Show::image(&image(&bin("lunar.c")), last, Disc::default());
    s.finish();
    let text = s.text();
    assert!(text.contains("lunar: 2061 is not a year"), "{text}");
    assert!(s.page().iter().all(|&b| b == 0));
    assert_eq!(s.load(TMR_CTL), 0);
    assert!(s.ears.borrow().notes.notes.iter().all(Vec::is_empty));
}

#[test]
fn a_key_ends_it() {
    let mut s = Show::new("lunar.c");
    // At the doors, and in the middle of a tune.
    for frames in [20, 300] {
        s.ready();
        s.frames(frames);
        s.press(b'x');
        let pressed = s.cycles();
        s.finish();
        assert!(s.cycles() - pressed < 8 * JIFFY);
        assert_eq!((s.load(TMR_CTL), s.memory(0x27), s.memory(0x28)), (0, 0, 0));
        assert_eq!(s.ears.borrow().notes.on, [false; 3]);
        s = Show::new("lunar.c");
    }
}
