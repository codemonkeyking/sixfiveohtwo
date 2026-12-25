//! The songs of examples/bin/carols.c and xmas.c (ADR 0131).

mod common;

use std::collections::HashSet;
use std::f64::consts::TAU;
use std::fs;
use std::thread;

use common::*;
use six_assemble::assemble;
use six_computer::timer::TMR_CTL;
use six_cpu::Cpu;
use six_examples::*;
use six_sound::{AMPLITUDE, RATE};
use six_soundtest::Note;

/// The song file is what its source assembles to.
#[test]
fn the_song_file_matches_its_source() {
    let dir = repository().join("examples/lib/carols");
    let mut c = Cpu::new();
    assemble(&mut c, &fs::read(dir.join("songs.asm")).unwrap()).unwrap();
    let file = fs::read(dir.join("songs")).unwrap();
    let (load, songs) = file.split_at(2);
    let (written, rest) = c.core.memory.split_at(songs.len());
    let same = load == [0, 0] && written == songs && rest[..256].iter().all(|&b| b == 0);
    assert!(same, "enter asm lib/carols/songs.asm in the shell");
}

#[test]
fn without_the_songs() {
    let disc = Disc {
        songs: None,
        ..Disc::default()
    };
    let mut s = Show::image(&Compiler::Cc65.build(&bin("carols.c")), EVENING, disc);
    assert!(!s.frame(), "a frame without a song");
    assert!(s.text().contains("carols: cannot read the songs"));
}

#[test]
fn every_song_plays_once_in_harmony() {
    let mut s = Show::new("carols.c");
    let mut shown: Vec<&str> = Vec::new();
    while s.frame() {
        let text = s.text();
        for carol in &CAROLS {
            if text.contains(carol.title) && !shown.contains(&carol.title) {
                shown.push(carol.title);
            }
        }
    }
    assert_eq!(s.load(TMR_CTL), 0);
    let ears = s.ears.borrow();
    assert_eq!(ears.notes.on, [false; 3]);
    let [melody, harmony, _] = &ears.notes.notes;
    assert_eq!(shown.len(), 20);
    assert_eq!(shown, play_all(melody, harmony));
}

/// The order follows the clock, so runs a second apart differ.
#[test]
fn the_time_shuffles_the_songs() {
    let image = Compiler::Cc65.build(&bin("carols.c"));
    let orders: Vec<_> = thread::scope(|scope| {
        let run = |second| {
            let image = &image;
            scope.spawn(move || {
                let mut s = Show::image(image, after(second), Disc::default());
                s.finish();
                let ears = s.ears.borrow();
                let [melody, harmony, _] = &ears.notes.notes;
                play_all(melody, harmony)
            })
        };
        let runs: Vec<_> = (0..12).map(run).collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    let first: HashSet<_> = orders.iter().map(|order| order[0]).collect();
    let orders: HashSet<_> = orders.iter().collect();
    assert!(
        orders.len() == 12 && first.len() >= 4,
        "{} orders, {first:?}",
        orders.len()
    );
}

#[test]
fn a_key_quits() {
    Show::new("carols.c").quits();
}

/// Of voice 3 against the others.
fn check_bass(carol: &Carol, melody: &[Note], harmony: &[Note], bass: &[Note]) {
    let title = carol.title;
    let (start, end) = (melody[0].start, melody.last().unwrap().end);
    let (mut sounds, mut both, mut sweet) = (0, 0, 0);
    for b in bass {
        let hz = pitch(b);
        assert!(
            (65.0..=160.0).contains(&hz),
            "{title}: a bass note of {hz:.1} Hz"
        );
        sounds += b.end - b.start;
        for part in [melody, harmony] {
            for note in part.iter().filter(|note| overlap(note, b) > 0) {
                assert!(
                    note.period < b.period,
                    "{title}: the bass is above another voice"
                );
            }
        }
        for h in harmony {
            let time = overlap(h, b);
            both += time;
            let steps = 12.0 * (f64::from(b.period) / f64::from(h.period)).log2();
            if [0, 3, 4, 7, 8, 9].contains(&(steps.round() as i32 % 12)) {
                sweet += time;
            }
        }
    }
    assert!(
        4 * sounds >= 3 * (end - start),
        "{title}: the bass sounds for {sounds} cycles"
    );
    assert!(
        4 * sweet >= 3 * both,
        "{title}: the bass is sweet for {sweet} of {both} cycles"
    );
    assert!(
        near(bass.last().unwrap().end, end),
        "{title}: the bass ends at another time"
    );
}

/// The loudness of what is below 160 Hz.
fn low(samples: &[i16]) -> f64 {
    let k = TAU * 160.0 / RATE as f64;
    let (mut a, mut b, mut sum) = (0.0, 0.0, 0.0);
    for &v in samples {
        a += k * (f64::from(v) - a);
        b += k * (a - b);
        sum += b * b;
    }
    sum
}

/// The sound of a whole run: notes that run into each other, a pedal bass, and
/// a cathedral around them.
#[test]
fn it_sounds_like_an_organ() {
    let mut s = Show::recorded("carols.c");
    s.finish();
    let end = s.cycles();
    let ears = &mut *s.ears.borrow_mut();
    let [melody, harmony, bass] = &ears.notes.notes;
    assert!(!ears.notes.on[2] && !bass.is_empty());

    // The pedal keeps going under both parts, in tune with the harmony.
    let (mut m, mut h, mut b) = (&melody[..], &harmony[..], &bass[..]);
    for _ in &CAROLS {
        let carol = next_carol(m);
        let (used, length) = check_melody(carol, m);
        let until = m[0].start + length - SLACK;
        let [with, under] = [h, b].map(|part| part.partition_point(|note| note.start < until));
        assert!(under > 0, "{}: no bass", carol.title);
        check_bass(carol, &m[..used], &h[..with], &b[..under]);
        (m, h, b) = (&m[used..], &h[with..], &b[under..]);
    }
    assert_eq!(b.len(), 0);

    let [mut all, mut pipes, mut pedal] =
        [&mut ears.all, &mut ears.melody, &mut ears.bass].map(|r| r.take().unwrap());
    let [everything, _, deep] = [&mut all, &mut pipes, &mut pedal].map(|r| r.until(end));

    // The sound never stops while a note is held, and a repeated note is heard.
    let window = JIFFY / 4;
    let (mut repeats, mut held) = (0, 0);
    for (i, note) in melody.iter().enumerate() {
        let mut from = note.start + window;
        while from + window < note.end {
            let peak = pipes.peak(from, from + window);
            assert!(peak >= AMPLITUDE / 8, "note {i} falls to {peak}");
            from += window;
        }
        if note.end - note.start >= 35 * JIFFY {
            held += 1;
            let early = pipes.peak(note.start + 15 * JIFFY, note.start + 18 * JIFFY);
            let late = pipes.peak(note.end - 3 * JIFFY, note.end);
            let steady = late * 5 >= early * 4 && late * 4 <= early * 5;
            assert!(steady, "held note {i} goes from {early} to {late}");
        }
        let Some(last) = i.checked_sub(1).map(|i| melody[i]) else {
            continue;
        };
        if last.period == note.period && note.start - last.end <= BREATH {
            repeats += 1;
            let before = pipes.peak(note.start - JIFFY, note.start - window);
            let after = pipes.peak(note.start, note.start + 2 * JIFFY);
            assert!(
                after * 10 >= before * 12,
                "note {i} repeats at {after} after {before}"
            );
        }
    }
    assert!(
        repeats >= 100 && held >= 50,
        "{repeats} repeated and {held} held notes"
    );

    // The last chord fades, and the room rings on when the pipes have let go.
    let last = melody.last().unwrap().end;
    assert_ne!(all.peak(last + 55 * JIFFY, last + 60 * JIFFY), 0);
    let room = all.peak(last + 120 * JIFFY, last + 126 * JIFFY);
    assert!(room >= AMPLITUDE / 100, "the room is at {room} after 2 s");
    let quiet = all.peak(end - 2 * JIFFY, end);
    assert!(
        quiet <= AMPLITUDE / 1000,
        "still at {quiet} when the program returns"
    );
    assert!(all.peak(s.start, end) < i64::from(i16::MAX), "it clips");
    let share = low(&deep) / low(&everything);
    assert!(
        share >= 0.5,
        "the bass is {:.0}% of the low sound",
        share * 100.0
    );
}
