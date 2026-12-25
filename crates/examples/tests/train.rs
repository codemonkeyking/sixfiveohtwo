//! What moves in examples/bin/xmas.c: the music, the train, and Santa.

mod common;

use std::cell::Cell;
use std::collections::HashSet;
use std::f64::consts::TAU;
use std::fs;
use std::io::{Cursor, Read};
use std::rc::Rc;
use std::thread;

use common::*;
use six_computer::mm::{MM_CMD, MM_COPY, MM_DBANK, MM_DST};
use six_computer::sound::{SMP_CTL, snd};
use six_computer::timer::{TMR_CNT, TMR_STAT};
use six_examples::*;
use six_sound::{Mp3, REG_ROOM, SAMPLE_BUSY};
use six_soundtest::WavFile;

#[test]
fn a_key_quits() {
    Show::new("xmas.c").quits();
}

/// The last row that the curtain covers from side to side, or -1.
fn covered(page: &[u8]) -> i32 {
    let full = |row: &[u8]| row.iter().all(|&v| is_curtain(v));
    page.chunks(320).take_while(|row| full(row)).count() as i32 - 1
}

#[test]
fn every_song_plays_in_time() {
    let mut s = Show::new("xmas.c");
    s.ready();
    // Each pass wakes at a tick and must be done before the next one.
    let woke = Rc::new(Cell::new(0));
    let log = woke.clone();
    s.watch = Some(Box::new(move |cpu, addr, _| {
        if addr == TMR_STAT {
            log.set(cpu.core.cycles);
        }
    }));
    let (mut falls, mut shut, mut shut_at) = (false, 0, None);
    s.frame();
    let (mut edge, mut ticks) = (covered(s.page()), s.load(TMR_CNT));
    let mut mode = 1;
    while s.frame() {
        let took = s.cycles() - woke.get();
        let played = s.ears.borrow().notes.notes[0].len();
        assert!(
            took < JIFFY,
            "a pass took {took} cycles after note {played}"
        );
        let now = s.load(TMR_CNT);
        assert_eq!(now, ticks.wrapping_add(1), "after note {played}");
        (ticks, mode) = (now, s.memory(0x28));
        let was = edge;
        edge = covered(s.page());
        if edge > was {
            assert!(
                falls || !s.sounds(0),
                "the curtain comes down during a song"
            );
            falls = true;
        }
        assert!(
            !falls || edge >= was,
            "the curtain goes from row {was} back to {edge}"
        );
        if falls && edge == 199 {
            shut += 1;
            shut_at.get_or_insert(s.cycles());
        }
    }
    assert_eq!((mode, s.memory(0x28)), (1, 0));
    let ears = s.ears.borrow();
    let [melody, harmony, _] = &ears.notes.notes;
    let after = (shut_at.unwrap() - melody.last().unwrap().end) as f64 / HZ as f64;
    assert!(
        shut >= 20 && (2.0..=5.0).contains(&after),
        "shut {after:.1} s after, for {shut}"
    );
    assert_eq!(play_all(melody, harmony).len(), 20);

    // At the same time of day carols plays the same songs the same way.
    let mut carols = Show::new("carols.c");
    carols.finish();
    let carols = carols.ears.borrow();
    for (a, b) in carols.notes.notes.iter().zip([melody, harmony]) {
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(b) {
            assert!(
                a.period == b.period && near(a.end - a.start, b.end - b.start),
                "{a:?} {b:?}"
            );
        }
    }
}

/// The train runs left to right: locomotive, tender, three flatcars, caboose.
#[test]
fn the_train_carries_the_gifts() {
    let mut s = opened();
    arrive(&mut s);
    let page = s.page();
    let (_, tree_bottom, _) = place(page, EDGE);
    let (deck, _, _) = place(page, WOOD);
    assert!(deck > tree_bottom);
    let cars = runs(page, deck, WOOD, 30);
    assert_eq!(cars.len(), 3, "{cars:?}");
    // Every gift stands on a car, and every car has one.
    let gifts = (0..page.len()).filter(|&i| (GIFT..GIFT + 3).contains(&page[i]));
    let loaded: HashSet<_> = gifts
        .map(|i| {
            assert!(i / 320 < deck);
            cars.iter()
                .position(|car| (car.0..=car.1).contains(&(i % 320)))
                .expect("on a car")
        })
        .collect();
    assert_eq!(loaded.len(), 3);
    let red = |from, to| {
        let below = rows(page, tree_bottom + 1, 199).chunks(320);
        below
            .flat_map(|row| &row[from..to])
            .filter(|&&v| v == RED)
            .count()
    };
    assert!(red(0, cars[0].0) >= 100 && red(cars[2].1 + 1, 320) >= 300);
    assert_eq!(red(cars[0].0, cars[2].1), 0);
    let (iron, _, _) = place(page, IRON);
    let smoke = (0..page.len()).filter(|&i| is_smoke(page[i]));
    let astray = smoke
        .filter(|i| i / 320 >= iron || i % 320 >= cars[0].0)
        .count();
    assert_eq!(astray, 0);
}

/// The train leaves on the left, comes back on the right and passes its first
/// place again, and nothing it or its smoke covered is left changed.
#[test]
fn the_train_drives_round_and_round() {
    let mut s = opened();
    let scene = s.page().to_vec();
    s.frames(60 * 75);
    arrive(&mut s);
    let station = band(s.page()).to_vec();
    let (deck, _, _) = place(s.page(), WOOD);
    let first_car = |s: &Show| runs(s.page(), deck, WOOD, 30)[0].0;
    let start = first_car(&s);
    s.frames(60);
    let moved = start - first_car(&s);
    assert!((25..=35).contains(&moved), "{moved} columns in a second");
    let (mut gone, mut back) = (0, 0);
    for f in 0..60 * 60 {
        s.frames(1);
        if f % 10 == 0 {
            assert_eq!(difference(&scene, s.page()), None, "frame {f}");
        }
        let band = band(s.page());
        if gone == back && band.iter().all(|&v| v == SNOW) {
            gone += 1;
        }
        if gone > back && *band == station {
            back += 1;
        }
    }
    assert!(back >= 2, "it left {gone} times and came back {back} times");
}

/// The column of the locomotive's front in the train's picture.
const FRONT: i32 = 7;

/// The train starts from a stop with its locomotive and tender in view, gains
/// speed all the way, and has the locomotive at the left edge after a minute.
/// From its second pass on it keeps one speed. Each step is one column and one
/// memory-manager command, and the page is the one a copy for each row would
/// leave.
#[test]
fn the_train_pulls_in_slowly() {
    let mut s = Show::new("xmas.c");
    s.ready();
    let start = s.cycles();
    open(&mut s);
    let mut want = band(s.page()).to_vec();
    let commands = Rc::new(Cell::new(0));
    let count = commands.clone();
    s.watch = Some(Box::new(move |cpu, addr, value| {
        if addr == MM_CMD && value >= MM_COPY {
            let [low, high, bank] = [MM_DST, MM_DST + 1, MM_DBANK].map(|addr| cpu.load(addr));
            let row = usize::from(u16::from_le_bytes([low, high])) / 320;
            if bank == 2 && (BAND_TOP..=BAND_BOTTOM).contains(&row) {
                count.set(count.get() + 1);
            }
        }
    }));
    let wide = TRAIN_WIDE as i32;
    let mut left = 214;
    let mut moved = vec![0; 130]; // columns in each second
    let mut again = None; // the second of the second pass's first column
    let mut minute = false;
    loop {
        let second = ((s.cycles() - start) / (60 * JIFFY)) as usize;
        if second >= moved.len() {
            break;
        }
        if second == 60 && !minute {
            minute = true;
            assert!(
                (left + FRONT).abs() <= 10,
                "at column {} after a minute",
                left + FRONT
            );
        }
        let before = commands.get();
        s.frames(1);
        let steps = commands.get() - before;
        assert!(steps <= 1, "second {second}: {steps} commands");
        // The two places where all of it is off the page need no copy.
        if steps == 1 {
            left -= 1;
            if left <= -wide {
                left = 319;
                again.get_or_insert(second);
            }
            moved[second] += 1;
            for (row, picture) in want.chunks_mut(320).zip(band(s.page_2()).chunks(320)) {
                for x in left.max(0)..(left + wide).min(320) {
                    row[x as usize] = picture[(x - left) as usize];
                }
            }
        }
        assert!(
            *band(s.page()) == want,
            "second {second}: the train at column {left}"
        );
    }
    let again = again.unwrap();
    let sum = |from: usize, to: usize| moved[from..to].iter().sum::<i32>();
    for from in (10..70).step_by(10) {
        assert!(sum(from, from + 10) > sum(from - 10, from), "{moved:?}");
    }
    assert!(
        sum(58, 60) > 2 * sum(28, 30) && sum(0, 10) >= 3,
        "{moved:?}"
    );
    assert!(
        moved[..again].windows(2).all(|w| w[1] >= w[0] - 1),
        "{moved:?}"
    );
    assert!(
        (65..=80).contains(&again) && moved[again - 1] >= 30,
        "{again}: {moved:?}"
    );
    // A pass has two steps off the page.
    assert!(
        moved[again + 1..].iter().all(|n| (28..=31).contains(n)),
        "{moved:?}"
    );
}

/// The rod along the drivers goes round with the wheels, as fast as they roll
/// and to the left, and nothing else in the train's picture changes.
#[test]
fn the_driver_rods_turn() {
    let mut s = opened();
    s.frames(60 * 80);
    // Of the first driver's tire.
    let column = |s: &Show| {
        rows(s.page(), BAND_TOP + 20, BAND_TOP + 20)
            .iter()
            .position(|&v| v == RED)
    };
    // The rod is the longest run of steel.
    let rod = |s: &Show| {
        let steel = (BAND_TOP..=BAND_BOTTOM).flat_map(|y| {
            let of_row = runs(s.page_2(), y, STEEL, 1).into_iter();
            of_row.map(move |(from, to)| (to - from + 1, from as i32, (y - BAND_TOP) as i32))
        });
        let (long, x, y) = steel.max_by_key(|run| run.0).unwrap();
        assert!(long >= 24, "the rod is {long} columns long");
        (x, y)
    };
    let base = band(s.page_2()).to_vec();
    let mut way = vec![];
    let (mut steps, mut last) = (0, column(&s));
    while steps < 64 {
        s.frames(1);
        let now = column(&s);
        if now == last {
            continue;
        }
        last = now;
        steps += 1;
        let at = rod(&s);
        if way.last() != Some(&at) {
            way.push(at);
        }
        for (i, (a, b)) in band(s.page_2()).iter().zip(&base).enumerate() {
            let near = (27..=66).contains(&(i % 320)) && (26..=37).contains(&(i / 320));
            assert!(
                a == b || near,
                "the picture changed at {},{}",
                i % 320,
                i / 320
            );
        }
    }
    assert!(
        (24..=34).contains(&way.len()),
        "{} places in 64 columns",
        way.len()
    );
    // Rows count down, so to the left is negative.
    let turn: i32 = way
        .windows(3)
        .map(|w| (w[1].0 - w[0].0) * (w[2].1 - w[1].1) - (w[1].1 - w[0].1) * (w[2].0 - w[1].0))
        .sum();
    let places: HashSet<_> = way.iter().collect();
    assert!(places.len() >= 12 && turn < 0, "turn {turn}: {way:?}");
}

/// One of Santa's flights, in frames.
#[derive(Clone, Copy, Debug)]
struct Flight {
    from: usize,
    to: usize,
    leftward: bool,
    /// While the recording plays.
    recording: bool,
}

fn recording_plays(s: &mut Show) -> bool {
    s.load(SMP_CTL) & SAMPLE_BUSY != 0
}

/// Checks every frame of a run and gives the flights.
fn watch_santa(image: &[u8], start: u32, minutes: usize) -> Vec<Flight> {
    let sound = WavFile {
        rate: 8000,
        ..WavFile::default()
    };
    let disc = Disc {
        whistle: Some(sound.tone(440.0, 0.1, 8000 * 60).bytes()),
        ..Disc::default()
    };
    let mut s = Show::image(image, after(start), disc);
    open(&mut s);
    const LAST: usize = 21; // row
    let first = rows(s.page(), 0, LAST).to_vec();
    let (mut flights, mut now) = (Vec::new(), None::<Flight>);
    let (mut covered, mut edge, mut gaits) = (0, 0, HashSet::new());
    for f in 0..60 * 60 * minutes {
        s.frames(1);
        let recording = recording_plays(&mut s);
        let page = s.page();
        assert!(
            !rows(page, LAST + 1, 199).iter().any(|&v| is_santa(v)),
            "frame {f}: too low"
        );
        let santa: Vec<_> = (0..first.len()).filter(|&i| is_santa(page[i])).collect();
        let left = (0..first.len()).all(|i| is_santa(page[i]) || page[i] == first[i]);
        assert!(left, "frame {f}: Santa changed something");
        if santa.is_empty() {
            if let Some(flight) = now.take() {
                let seconds = (f - flight.from) as f64 / 60.0;
                assert!(
                    (5.0..=15.0).contains(&seconds),
                    "a flight of {seconds:.1} s"
                );
                flights.push(Flight { to: f, ..flight });
            }
            continue;
        }
        covered += santa.iter().filter(|&&i| first[i] == WHITE).count();
        let columns = || santa.iter().map(|i| i % 320);
        let (low, high) = (columns().min().unwrap(), columns().max().unwrap());
        let Some(flight) = now else {
            now = Some(Flight {
                from: f,
                to: 0,
                leftward: high == 319,
                recording,
            });
            assert!(
                (low == 0 || high == 319) && high - low <= 10,
                "frame {f}: {low} to {high}"
            );
            edge = low;
            continue;
        };
        let turns = if flight.leftward {
            low > edge
        } else {
            low < edge
        };
        assert!(!turns, "frame {f}: turns back from column {edge} to {low}");
        edge = low;
        if low > 0 && high < 319 {
            let of = |slot| {
                santa
                    .iter()
                    .filter(move |&&i| page[i] == slot)
                    .map(|i| i % 320)
            };
            gaits.insert(of(DEER + 1).map(|x| x - low).collect::<Vec<_>>());
            let lead = if flight.leftward { low } else { high };
            let rudolph = of(DEER + 16 + 5).next_back();
            assert_eq!(
                (of(DEER + 5).count(), rudolph),
                (3, Some(lead)),
                "frame {f}"
            );
            assert!(high - low >= 80, "frame {f}: columns {low} to {high}");
        }
    }
    assert!(
        covered > 0 && gaits.len() >= 2,
        "{covered} covered, {} gaits",
        gaits.len()
    );
    flights
}

/// Santa's sleigh and four reindeer, Rudolph first, fly in front of the
/// greeting, above the star on the tree, and leave it as it was. They come from
/// either side, at times that differ from run to run, also while the recording
/// plays.
#[test]
fn santa_flies_past_the_greeting() {
    let image = Compiler::Cc65.build(&bin("xmas.c"));
    let runs: Vec<_> = thread::scope(|scope| {
        let start = |r: u32| {
            let image = &image;
            scope.spawn(move || watch_santa(image, r * 37, 5))
        };
        let runs: Vec<_> = (0..4).map(start).collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    let mut starts = HashSet::new();
    for flights in &runs {
        assert!(flights.len() >= 3, "{flights:?}");
        let mut before = 0;
        let gaps: Vec<_> = flights
            .iter()
            .map(|flight| (flight.from - std::mem::replace(&mut before, flight.to)) / 60)
            .collect();
        assert!(gaps.iter().all(|&gap| gap <= 90), "{gaps:?}");
        assert!(
            gaps.iter().collect::<HashSet<_>>().len() >= 3,
            "a timetable: {gaps:?}"
        );
        starts.insert(flights[0].from);
    }
    let all = runs.concat();
    let left = all.iter().filter(|flight| flight.leftward).count();
    assert!(
        left >= 4 && all.len() - left >= 4,
        "{left} of {} to the left",
        all.len()
    );
    assert!(all.iter().any(|flight| flight.recording) && starts.len() >= 3);
}

/// The show with a recording of 7 seconds.
fn with_recording() -> Show {
    let sound = WavFile {
        rate: 8000,
        ..WavFile::default()
    };
    let disc = Disc {
        whistle: Some(sound.tone(440.0, 0.5, 8000 * 7).bytes()),
        ..Disc::default()
    };
    let mut s = Show::image(&Compiler::Cc65.build(&bin("xmas.c")), EVENING, disc);
    s.ready();
    s
}

/// The recording plays alone, once, and the music follows it.
#[test]
fn it_opens_with_the_recording() {
    let mut s = with_recording();
    let first = s.cycles();
    s.frames(1);
    assert!(recording_plays(&mut s));
    assert_eq!(
        s.load(snd(REG_ROOM)),
        0,
        "the recording plays in the cathedral"
    );
    while recording_plays(&mut s) {
        assert_eq!(s.ears.borrow().notes.on, [false; 3]);
        s.frames(1);
    }
    let over = s.cycles();
    let took = (over - first) as f64 / HZ as f64;
    assert!((6.9..=7.2).contains(&took), "it took {took:.2} s");
    while !s.sounds(0) {
        s.frames(1);
        assert!(
            s.cycles() - over <= HZ,
            "no music a second after the recording"
        );
    }
    assert_ne!(s.load(snd(REG_ROOM)), 0);
    for _ in 0..60 * 180 {
        s.frames(1);
        assert!(!recording_plays(&mut s), "it plays again");
    }
    assert_eq!(s.disc.borrow().asked, 1);
}

#[test]
fn it_starts_without_the_recording() {
    let mut s = Show::new("xmas.c");
    s.ready();
    let first = s.cycles();
    while !s.sounds(0) {
        s.frames(1);
        assert!(s.cycles() - first <= 6 * HZ, "no music after 6 s");
    }
}

#[test]
fn a_key_quits_the_recording() {
    let mut s = with_recording();
    s.frames(90);
    s.ends_at_a_key();
    assert!(!recording_plays(&mut s));
}

/// Reports for each tenth of a second whether the whistle is in the recording.
/// It is a chord, which tells it from the engine and its bell.
fn whistles(file: &[u8]) -> Vec<bool> {
    const TENTH: usize = 2205;
    let notes = [
        &[290, 300, 310, 320][..],
        &[350, 360, 370, 380, 390],
        &[470, 480, 490, 500, 510],
    ];
    let mut sides = Vec::new();
    Mp3::open(Cursor::new(file.to_vec()))
        .unwrap()
        .read_to_end(&mut sides)
        .unwrap();
    let n = TENTH as f64;
    let hears = |part: &[u8]| {
        let left = part
            .chunks(4)
            .map(|s| f64::from(i16::from_le_bytes([s[0], s[1]])));
        let left: Vec<_> = left.collect();
        let total: f64 = left.iter().map(|v| v * v).sum();
        let power = |hz: i32| {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, v) in left.iter().enumerate() {
                let v = v * (1.0 - (TAU * i as f64 / n).cos());
                let (sin, cos) = (TAU * f64::from(hz) * i as f64 / 22050.0).sin_cos();
                (re, im) = (re + v * cos, im + v * sin);
            }
            (re * re + im * im) * 2.0 / n / 1.5
        };
        let powers = notes.map(|note| note.iter().map(|&hz| power(hz)).sum::<f64>());
        let loud = powers.iter().filter(|&&power| power > total / 25.0).count();
        loud >= 2 && powers.iter().sum::<f64>() > total * 0.4 && (total / n).sqrt() > 1800.0
    };
    let (tenths, _) = sides.as_chunks::<{ 4 * TENTH }>();
    tenths.iter().map(|tenth| hears(tenth)).collect()
}

/// Steam leaves the whistle when it is heard in the recording, and only then.
/// The build that cc makes shows fewer frames, and must not fall behind.
#[test]
fn steam_follows_the_whistle() {
    let file = fs::read(repository().join("examples/bin/whistle.mp3")).unwrap();
    let heard = whistles(&file);
    thread::scope(|scope| {
        for compiler in COMPILERS {
            let (file, heard) = (&file, &heard);
            scope.spawn(move || steam_follows(compiler, file, heard));
        }
    });
}

fn steam_follows(compiler: Compiler, file: &[u8], heard: &[bool]) {
    let disc = Disc {
        whistle: Some(file.to_vec()),
        ..Disc::default()
    };
    let mut s = Show::image(&compiler.build(&bin("xmas.c")), EVENING, disc);
    s.ready();
    let start = s.cycles();
    let mut steam = vec![false; heard.len()];
    let mut plume = steam.clone();
    loop {
        s.frames(1);
        let k = ((s.cycles() - start) / (HZ / 10)) as usize;
        if k >= steam.len() {
            break;
        }
        steam[k] |= rows(s.page(), BAND_TOP, BAND_TOP + 8)
            .iter()
            .any(|&v| is_smoke(v));
        let white = rows(s.page(), 117, 145)
            .iter()
            .filter(|&&v| v == SMOKE + 3)
            .count();
        plume[k] |= white > 10;
    }
    // Within 0.3 s of a change either is right.
    let steady = |k: usize| heard[k - 3..k + 4].iter().all(|&h| h == heard[k]);
    let wrong: Vec<_> = (4..heard.len() - 4)
        .filter(|&k| steady(k) && steam[k] != heard[k])
        .collect();
    assert_eq!(
        wrong, [0; 0],
        "{compiler:?}: tenths where the steam is wrong"
    );
    for k in 4..heard.len() - 4 {
        let whistled = heard[k.saturating_sub(12)..k + 4].contains(&true);
        assert!(
            whistled || !plume[k],
            "{compiler:?}: a plume without the whistle at {k}"
        );
    }
    for k in [190, 315, 450, 485] {
        assert!(heard[k] && plume[k], "{compiler:?}: no plume at {k}");
    }
    for k in [391, 553] {
        // The short ones.
        assert!(
            steam[k - 4..k + 4].contains(&true),
            "{compiler:?}: no steam near {k}"
        );
    }
}

/// The cars between the tender and the caboose, in the picture on page 2.
fn cars(s: &Show) -> Vec<u8> {
    let rows = band(s.page_2()).chunks(320);
    rows.flat_map(|row| row[108..246].iter().copied()).collect()
}

/// Runs a show to its end and watches the last train.
fn watch_the_last_train(image: &[u8], start: u32) {
    let mut s = Show::image(image, after(start), Disc::default());
    s.ready();
    let gifts = cars(&s);
    let (mut changed, mut whole) = (None, None);
    let mut festive = Vec::new();
    while s.frame() {
        let falls = s.page()[..320].iter().any(|&v| is_curtain(v));
        let now = cars(&s);
        if changed.is_none() && now != gifts {
            assert!(
                band(s.page()).iter().all(|&v| v == SNOW),
                "the change is seen"
            );
            changed = Some(s.cycles());
            festive = now;
        } else if changed.is_some() {
            assert!(now == festive, "the cars change again");
            let sky = rows(s.page(), 0, 21).iter().any(|&v| is_santa(v));
            assert!(!sky, "Santa flies");
        }
        // The rows of the train at the place where its picture is now.
        if changed.is_some() && whole.is_none() && !falls {
            let mut lines = band(s.page()).chunks(320).zip(band(s.page_2()).chunks(320));
            if lines.all(|(row, picture)| row.windows(292).any(|w| w == &picture[..292])) {
                whole = Some(s.cycles());
            }
        }
    }
    let ears = s.ears.borrow();
    let melody = &ears.notes.notes[0];
    let end = melody.last().unwrap().end;
    // The pause before the last song is the last one of over two seconds.
    let pause = melody.windows(2).rfind(|w| w[1].start - w[0].end > 2 * HZ);
    let [before, last] = pause.unwrap() else {
        unreachable!()
    };
    let changed = changed.expect("the cars change");
    let whole = whole.expect("the last train is seen whole");
    let seconds = |from: u64, to: u64| (to as f64 - from as f64) / HZ as f64;
    println!(
        "{start}: the last song takes {:.1} s; the cars change {:.1} s and are whole {:.1} s into it",
        seconds(last.start, end),
        seconds(last.start, changed),
        seconds(last.start, whole),
    );
    assert!(seconds(changed, before.end) <= 10.0, "too early");
    assert!(whole < end, "too late");
}

#[test]
fn santa_rides_the_last_train() {
    let image = &Compiler::Cc65.build(&bin("xmas.c"));
    let own = &Compiler::Mcc.build(&bin("xmas.c"));
    thread::scope(|scope| {
        scope.spawn(|| watch_the_last_train(own, 0));
        for start in 0..6 {
            scope.spawn(move || watch_the_last_train(image, start * 7));
        }
    });
}

#[test]
fn the_last_train_has_santa_and_his_reindeer() {
    let scene = Disc::default().scene.unwrap();
    let pictures = &scene[16 * 320 + 64_000 + 16 * 11 * 38..];
    assert_eq!(pictures.len(), 3 * 46 * 33);
    let cars: Vec<&[u8]> = pictures.chunks(46 * 33).collect();
    let has = |car: usize, slot: u8| cars[car].iter().filter(|&&v| v == slot).count();
    // White letters on the mail car, Santa's skin and red cap, four coats of
    // reindeer, one of them Rudolph's.
    assert!(has(0, WHITE) >= 40 && has(1, DEER + 32 + 4) >= 8 && has(1, DEER + 32 + 2) >= 20);
    assert!(has(2, DEER + 2) >= 30 && has(2, DEER + 16 + 2) >= 10 && has(2, DEER + 16 + 5) >= 2);
    for car in &cars {
        assert!(car.iter().all(|&v| !(GIFT..GIFT + 3).contains(&v)) || car == &cars[1]);
        assert!(car.contains(&BLACK) && car.contains(&SNOW));
    }
}

/// A minute of a tone in place of the recording.
fn minute() -> Disc {
    let sound = WavFile {
        rate: 8000,
        ..WavFile::default()
    };
    Disc {
        whistle: Some(sound.tone(440.0, 0.5, 8000 * 60).bytes()),
        ..Disc::default()
    }
}

/// With one song, first the presents leave, then Santa's train goes all the way
/// round, and then the curtain closes over an empty track.
fn watch_one_song(image: &[u8], start: u32, disc: Disc, exact: bool) {
    let mut s = Show::with_args(image, after(start), disc, "-n 1");
    s.ready();
    let gifts = cars(&s);
    let empty = |s: &Show| band(s.page()).iter().all(|&v| v == SNOW);
    let (mut changed, mut whole, mut falls) = (false, 0, None);
    let mut open = false;
    while s.frame() {
        let curtain = s.page()[..320].iter().any(|&v| is_curtain(v));
        open |= !curtain;
        if !changed && cars(&s) != gifts {
            assert!(empty(&s), "the change is seen");
            changed = true;
        }
        if changed {
            let sky = rows(s.page(), 0, 21).iter().any(|&v| is_santa(v));
            assert!(!sky, "Santa flies");
            let mut lines = band(s.page()).chunks(320).zip(band(s.page_2()).chunks(320));
            whole += u32::from(
                !curtain && lines.all(|(row, p)| row.windows(292).any(|w| w == &p[..292])),
            );
        }
        if open && curtain && falls.is_none() {
            assert!(changed && whole > 0 && empty(&s), "too early");
            falls = Some(s.cycles());
        }
        if falls.is_some() {
            let rows = band(s.page()).iter();
            assert!(rows.clone().all(|&v| v == SNOW || is_curtain(v)), "a train");
        }
    }
    let ears = s.ears.borrow();
    let melody = &ears.notes.notes[0];
    let song = next_carol(melody);
    // The build of mcc is some milliseconds off now and then.
    if exact {
        check_melody(song, melody);
    }
    let end = melody.last().unwrap().end;
    let late = falls.expect("the curtain falls") as i64 - end as i64;
    println!(
        "{start}: the curtain falls {:.1} s after it",
        late as f64 / HZ as f64
    );
    assert!(late >= 0, "the curtain falls during the song");
}

#[test]
fn one_song_has_both_trains() {
    let [host, own] = &COMPILERS.map(|c| c.build(&bin("xmas.c")));
    thread::scope(|scope| {
        scope.spawn(|| watch_one_song(own, 0, minute(), false));
        scope.spawn(|| watch_one_song(host, 0, Disc::default(), true));
        for start in 0..6 {
            scope.spawn(move || watch_one_song(host, start * 5, minute(), true));
        }
    });
}

#[test]
fn some_songs_are_enough() {
    let image = &Compiler::Cc65.build(&bin("xmas.c"));
    thread::scope(|scope| {
        for (args, songs) in [("-n 2", 2), ("-n 3", 3), ("  -n  20 ", 20)] {
            scope.spawn(move || {
                let mut s = Show::with_args(image, EVENING, minute(), args);
                let mut festive = false;
                let mut gifts = None;
                while s.frame() {
                    let now = cars(&s);
                    if s.load(six_computer::timer::TMR_CTL) != 0 {
                        festive |= gifts.get_or_insert_with(|| now.clone()) != &now;
                    }
                }
                let ears = s.ears.borrow();
                let [melody, harmony, _] = &ears.notes.notes;
                assert_eq!(play_all(melody, harmony).len(), songs, "{args}");
                assert!(festive, "{args}");
            });
        }
    });
}

#[test]
fn a_wrong_number_of_songs() {
    let image = Compiler::Cc65.build(&bin("xmas.c"));
    for args in [
        "-n", "-n 0", "-n 21", "-n 256", "-n x", "-n 1x", "3", "-n 1 2", "-m 1",
    ] {
        let mut s = Show::with_args(&image, EVENING, Disc::default(), args);
        s.finish();
        assert!(s.text().contains("usage: xmas [-n songs]"), "{args}");
        assert_eq!(s.memory(0x28), 0);
    }
}
